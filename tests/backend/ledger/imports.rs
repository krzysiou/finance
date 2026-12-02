use finance_lib::{
    import::Bank,
    ledger::{
        imports::{self, import_file, import_text},
        transactions::{self, Transaction, TransactionFilter, TransactionPatch},
    },
    storage::db::{open_in_memory, Db},
};

const MBANK: &str = include_str!("../fixtures/mbank-utf8.csv");
const PEKAO: &str = include_str!("../fixtures/pekao-sample.csv");

fn all(db: &Db) -> Vec<Transaction> {
    transactions::list(db, &TransactionFilter::default())
        .unwrap()
        .items
}

#[test]
fn imports_and_categorizes() {
    let db = open_in_memory();
    let report = import_text(&db, Bank::Mbank, "october.csv", MBANK).unwrap();
    assert_eq!(
        (report.row_count, report.new_count, report.duplicate_count),
        (7, 7, 0)
    );

    let items = all(&db);
    let by = |text: &str| {
        items
            .iter()
            .find(|t| t.raw_description.contains(text))
            .unwrap()
            .clone()
    };

    let shoes = by("CCC");
    assert_eq!(
        (shoes.description.as_str(), shoes.category.as_str()),
        ("CCC", "Odzież")
    );
    assert!(!shoes.shared);

    let groceries = by("BIEDRONKA");
    assert_eq!(
        (groceries.description.as_str(), groceries.category.as_str()),
        ("Biedronka", "Żywność")
    );
    assert!(!groceries.shared, "nothing is shared until you say so");

    assert_eq!(by("Wynagrodzenie").category, "Wynagrodzenie");
    assert_eq!(by("Oszczędności").category, "Przelewy własne");
    assert!(!by("Oszczędności").shared);
}

#[test]
fn identical_rows_in_one_file_are_kept_but_a_second_upload_adds_nothing() {
    let db = open_in_memory();
    import_text(&db, Bank::Mbank, "a.csv", MBANK).unwrap();
    assert_eq!(
        all(&db)
            .iter()
            .filter(|t| t.description == "Biedronka")
            .count(),
        2
    );

    let again = import_text(&db, Bank::Mbank, "a-again.csv", MBANK).unwrap();
    assert_eq!((again.new_count, again.duplicate_count), (0, 7));
    assert_eq!(again.import_id, None);
    assert_eq!(all(&db).len(), 7);
    assert_eq!(imports::list(&db).unwrap().len(), 1);
}

#[test]
fn overlapping_uploads_only_add_new_rows() {
    let db = open_in_memory();
    let first_half: String = MBANK
        .lines()
        .filter(|line| !line.starts_with("2026-10-05") && !line.starts_with("2026-10-06"))
        .collect::<Vec<_>>()
        .join("\n");
    let first = import_text(&db, Bank::Mbank, "first.csv", &first_half).unwrap();
    assert_eq!(first.new_count, 5);

    let second = import_text(&db, Bank::Mbank, "second.csv", MBANK).unwrap();
    assert_eq!(
        (second.row_count, second.new_count, second.duplicate_count),
        (7, 2, 5)
    );
    assert_eq!(all(&db).len(), 7);
}

#[test]
fn history_and_delete() {
    let db = open_in_memory();
    import_text(&db, Bank::Mbank, "october.csv", MBANK).unwrap();
    let report = import_text(&db, Bank::Pekao, "november.csv", PEKAO).unwrap();
    assert_eq!(report.warnings.len(), 1);

    let history = imports::list(&db).unwrap();
    assert_eq!(history.len(), 2);
    assert_eq!(history[0].file_name, "november.csv");
    assert_eq!(history[0].bank, "pekao");
    assert_eq!(history[1].date_from.as_deref(), Some("2026-10-01"));
    assert_eq!(history[1].date_to.as_deref(), Some("2026-10-06"));

    assert_eq!(all(&db).len(), 16);
    imports::delete(&db, history[0].id).unwrap();
    assert_eq!(all(&db).len(), 7);
}

#[test]
fn a_file_from_the_other_bank_is_rejected_with_a_hint() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("statement.csv");
    std::fs::write(&path, PEKAO).unwrap();

    let db = open_in_memory();
    let error = import_file(&db, Bank::Mbank, &path)
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("Pekao") && error.contains("mBank"),
        "{error}"
    );
    assert!(all(&db).is_empty());
}

