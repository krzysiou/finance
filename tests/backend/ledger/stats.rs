use finance_lib::{
    import::Bank,
    ledger::{imports::import_text, stats::*, transactions::*},
    storage::db::open_in_memory,
};

const MBANK: &str = include_str!("../fixtures/mbank-utf8.csv");
const PEKAO: &str = include_str!("../fixtures/pekao-sample.csv");

#[test]
fn month_bounds_handle_december_and_invalid_input() {
    assert_eq!(
        month_bounds(2026, 12).unwrap(),
        ("2026-12-01".into(), "2027-01-01".into())
    );
    assert_eq!(
        month_bounds(2026, 2).unwrap(),
        ("2026-02-01".into(), "2026-03-01".into())
    );
    assert!(month_bounds(2026, 13).is_err());
    assert!(month_bounds(2026, 0).is_err());
}

#[test]
fn summarize_groups_ranks_and_skips_internal_transfers() {
    let entries = vec![
        (-1_000, "Żywność".to_string()),
        (-2_500, "Żywność".to_string()),
        (-9_000, "Transport".to_string()),
        (500_000, "Wynagrodzenie".to_string()),
        (-100_000, "Przelewy własne".to_string()),
    ];

    let summary = summarize(2026, 10, &entries, false);
    assert_eq!(summary.expense_cents, 12_500);
    assert_eq!(summary.income_cents, 500_000);
    assert_eq!(summary.balance_cents, 487_500);
    assert_eq!(summary.transaction_count, 4);
    assert_eq!(
        summary.internal_count, 1,
        "left out of the totals but still reported"
    );
    assert_eq!(summary.expenses[0].category, "Transport");
    assert_eq!(
        summary.expenses[1],
        CategoryTotal {
            category: "Żywność".into(),
            cents: 3_500,
            count: 2
        }
    );

    let with_internal = summarize(2026, 10, &entries, true);
    assert_eq!(with_internal.expense_cents, 112_500);
}

#[test]
fn month_summary_and_available_months_read_the_ledger() {
    let db = open_in_memory();
    import_text(&db, Bank::Mbank, "october.csv", MBANK).unwrap();
    import_text(&db, Bank::Pekao, "november.csv", PEKAO).unwrap();

    assert_eq!(available_months(&db).unwrap(), vec!["2026-11", "2026-10"]);

    let october = month_summary(&db, 2026, 10, false).unwrap();
    assert_eq!(october.income_cents, 500_000);
    assert_eq!(
        october.expense_cents,
        11_408 + 1_323 + 1_323 + 13_500 + 200_000
    );

    let rent = finance_lib::ledger::transactions::list(
        &db,
        &finance_lib::ledger::transactions::TransactionFilter {
            search: Some("wspolne".into()),
            ..Default::default()
        },
    )
    .unwrap()
    .items
    .remove(0);
    finance_lib::ledger::transactions::update(
        &db,
        rent.id,
        &finance_lib::ledger::transactions::TransactionPatch {
            shared: Some(true),
            ..Default::default()
        },
        false,
    )
    .unwrap();
    let after = month_summary(&db, 2026, 10, false).unwrap();
    assert_eq!(
        after.expense_cents, october.expense_cents,
        "what you shared still counts in your own overview"
    );

    let empty = month_summary(&db, 2025, 1, false).unwrap();
    assert_eq!(
        (
            empty.income_cents,
            empty.expense_cents,
            empty.transaction_count
        ),
        (0, 0, 0)
    );
}

#[test]
fn internal_transfers_only_count_when_asked() {
    let db = open_in_memory();
    import_text(&db, Bank::Pekao, "november.csv", PEKAO).unwrap();

    let without = month_summary(&db, 2026, 11, false).unwrap();
    let with = month_summary(&db, 2026, 11, true).unwrap();
    assert_eq!(with.income_cents - without.income_cents, 1_100_000);
    let _ = TransactionFilter::default();
}
