use finance_lib::{
    import::Bank,
    ledger::{imports::import_text, transactions::*},
    storage::db::{open_in_memory, Db},
};

const MBANK: &str = include_str!("../fixtures/mbank-utf8.csv");
const PEKAO: &str = include_str!("../fixtures/pekao-sample.csv");

fn seeded() -> Db {
    let db = open_in_memory();
    import_text(&db, Bank::Mbank, "october.csv", MBANK).unwrap();
    import_text(&db, Bank::Pekao, "november.csv", PEKAO).unwrap();
    db
}

fn filter() -> TransactionFilter {
    TransactionFilter::default()
}

#[test]
fn lists_newest_first_with_totals() {
    let db = seeded();
    let page = list(&db, &filter()).unwrap();
    assert_eq!(page.total, 16);
    assert_eq!(page.items.first().unwrap().date, "2026-11-30");
    assert_eq!(page.items.last().unwrap().date, "2026-10-01");
    assert_eq!(page.income_cents, 500_000 + 1_100_000 + 5_595);
}

#[test]
fn pages_through_results() {
    let db = seeded();
    let first = list(
        &db,
        &TransactionFilter {
            limit: Some(10),
            ..filter()
        },
    )
    .unwrap();
    let second = list(
        &db,
        &TransactionFilter {
            limit: Some(10),
            offset: Some(10),
            ..filter()
        },
    )
    .unwrap();
    assert_eq!((first.items.len(), second.items.len()), (10, 6));
    assert_eq!(second.total, 16);
}

#[test]
fn filters_by_date_kind_category_and_import() {
    let db = seeded();
    let october = list(
        &db,
        &TransactionFilter {
            from: Some("2026-10-01".into()),
            to: Some("2026-10-31".into()),
            ..filter()
        },
    )
    .unwrap();
    assert_eq!(october.total, 7);

    let income = list(
        &db,
        &TransactionFilter {
            kind: Some("income".into()),
            ..filter()
        },
    )
    .unwrap();
    assert_eq!(income.total, 3);

    let groceries = list(
        &db,
        &TransactionFilter {
            category: Some("Żywność".into()),
            ..filter()
        },
    )
    .unwrap();
    assert_eq!(groceries.total, 4);

    let first_import = list(
        &db,
        &TransactionFilter {
            import_id: Some(1),
            ..filter()
        },
    )
    .unwrap();
    assert_eq!(first_import.total, 7);
}

#[test]
fn search_ignores_case_and_accents() {
    let db = seeded();
    assert_eq!(
        list(
            &db,
            &TransactionFilter {
                search: Some("zabka".into()),
                ..filter()
            }
        )
        .unwrap()
        .total,
        1
    );
    assert_eq!(
        list(
            &db,
            &TransactionFilter {
                search: Some("ŻABKA".into()),
                ..filter()
            }
        )
        .unwrap()
        .total,
        1
    );
    assert_eq!(
        list(
            &db,
            &TransactionFilter {
                search: Some("wspolne wrzesien".into()),
                ..filter()
            }
        )
        .unwrap()
        .total,
        1
    );
    assert_eq!(
        list(
            &db,
            &TransactionFilter {
                search: Some("nothing like this".into()),
                ..filter()
            }
        )
        .unwrap()
        .total,
        0
    );
}

#[test]
fn filters_by_scope() {
    let db = seeded();
    let first = list(&db, &filter()).unwrap().items.remove(0);
    update(
        &db,
        first.id,
        &TransactionPatch {
            shared: Some(true),
            ..Default::default()
        },
        false,
    )
    .unwrap();
    let shared = list(
        &db,
        &TransactionFilter {
            shared: Some(true),
            ..filter()
        },
    )
    .unwrap()
    .total;
    let personal = list(
        &db,
        &TransactionFilter {
            shared: Some(false),
            ..filter()
        },
    )
    .unwrap()
    .total;
    assert_eq!((shared, shared + personal), (1, 16));
}

