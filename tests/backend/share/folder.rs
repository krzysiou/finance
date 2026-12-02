use finance_lib::{
    ledger::sheet::{to_csv, SheetRow},
    share::{folder::*, store::*},
};

fn row(person: &str, date: &str) -> SheetRow {
    SheetRow {
        date: date.into(),
        amount_cents: -100,
        category: "Żywność".into(),
        person: person.into(),
        shared: true,
        description: "Shop".into(),
    }
}

#[test]
fn names_person_files() {
    assert_eq!(person_file_name("Alex"), "transactions-alex.csv");
    assert_eq!(person_file_name("Zofia Żak"), "transactions-zofia-zak.csv");
    assert_eq!(person_file_name("!!!"), "transactions-person.csv");
}

#[test]
fn a_missing_or_empty_folder_is_an_error_and_is_never_created() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("not-mounted");

    assert!(FolderStore::open("")
        .err()
        .unwrap()
        .to_string()
        .contains("Choose the shared folder"));
    assert!(FolderStore::open(missing.to_str().unwrap())
        .err()
        .unwrap()
        .to_string()
        .contains("not found"));
    assert!(!missing.exists());
    assert!(FolderStore::open(dir.path().to_str().unwrap()).is_ok());
}

#[test]
fn writes_atomically_and_leaves_no_temporary_file() {
    let dir = tempfile::tempdir().unwrap();
    let store = FolderStore::open(dir.path().to_str().unwrap()).unwrap();
    store.write("file.csv", "one").unwrap();
    store.write("file.csv", "two").unwrap();

    assert_eq!(store.read("file.csv").unwrap(), b"two");
    assert_eq!(store.list().unwrap(), vec!["file.csv".to_string()]);
}

#[test]
fn reads_only_person_files() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("transactions-alex.csv"),
        to_csv(&[row("Alex", "2026-10-01")], true),
    )
    .unwrap();
    std::fs::write(
        dir.path().join("transactions-sam.csv"),
        to_csv(&[row("Sam", "2026-10-02")], true),
    )
    .unwrap();
    std::fs::write(
        dir.path().join(MERGED_FILE),
        to_csv(&[row("Alex", "2026-10-01"), row("Sam", "2026-10-02")], true),
    )
    .unwrap();
    std::fs::write(dir.path().join("notes.txt"), "ignore me").unwrap();

    let rows = read_all(&FolderStore::open(dir.path().to_str().unwrap()).unwrap()).unwrap();
    assert_eq!(
        rows.iter()
            .map(|row| row.person.as_str())
            .collect::<Vec<_>>(),
        vec!["Alex", "Sam"]
    );
}
