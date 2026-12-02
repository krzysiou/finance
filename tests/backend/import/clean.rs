use finance_lib::import::clean::*;

#[test]
fn normalizes_text() {
    assert_eq!(normalize("  Żabka  Z6509 K.2 "), "zabka z6509 k 2");
    assert_eq!(
        normalize("Wynagrodzenie za WRZESIEŃ"),
        "wynagrodzenie za wrzesien"
    );
}

#[test]
fn rule_key_drops_tokens_with_digits() {
    assert_eq!(rule_key("ZABKA Z6509 K.2 KRAKOW"), "zabka k krakow");
    assert_eq!(
        rule_key("ZABKA Z1234 K.9 KRAKOW"),
        rule_key("ZABKA Z6509 K.2 KRAKOW")
    );
}

#[test]
fn splits_quoted_fields() {
    assert_eq!(
        split_fields(r#"a;"b;c";"d ""q"" e";;f"#, ';'),
        vec!["a", "b;c", r#"d "q" e"#, "", "f"]
    );
    assert_eq!(
        split_fields("x;stray \" quote;y", ';'),
        vec!["x", "stray \" quote", "y"]
    );
}

#[test]
fn strips_card_date_suffix() {
    assert_eq!(
        strip_transaction_date("SHOP  KRAKOW      DATA TRANSAKCJI: 2026-09-30"),
        "SHOP KRAKOW"
    );
    assert_eq!(strip_transaction_date("Plain title"), "Plain title");
}

#[test]
fn joins_parts() {
    assert_eq!(join_parts("Shop", "Title"), "Shop – Title");
    assert_eq!(join_parts("Shop", ""), "Shop");
    assert_eq!(join_parts("", "Title"), "Title");
}

#[test]
fn converts_dates() {
    assert!(is_iso_date("2026-02-28"));
    assert!(!is_iso_date("2026-02-30"));
    assert_eq!(
        polish_date_to_iso("05.09.2025").as_deref(),
        Some("2025-09-05")
    );
    assert_eq!(polish_date_to_iso("2025-09-05"), None);
    assert_eq!(
        iso_date_to_polish("2025-09-05").as_deref(),
        Some("05.09.2025")
    );
}

#[test]
fn slugs_and_row_labels() {
    assert_eq!(slug("Zażółć Gęślą"), "zazolc-gesla");
    assert_eq!(slug("!!!"), "person");
    assert_eq!(rows(1), "1 row");
    assert_eq!(rows(3), "3 rows");
}