#[test]
fn reads_windows_1250_files_from_disk() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("mbank.csv");
    std::fs::write(&path, include_bytes!("../fixtures/mbank-sample.csv")).unwrap();

    let db = open_in_memory();
    let report = import_file(&db, Bank::Mbank, &path).unwrap();
    assert_eq!(report.file_name, "mbank.csv");
    assert!(all(&db)
        .iter()
        .any(|t| t.raw_description.contains("WSPÓLNE WYDATKI WRZESIEŃ")));
}

#[test]
fn remembered_rules_apply_to_later_uploads() {
    let db = open_in_memory();
    let first_half: String = MBANK
        .lines()
        .filter(|line| !line.starts_with("2026-10-02"))
        .collect::<Vec<_>>()
        .join("\n");
    import_text(&db, Bank::Mbank, "first.csv", &first_half).unwrap();

    let groceries = all(&db)
        .into_iter()
        .find(|t| t.description == "Biedronka")
        .unwrap();
    transactions::update(
        &db,
        groceries.id,
        &TransactionPatch {
            category: Some("Dzieci".into()),
            ..Default::default()
        },
        true,
    )
    .unwrap();

    import_text(&db, Bank::Mbank, "second.csv", MBANK).unwrap();
    let later: Vec<_> = all(&db)
        .into_iter()
        .filter(|t| t.description == "Biedronka")
        .collect();
    assert_eq!(later.len(), 2);
    assert!(later.iter().all(|t| t.category == "Dzieci" && !t.shared));
}

/// The statement with only the rows dated within the range; other lines stay.
fn lines_between(from: &str, to: &str) -> String {
    let is_row = |head: &str| head.len() == 10 && head.starts_with("20");
    MBANK
        .lines()
        .filter(|line| match line.get(..10) {
            Some(head) if is_row(head) => head >= from && head <= to,
            _ => true,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn a_wider_upload_after_a_narrower_one_only_adds_what_is_missing() {
    let db = open_in_memory();
    let late = import_text(
        &db,
        Bank::Mbank,
        "late.csv",
        &lines_between("2026-10-05", "2026-10-31"),
    )
    .unwrap();
    let whole = import_text(&db, Bank::Mbank, "whole.csv", MBANK).unwrap();
    assert_eq!(late.new_count + whole.new_count, 7);
    assert_eq!(whole.duplicate_count, late.new_count);
    assert_eq!(all(&db).len(), 7);

    // The wider upload is linked to every row it held, new or already known.
    let shown = transactions::list(
        &db,
        &TransactionFilter {
            import_id: whole.import_id,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(shown.total, 7);
}

#[test]
fn deleting_an_upload_keeps_rows_another_upload_also_held() {
    let db = open_in_memory();
    let late = import_text(
        &db,
        Bank::Mbank,
        "late.csv",
        &lines_between("2026-10-05", "2026-10-31"),
    )
    .unwrap();
    let whole = import_text(&db, Bank::Mbank, "whole.csv", MBANK).unwrap();

    imports::delete(&db, late.import_id.unwrap()).unwrap();
    assert_eq!(all(&db).len(), 7, "the wider upload still holds every row");

    imports::delete(&db, whole.import_id.unwrap()).unwrap();
    assert!(all(&db).is_empty());
}

#[test]
fn reuploading_after_deleting_the_wider_file_restores_nothing_twice() {
    let db = open_in_memory();
    let whole = import_text(&db, Bank::Mbank, "whole.csv", MBANK).unwrap();
    let late = import_text(
        &db,
        Bank::Mbank,
        "late.csv",
        &lines_between("2026-10-05", "2026-10-31"),
    )
    .unwrap();
    assert_eq!(late.import_id, None);

    imports::delete(&db, whole.import_id.unwrap()).unwrap();
    assert!(all(&db).is_empty());
    assert_eq!(
        import_text(&db, Bank::Mbank, "again.csv", MBANK)
            .unwrap()
            .new_count,
        7
    );
}

#[test]
fn renames_an_upload_without_touching_its_transactions() {
    let db = open_in_memory();
    let report = import_text(&db, Bank::Mbank, "export (3).csv", MBANK).unwrap();
    let id = report.import_id.unwrap();

    imports::rename(&db, id, "  October   statement ").unwrap();
    assert_eq!(
        imports::list(&db).unwrap()[0].file_name,
        "October statement"
    );
    assert_eq!(all(&db).len(), 7);
    assert_eq!(all(&db)[0].file_name, "October statement");

    assert!(imports::rename(&db, id, "   ").is_err());
    assert!(imports::rename(&db, id, &"x".repeat(121)).is_err());
    assert!(imports::rename(&db, 9999, "Nope").is_err());
}
