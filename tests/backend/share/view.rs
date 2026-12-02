use finance_lib::{ledger::sheet::SheetRow, share::view::*};

fn row(person: &str, date: &str, cents: i64, category: &str, shared: bool) -> SheetRow {
    SheetRow {
        date: date.into(),
        amount_cents: cents,
        category: category.into(),
        person: person.into(),
        shared,
        description: "x".into(),
    }
}

fn rows() -> Vec<SheetRow> {
    vec![
        row("Alex", "2026-10-02", -30_000, "Mieszkanie", true),
        row("Alex", "2026-10-05", -10_000, "Żywność", true),
        row("Sam", "2026-10-03", -20_000, "Żywność", true),
        row("Sam", "2026-10-04", 500_000, "Wynagrodzenie", true),
        row("Sam", "2026-10-06", -99_999, "Odzież", false),
        row("Sam", "2026-10-07", -50_000, "Przelewy własne", true),
        row("Sam", "2026-09-30", -1_000, "Żywność", true),
    ]
}

#[test]
fn lists_months_with_shared_transactions() {
    assert_eq!(months(&rows()), vec!["2026-10", "2026-09"]);
    assert!(months(&[row("Alex", "2026-01-01", -1, "x", false)]).is_empty());
}

#[test]
fn summarizes_only_shared_rows_of_the_month() {
    let month = month_view(&rows(), 2026, 10, false).unwrap();
    assert_eq!(month.summary.expense_cents, 60_000);
    assert_eq!(month.summary.income_cents, 500_000);
    assert_eq!(month.transactions.len(), 4);
    assert_eq!(month.transactions[0].date, "2026-10-05");

    let with_internal = month_view(&rows(), 2026, 10, true).unwrap();
    assert_eq!(with_internal.summary.expense_cents, 110_000);
}

#[test]
fn totals_per_person_and_settlement() {
    let month = month_view(&rows(), 2026, 10, false).unwrap();
    let alex = month.people.iter().find(|p| p.person == "Alex").unwrap();
    let sam = month.people.iter().find(|p| p.person == "Sam").unwrap();
    assert_eq!((alex.expense_cents, alex.count), (40_000, 2));
    assert_eq!((sam.expense_cents, sam.income_cents), (20_000, 500_000));

    assert_eq!(
        month.settlement,
        Some(Settlement {
            from: "Sam".into(),
            to: "Alex".into(),
            cents: 10_000
        })
    );
}

#[test]
fn nobody_owes_when_even_or_not_a_pair() {
    let even = vec![
        row("Alex", "2026-10-02", -100, "Żywność", true),
        row("Sam", "2026-10-03", -100, "Żywność", true),
    ];
    assert_eq!(month_view(&even, 2026, 10, false).unwrap().settlement, None);

    let mut three = even.clone();
    three.push(row("Kim", "2026-10-03", -500, "Żywność", true));
    assert_eq!(
        month_view(&three, 2026, 10, false).unwrap().settlement,
        None
    );

    assert_eq!(month_view(&[], 2026, 10, false).unwrap().settlement, None);
    assert!(month_view(&even, 2026, 13, false).is_err());
}
