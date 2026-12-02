use finance_lib::storage::settings::*;

#[test]
fn defaults_before_first_run() {
    let db = finance_lib::storage::db::open_in_memory();
    let settings = load(&db).unwrap();
    assert_eq!(settings.bank, "");
    assert_eq!(settings.palette, "emerald");
    assert_eq!(settings.density, "comfortable");
}

#[test]
fn roundtrip_and_sanitize() {
    let db = finance_lib::storage::db::open_in_memory();
    let saved = save(
        &db,
        Settings {
            theme: "neon".into(),
            bank: "unknown".into(),
            person_name: "  Alex   Example  ".into(),
            palette: "not valid!".into(),
            density: "huge".into(),
            sync_folder: "  /Volumes/share/finance  ".into(),
            ..Settings::default()
        },
    )
    .unwrap();
    assert_eq!(saved.theme, "system");
    assert_eq!(saved.bank, "");
    assert_eq!(saved.person_name, "Alex Example");
    assert_eq!(saved.palette, "emerald");
    assert_eq!(saved.density, "comfortable");
    assert_eq!(saved.sync_folder, "/Volumes/share/finance");

    let stored = save(
        &db,
        Settings {
            bank: "mbank".into(),
            theme: "dark".into(),
            ..Settings::default()
        },
    )
    .unwrap();
    let loaded = load(&db).unwrap();
    assert_eq!(loaded.bank, stored.bank);
    assert_eq!(loaded.theme, "dark");
}

#[test]
fn sanitizes_the_language() {
    let db = finance_lib::storage::db::open_in_memory();
    let saved = save(
        &db,
        Settings {
            language: "klingon".into(),
            ..Settings::default()
        },
    )
    .unwrap();
    assert_eq!(saved.language, "system");
    assert_eq!(
        save(
            &db,
            Settings {
                language: "pl".into(),
                ..Settings::default()
            }
        )
        .unwrap()
        .language,
        "pl"
    );
}

#[test]
fn keeps_only_the_host_of_the_nas() {
    let db = finance_lib::storage::db::open_in_memory();
    let host = |value: &str| {
        save(
            &db,
            Settings {
                sync_host: value.into(),
                ..Settings::default()
            },
        )
        .unwrap()
        .sync_host
    };

    assert_eq!(host("  nas.example.net "), "nas.example.net");
    assert_eq!(
        host("smb://nas.example.net/share/folder"),
        "nas.example.net"
    );
    assert_eq!(host("smb://alex@nas.example.net/share"), "nas.example.net");
    assert_eq!(host("100.64.0.7"), "100.64.0.7");
    assert_eq!(host("bad host!"), "");
    assert_eq!(host(""), "");
}

#[test]
fn remembers_collapsed_category_lists() {
    let db = finance_lib::storage::db::open_in_memory();
    assert!(!load(&db).unwrap().expense_categories_hidden);
    save(
        &db,
        Settings {
            expense_categories_hidden: true,
            ..Settings::default()
        },
    )
    .unwrap();
    let loaded = load(&db).unwrap();
    assert!(loaded.expense_categories_hidden && !loaded.income_categories_hidden);
}
