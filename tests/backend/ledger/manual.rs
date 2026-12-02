use finance_lib::{
    ledger::{
        imports,
        manual::{add, NewTransaction},
        transactions::{self, TransactionFilter},
    },
    storage::db::open_in_memory,
};

fn entry(date: &str, cents: i64, category: &str) -> NewTransaction {
    NewTransaction {
        date: date.into(),
        amount_cents: cents,
        description: "  Market   stall ".into(),
        category: category.into(),
        shared: true,
    }
}

#[test]
fn adds_entries_under_one_upload_that_follows_them() {
    let db = open_in_memory();
    let first = add(&db, &entry("2026-10-05", -1_250, "Żywność")).unwrap();
    add(&db, &entry("2026-10-05", -1_250, "Żywność")).unwrap();
    add(&db, &entry("2026-11-01", 5_000, "Inne wpływy")).unwrap();

    let page = transactions::list(&db, &TransactionFilter::default()).unwrap();
    assert_eq!(page.total, 3, "identical entries are both kept");
    assert!(page
        .items
        .iter()
        .all(|item| item.shared && item.description == "Market stall"));

    assert!(
        page.items.iter().all(|item| item.manual),
        "marked as typed in"
    );

    let uploads = imports::list(&db).unwrap();
    assert_eq!(uploads.len(), 1);
    assert_eq!(
        (uploads[0].bank.as_str(), uploads[0].new_count),
        ("manual", 3)
    );
    assert_eq!(uploads[0].date_from.as_deref(), Some("2026-10-05"));
    assert_eq!(uploads[0].date_to.as_deref(), Some("2026-11-01"));

    transactions::delete(&db, first).unwrap();
    assert_eq!(imports::list(&db).unwrap()[0].new_count, 2);

    imports::delete(&db, uploads[0].id).unwrap();
    assert_eq!(
        transactions::list(&db, &TransactionFilter::default())
            .unwrap()
            .total,
        0
    );
}

#[test]
fn hides_the_upload_once_it_is_empty() {
    let db = open_in_memory();
    let id = add(&db, &entry("2026-10-05", -100, "Żywność")).unwrap();
    transactions::delete(&db, id).unwrap();
    assert!(imports::list(&db).unwrap().is_empty());
}

#[test]
fn rejects_what_does_not_make_sense() {
    let db = open_in_memory();
    for bad in [
        entry("2026-13-01", -100, "Żywność"),
        entry("05.10.2026", -100, "Żywność"),
        entry("2026-10-05", 0, "Żywność"),
        entry("2026-10-05", 100, "Żywność"),
        NewTransaction {
            description: "   ".into(),
            ..entry("2026-10-05", -100, "Żywność")
        },
    ] {
        assert!(add(&db, &bad).is_err(), "{bad:?}");
    }
    assert!(imports::list(&db).unwrap().is_empty());
}
