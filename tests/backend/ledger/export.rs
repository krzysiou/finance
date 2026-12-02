use finance_lib::{
    import::Bank,
    ledger::{export::*, imports::import_text, sheet::parse_csv, transactions::*},
    storage::db::open_in_memory,
};

const MBANK: &str = include_str!("../fixtures/mbank-utf8.csv");

#[test]
fn exports_the_filtered_transactions_oldest_first() {
    let db = open_in_memory();
    import_text(&db, Bank::Mbank, "october.csv", MBANK).unwrap();

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("export.csv");
    let filter = TransactionFilter {
        kind: Some("expense".into()),
        ..Default::default()
    };
    let count = export_to_file(&db, &filter, "Alex", &path).unwrap();
    assert_eq!(count, 6);

    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.starts_with("\u{feff}DATA;TYP;KATEGORIA;ILOŚĆ;OSOBA;WSPÓLNE;OPIS\r\n"));

    let (rows, unreadable) = parse_csv(&text);
    assert_eq!(unreadable, 0);
    assert_eq!(rows.len(), 6);
    assert!(rows
        .iter()
        .all(|row| row.person == "Alex" && row.amount_cents < 0));
    assert_eq!(rows[0].date, "2026-10-01");
    assert!(rows.windows(2).all(|pair| pair[0].date <= pair[1].date));
}

#[test]
fn converts_transactions_to_rows() {
    let db = open_in_memory();
    import_text(&db, Bank::Mbank, "october.csv", MBANK).unwrap();
    let items = list_all(&db, &TransactionFilter::default()).unwrap();
    let rows = to_rows(&items, "Sam");
    assert_eq!(rows.len(), items.len());
    assert!(rows
        .iter()
        .zip(&items)
        .all(|(row, item)| row.shared == item.shared && row.amount_cents == item.amount_cents));
}
