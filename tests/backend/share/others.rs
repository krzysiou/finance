use anyhow::anyhow;
use finance_lib::{
    import::Bank,
    ledger::{
        imports::import_text,
        sheet::SheetRow,
        transactions::{self, TransactionFilter},
    },
    share::others::*,
    storage::{
        db::{open_in_memory, Db},
        settings::Settings,
    },
};

const MBANK: &str = include_str!("../fixtures/mbank-utf8.csv");

fn row(
    person: &str,
    date: &str,
    cents: i64,
    category: &str,
    description: &str,
    shared: bool,
) -> SheetRow {
    SheetRow {
        date: date.into(),
        amount_cents: cents,
        category: category.into(),
        person: person.into(),
        shared,
        description: description.into(),
    }
}

fn shared_rows() -> Vec<SheetRow> {
    vec![
        row(
            "Alex",
            "2026-10-02",
            -1_000,
            "Żywność",
            "Mine, already local",
            true,
        ),
        row(
            "Sam",
            "2026-10-03",
            -20_000,
            "Żywność",
            "Groceries run",
            true,
        ),
        row(
            "Sam",
            "2026-10-04",
            500_000,
            "Wynagrodzenie",
            "Salary",
            true,
        ),
        row("Sam", "2026-10-06", -99_999, "Odzież", "Not shared", false),
        row("Sam", "2026-09-30", -1_000, "Żywność", "Last month", true),
    ]
}

fn settings() -> Settings {
    Settings {
        person_name: "Alex".into(),
        sync_folder: "/Volumes/share/finance".into(),
        ..Settings::default()
    }
}

fn with_others() -> TransactionFilter {
    TransactionFilter {
        include_others: Some(true),
        ..TransactionFilter::default()
    }
}

fn seeded() -> Db {
    let db = open_in_memory();
    import_text(&db, Bank::Mbank, "october.csv", MBANK).unwrap();
    db
}

#[test]
fn only_asks_for_others_when_it_makes_sense() {
    let on = settings();
    assert!(wants_others(&with_others(), &on));
    assert!(!wants_others(&TransactionFilter::default(), &on));
    assert!(!wants_others(
        &TransactionFilter {
            shared: Some(false),
            ..with_others()
        },
        &on
    ));
    assert!(!wants_others(
        &TransactionFilter {
            import_id: Some(1),
            ..with_others()
        },
        &on
    ));
    assert!(!wants_others(
        &with_others(),
        &Settings {
            sync_folder: String::new(),
            ..on
        }
    ));
}

#[test]
fn keeps_only_what_other_people_shared() {
    let others = others_from(shared_rows(), "Alex", &with_others());
    let people: Vec<_> = others
        .iter()
        .map(|item| item.person.as_deref().unwrap())
        .collect();
    assert_eq!(
        people,
        ["Sam", "Sam", "Sam"],
        "not Alex's own rows, not unshared ones"
    );
    assert!(others.iter().all(|item| item.shared && item.id < 0));
    assert_eq!(
        others
            .iter()
            .map(|item| item.id)
            .collect::<std::collections::HashSet<_>>()
            .len(),
        3
    );
}

#[test]
fn applies_the_same_filters_as_the_local_list() {
    let october = TransactionFilter {
        from: Some("2026-10-01".into()),
        to: Some("2026-10-31".into()),
        ..with_others()
    };
    assert_eq!(others_from(shared_rows(), "Alex", &october).len(), 2);

    let groceries = TransactionFilter {
        category: Some("Żywność".into()),
        ..october.clone()
    };
    assert_eq!(others_from(shared_rows(), "Alex", &groceries).len(), 1);

    let income = TransactionFilter {
        kind: Some("income".into()),
        ..with_others()
    };
    assert_eq!(
        others_from(shared_rows(), "Alex", &income)[0].description,
        "Salary"
    );

    let search = TransactionFilter {
        search: Some("GROCERIES".into()),
        ..with_others()
    };
    assert_eq!(others_from(shared_rows(), "Alex", &search).len(), 1);
    let by_person = TransactionFilter {
        search: Some("sam run".into()),
        ..with_others()
    };
    assert_eq!(others_from(shared_rows(), "Alex", &by_person).len(), 1);
}

#[test]
fn yours_and_theirs_come_newest_first_with_combined_totals_and_paging() {
    let db = seeded();
    let found = collect(&db, &settings(), &with_others(), || Ok(shared_rows())).unwrap();
    let (items, warning) = (found.items, found.warning);
    assert_eq!(warning, None);
    assert_eq!(found.people, ["Alex", "Sam"]);
    assert_eq!(items.len(), 7 + 3);
    assert!(items.windows(2).all(|pair| pair[0].date >= pair[1].date));
    assert_eq!(items.iter().filter(|item| item.person.is_some()).count(), 3);

    let page = page(
        &items,
        &TransactionFilter {
            limit: Some(4),
            offset: Some(8),
            ..with_others()
        },
        None,
        vec![],
    );
    assert_eq!((page.total, page.items.len()), (10, 2));

    let all = transactions::list(&db, &TransactionFilter::default()).unwrap();
    let combined = super_page(&items);
    assert_eq!(combined.income_cents, all.income_cents + 500_000);
    assert_eq!(combined.expense_cents, all.expense_cents + 20_000 + 1_000);
}

fn super_page(
    items: &[finance_lib::ledger::transactions::Transaction],
) -> finance_lib::ledger::transactions::TransactionPage {
    page(
        items,
        &TransactionFilter {
            limit: Some(500),
            ..with_others()
        },
        None,
        vec![],
    )
}

#[test]
fn an_unreachable_shared_folder_leaves_your_own_list_with_a_warning() {
    let db = seeded();
    let found = collect(&db, &settings(), &with_others(), || {
        Err(anyhow!("The NAS is off"))
    })
    .unwrap();
    let (items, warning) = (found.items, found.warning);
    assert_eq!(items.len(), 7);
    assert!(items.iter().all(|item| item.person.is_none()));
    assert_eq!(warning.as_deref(), Some("The NAS is off"));
}

#[test]
fn does_not_read_the_shared_folder_when_not_asked() {
    let db = seeded();
    let found = collect(&db, &settings(), &TransactionFilter::default(), || {
        panic!("the shared folder must not be read")
    })
    .unwrap();
    assert_eq!((found.items.len(), found.warning), (7, None));
    assert!(found.people.is_empty());
}

#[test]
fn can_narrow_the_shared_list_to_one_person() {
    let db = seeded();
    let shared = TransactionFilter {
        shared: Some(true),
        ..with_others()
    };

    let sam = TransactionFilter {
        person: Some("Sam".into()),
        ..shared.clone()
    };
    let found = collect(&db, &settings(), &sam, || Ok(shared_rows())).unwrap();
    assert_eq!(found.items.len(), 3);
    assert!(found
        .items
        .iter()
        .all(|item| item.person.as_deref() == Some("Sam")));
    assert_eq!(
        found.people,
        ["Alex", "Sam"],
        "the choices do not shrink with the filter"
    );

    let me = TransactionFilter {
        person: Some("alex".into()),
        ..shared.clone()
    };
    let found = collect(&db, &settings(), &me, || Ok(shared_rows())).unwrap();
    assert!(
        found.items.iter().all(|item| item.person.is_none()),
        "only your own shared ones"
    );

    let everyone = collect(&db, &settings(), &shared, || Ok(shared_rows())).unwrap();
    assert!(everyone.items.iter().any(|item| item.person.is_some()));
}