#[test]
fn updates_one_transaction() {
    let db = seeded();
    let target = list(
        &db,
        &TransactionFilter {
            search: Some("ccc".into()),
            ..filter()
        },
    )
    .unwrap()
    .items
    .remove(0);

    let result = update(
        &db,
        target.id,
        &TransactionPatch {
            description: Some("  New   shoes ".into()),
            category: Some("Rozrywka".into()),
            shared: Some(true),
        },
        false,
    )
    .unwrap();
    assert_eq!(result.transaction.description, "New shoes");
    assert_eq!(result.transaction.category, "Rozrywka");
    assert!(result.transaction.shared);
    assert_eq!(result.similar_updated, 0);

    assert_eq!(
        list(
            &db,
            &TransactionFilter {
                search: Some("new shoes".into()),
                ..filter()
            }
        )
        .unwrap()
        .total,
        1
    );
}

#[test]
fn rejects_invalid_updates() {
    let db = seeded();
    let expense = list(
        &db,
        &TransactionFilter {
            kind: Some("expense".into()),
            ..filter()
        },
    )
    .unwrap()
    .items
    .remove(0);
    assert!(update(
        &db,
        expense.id,
        &TransactionPatch {
            category: Some("Wynagrodzenie".into()),
            ..Default::default()
        },
        false
    )
    .is_err());
    assert!(update(
        &db,
        expense.id,
        &TransactionPatch {
            category: Some("Nope".into()),
            ..Default::default()
        },
        false
    )
    .is_err());
    assert!(update(
        &db,
        expense.id,
        &TransactionPatch {
            description: Some("   ".into()),
            ..Default::default()
        },
        false
    )
    .is_err());
    assert!(update(&db, 9999, &TransactionPatch::default(), false).is_err());
}

#[test]
fn changing_the_category_never_changes_the_sharing() {
    let db = seeded();
    let item = list(
        &db,
        &TransactionFilter {
            search: Some("ccc".into()),
            ..filter()
        },
    )
    .unwrap()
    .items
    .remove(0);
    assert!(!item.shared);

    let moved = update(
        &db,
        item.id,
        &TransactionPatch {
            category: Some("Żywność".into()),
            ..Default::default()
        },
        false,
    )
    .unwrap();
    assert!(!moved.transaction.shared);

    let shared = update(
        &db,
        item.id,
        &TransactionPatch {
            shared: Some(true),
            ..Default::default()
        },
        false,
    )
    .unwrap();
    assert!(shared.transaction.shared);

    let again = update(
        &db,
        item.id,
        &TransactionPatch {
            category: Some("Rozrywka".into()),
            ..Default::default()
        },
        false,
    )
    .unwrap();
    assert!(again.transaction.shared, "a hand-set scope is kept");
}

#[test]
fn remember_updates_similar_transactions() {
    let db = seeded();
    let groceries = list(
        &db,
        &TransactionFilter {
            search: Some("biedronka".into()),
            ..filter()
        },
    )
    .unwrap()
    .items;
    assert_eq!(groceries.len(), 2);

    let result = update(
        &db,
        groceries[0].id,
        &TransactionPatch {
            category: Some("Dzieci".into()),
            shared: Some(true),
            ..Default::default()
        },
        true,
    )
    .unwrap();
    assert_eq!(result.similar_updated, 1);

    let other = get(&db, groceries[1].id).unwrap();
    assert_eq!(other.category, "Dzieci");
    assert!(
        !other.shared,
        "sharing is never copied to similar transactions"
    );
    assert!(get(&db, groceries[0].id).unwrap().shared);
}

#[test]
fn deletes_a_transaction() {
    let db = seeded();
    let item = list(&db, &filter()).unwrap().items.remove(0);
    delete(&db, item.id).unwrap();
    assert!(get(&db, item.id).is_err());
    assert_eq!(list(&db, &filter()).unwrap().total, 15);
}

#[test]
fn list_all_is_oldest_first_and_unpaged() {
    let db = seeded();
    let all = list_all(&db, &filter()).unwrap();
    assert_eq!(all.len(), 16);
    assert!(all.windows(2).all(|pair| pair[0].date <= pair[1].date));
}
