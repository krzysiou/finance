use finance_lib::{
    ledger::{
        categories,
        imports::import_file,
        sheet_import::*,
        transactions::{self, Transaction, TransactionFilter},
    },
    storage::db::{open_in_memory, Db},
};

const SHEET: &str = "\u{feff}TRANSAKCJE;;;;;;\r\n\
;;;;;;\r\n\
DATA;TYP;KATEGORIA;ILOŚĆ;OSOBA;WSPÓLNE;OPIS\r\n\
01.09.2025;Wydatek;Mieszkanie;12,00 zł;Alex;Tak;Ikea\r\n\
01.09.2025;Wydatek;Mieszkanie;12,00 zł;Alex;Tak;Ikea\r\n\
05.09.2025;Przychód;Praca;6 466,44 zł;Sam;Tak;Salary\r\n\
06.09.2025;Wydatek;Wydatki bieżące;20,15 zł;Alex;Nie;Biedronka\r\n\
07.09.2025;Wydatek;Wesele;90,00 zł;Alex;Nie;Gift\r\n\
08.09.2025;Wydatek;Dziwna;10,00 zł;Alex;Nie;Something\r\n\
09.09.2025;Wydatek;Inne;1,00 zł;Alex;Nie;Misc\r\n\
10.09.2025;Przychód;Praca;1 000,00 zł;Alex;Nie;Pay\r\n";

fn all(db: &Db) -> Vec<Transaction> {
    transactions::list(db, &TransactionFilter::default())
        .unwrap()
        .items
}

fn upload(db: &Db, text: &str) -> anyhow::Result<finance_lib::ledger::imports::ImportReport> {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sheet.csv");
    std::fs::write(&path, text).unwrap();
    import_file(db, finance_lib::import::Bank::Mbank, &path)
}

#[test]
fn recognizes_the_layout_by_its_header() {
    assert!(is_sheet(SHEET));
    assert!(is_sheet("DATA,TYP,KATEGORIA,ILOŚĆ,OSOBA,WSPÓLNE,OPIS\n"));
    assert!(!is_sheet("#Data operacji;#Opis operacji;#Rachunek\n"));
}

#[test]
fn uploads_every_row_with_categories_and_sharing() {
    let db = open_in_memory();
    let report = upload(&db, SHEET).unwrap();
    assert_eq!(
        (report.row_count, report.new_count, report.duplicate_count),
        (8, 8, 0)
    );
    assert_eq!(report.warnings.len(), 1);
    assert!(report.warnings[0].contains("Dziwna (1)"));

    let items = all(&db);
    let by = |text: &str| items.iter().find(|item| item.description == text).unwrap();
    assert_eq!(by("Ikea").category, "Mieszkanie");
    assert_eq!(
        items
            .iter()
            .filter(|item| item.description == "Ikea")
            .count(),
        2
    );
    assert_eq!(items.iter().filter(|item| item.shared).count(), 3);
    assert_eq!(
        by("Biedronka").category,
        "Żywność",
        "decided by the merchant"
    );
    assert_eq!(by("Gift").category, "Prezenty i okazje");
    assert_eq!(by("Gift").amount_cents, -9_000);
    assert_eq!(by("Pay").category, "Wynagrodzenie");
    assert_eq!(by("Misc").category, categories::FALLBACK_EXPENSE);
    assert_eq!(by("Something").category, categories::FALLBACK_EXPENSE);
    assert_eq!(
        by("Salary").category,
        "Wynagrodzenie",
        "the person column does not matter"
    );
}

#[test]
fn uploading_twice_adds_nothing_more() {
    let db = open_in_memory();
    upload(&db, SHEET).unwrap();
    let again = upload(&db, SHEET).unwrap();
    assert_eq!(
        (again.new_count, again.duplicate_count, again.import_id),
        (0, 8, None)
    );
    assert_eq!(all(&db).len(), 8);
}

#[test]
fn understands_comma_files() {
    let comma = "DATA,TYP,KATEGORIA,ILOŚĆ,OSOBA,WSPÓLNE,OPIS\n\
01.09.2025,Wydatek,Żywność,\"1 234,50 zł\",Alex,Tak,\"Shop, big\"\n";
    assert_eq!(detect_delimiter(comma), ',');
    let db = open_in_memory();
    assert_eq!(upload(&db, comma).unwrap().new_count, 1);
    let item = &all(&db)[0];
    assert_eq!(
        (item.amount_cents, item.description.as_str()),
        (-123_450, "Shop, big")
    );
}

#[test]
fn reads_a_table_that_starts_in_the_second_column() {
    let sheet =
        ",,,,,,,,\n,TRANSAKCJE,,,,,,,\n,,,,,,,,\n,DATA,TYP,KATEGORIA,ILOŚĆ,OSOBA,WSPÓLNE,OPIS,\n\
,01.09.2025,Wydatek,Mieszkanie,\"12,00 zł\",Alex,Tak,Ikea,\n\
,05.09.2025,Przychód,Praca,\"6 466,44 zł\",Sam,Tak,Salary,\n\
,06.09.2025,Wydatek,Uroda,\"17,99 zł\",alex,Nie,Rossman,\n";
    assert!(is_sheet(sheet));
    let db = open_in_memory();
    assert_eq!(upload(&db, sheet).unwrap().new_count, 3);
    let items = all(&db);
    assert_eq!(
        items
            .iter()
            .find(|item| item.description == "Ikea")
            .unwrap()
            .amount_cents,
        -1_200
    );
    assert_eq!(items.iter().filter(|item| item.shared).count(), 2);
}

#[test]
fn reports_rows_it_cannot_read_but_not_blank_ones() {
    let text = ",DATA,TYP,KATEGORIA,ILOŚĆ,OSOBA,WSPÓLNE,OPIS,\n\
,01.09.2025,Wydatek,Żywność,\"1.097,10\",Alex,Tak,Fine,\n\
,06.11.2025,Wydatek,Rozrywka,\"154,99335,2\",Alex,Nie,Broken,\n\
,,,,,,Nie,,\n\
,,,,,,Nie,,\n";
    let db = open_in_memory();
    let report = upload(&db, text).unwrap();
    assert_eq!(report.new_count, 1);
    assert_eq!(all(&db)[0].amount_cents, -109_710);
    assert_eq!(report.warnings.len(), 1);
    assert!(report.warnings[0].starts_with("1 row could not be read and was skipped"));
    assert!(report.warnings[0].contains("06.11.2025 Broken"));
}

#[test]
fn rejects_a_sheet_without_transactions() {
    let db = open_in_memory();
    let error = upload(&db, "DATA;TYP;KATEGORIA;ILOŚĆ;OSOBA;WSPÓLNE;OPIS\n")
        .unwrap_err()
        .to_string();
    assert!(error.contains("No transactions"), "{error}");
    assert!(all(&db).is_empty());
}
