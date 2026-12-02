use finance_lib::import::{self, decode::decode, pekao::parse, Bank};

fn sample() -> String {
    decode(include_bytes!("../fixtures/pekao-sample.csv"))
}

#[test]
fn detects_the_bank() {
    assert_eq!(import::detect(&sample()), Some(Bank::Pekao));
    assert_eq!(import::detect("nothing to see"), None);
}

#[test]
fn parses_rows_by_column_name() {
    let parsed = parse(&sample()).unwrap();
    assert_eq!(parsed.transactions.len(), 9);

    let first = &parsed.transactions[0];
    assert_eq!(first.date, "2026-11-30");
    assert_eq!(first.amount_cents, -7_708);
    assert_eq!(first.description, "SKLEP SPOZYWCZY NR 1 KRAKOW");
    assert_eq!(first.bank_category.as_deref(), Some("Artykuły spożywcze"));
    assert_eq!(first.unique, "C000000000000001");
}

#[test]
fn skips_other_currencies_with_a_warning() {
    let parsed = parse(&sample()).unwrap();
    assert_eq!(
        parsed.warnings,
        vec!["1 row in other currencies than PLN were skipped.".to_string()]
    );
    assert!(parsed
        .transactions
        .iter()
        .all(|t| !t.description.contains("ZAGRANICZNE")));
}

#[test]
fn drops_meaningless_titles_and_keeps_useful_ones() {
    let parsed = parse(&sample()).unwrap();
    assert_eq!(parsed.transactions[4].description, "ODSETKI OD DEPOZYTU");
    assert_eq!(parsed.transactions[5].description, "HELP.HBOMAX.COM PRAGUE");
    assert_eq!(parsed.transactions[6].description, "SKLEP ONLINE");
    assert_eq!(
        parsed.transactions[8].description,
        "JAN PRZYKŁADOWY – Przelew środków"
    );
    assert_eq!(parsed.transactions[8].amount_cents, 1_100_000);
}

#[test]
fn rejects_other_files() {
    assert!(parse("DATA;KWOTA\n1;2\n").is_err());
}
