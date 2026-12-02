use finance_lib::{
    import::Bank,
    ledger::{imports::import_text, sheet::parse_csv, transactions::*},
    share::{self, folder::MERGED_FILE, volume::SystemVolumes},
    storage::{
        db::{open_in_memory, Db},
        settings::Settings,
    },
};

const MBANK: &str = include_str!("../fixtures/mbank-utf8.csv");
const PEKAO: &str = include_str!("../fixtures/pekao-sample.csv");

fn settings(folder: &std::path::Path, person: &str) -> Settings {
    Settings {
        person_name: person.into(),
        sync_folder: folder.to_string_lossy().into_owned(),
        ..Settings::default()
    }
}

/// Imports a statement and shares everything except clothing, the way a person
/// would by hand: nothing is shared on its own.
fn ledger(bank: Bank, text: &str) -> Db {
    let db = open_in_memory();
    import_text(&db, bank, "file.csv", text).unwrap();
    for item in list_all(&db, &TransactionFilter::default()).unwrap() {
        update(
            &db,
            item.id,
            &TransactionPatch {
                shared: Some(item.category != "Odzież"),
                ..Default::default()
            },
            false,
        )
        .unwrap();
    }
    db
}

fn push(db: &Db, config: &Settings) -> anyhow::Result<share::SyncReport> {
    let store = share::open_store(config, &SystemVolumes)?;
    share::sync(db, &config.person_name, &store)
}

fn read(config: &Settings) -> Vec<finance_lib::ledger::sheet::SheetRow> {
    let store = share::open_store(config, &SystemVolumes).unwrap();
    share::load_rows(&store).unwrap()
}

#[test]
fn publishes_only_shared_transactions_in_the_spreadsheet_format() {
    let dir = tempfile::tempdir().unwrap();
    let db = ledger(Bank::Mbank, MBANK);
    let shared = list(
        &db,
        &TransactionFilter {
            shared: Some(true),
            ..Default::default()
        },
    )
    .unwrap()
    .total;

    let report = push(&db, &settings(dir.path(), "Alex")).unwrap();
    assert_eq!(report.pushed as i64, shared);
    assert_eq!(report.people, 1);

    let text = std::fs::read_to_string(dir.path().join("transactions-alex.csv")).unwrap();
    assert!(text.starts_with("\u{feff}DATA;TYP;KATEGORIA;ILOŚĆ;OSOBA;WSPÓLNE;OPIS\r\n"));
    let (rows, _) = parse_csv(&text);
    assert_eq!(rows.len() as i64, shared);
    assert!(rows.iter().all(|row| row.shared && row.person == "Alex"));
    assert!(
        !rows.iter().any(|row| row.description == "CCC"),
        "personal rows stay local"
    );
}

#[test]
fn two_people_see_each_other_and_the_merged_file_has_both() {
    let dir = tempfile::tempdir().unwrap();
    let alex = ledger(Bank::Mbank, MBANK);
    let sam = ledger(Bank::Pekao, PEKAO);

    push(&alex, &settings(dir.path(), "Alex")).unwrap();
    let report = push(&sam, &settings(dir.path(), "Sam")).unwrap();
    assert_eq!(report.people, 2);

    let seen = read(&settings(dir.path(), "Alex"));
    assert!(
        seen.iter().any(|row| row.person == "Alex") && seen.iter().any(|row| row.person == "Sam")
    );

    let (merged, unreadable) =
        parse_csv(&std::fs::read_to_string(dir.path().join(MERGED_FILE)).unwrap());
    assert_eq!((merged.len(), unreadable), (seen.len(), 0));
    assert_eq!(report.merged, merged.len());
    assert!(merged.windows(2).all(|pair| pair[0].date <= pair[1].date));
}

#[test]
fn unsharing_a_transaction_removes_it_on_the_next_sync() {
    let dir = tempfile::tempdir().unwrap();
    let db = ledger(Bank::Mbank, MBANK);
    let config = settings(dir.path(), "Alex");
    let before = push(&db, &config).unwrap().pushed;

    let item = list(
        &db,
        &TransactionFilter {
            shared: Some(true),
            ..Default::default()
        },
    )
    .unwrap()
    .items
    .remove(0);
    update(
        &db,
        item.id,
        &TransactionPatch {
            shared: Some(false),
            ..Default::default()
        },
        false,
    )
    .unwrap();

    assert_eq!(push(&db, &config).unwrap().pushed, before - 1);
}

#[test]
fn needs_a_folder_and_a_name() {
    let dir = tempfile::tempdir().unwrap();
    let db = ledger(Bank::Mbank, MBANK);

    assert!(push(&db, &Settings::default()).is_err());
    let error = push(&db, &settings(dir.path(), ""))
        .unwrap_err()
        .to_string();
    assert!(error.contains("name"), "{error}");
    assert!(push(&db, &settings(&dir.path().join("missing"), "Alex")).is_err());
}
