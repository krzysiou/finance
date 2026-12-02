use finance_lib::import::{self, decode::decode, mbank::parse, Bank};

fn sample() -> String {
    decode(include_bytes!("../fixtures/mbank-sample.csv"))
}

#[test]
fn detects_the_bank() {
    assert_eq!(import::detect(&sample()), Some(Bank::Mbank));
}

#[test]
fn parses_the_table_and_ignores_the_header_block() {
    let parsed = parse(&sample()).unwrap();
    assert_eq!(parsed.transactions.len(), 7);
    assert!(parsed.warnings.is_empty());

    let first = &parsed.transactions[0];
    assert_eq!(first.date, "2026-10-01");
    assert_eq!(first.amount_cents, -11_408);
    assert_eq!(first.description, "CCC.EU");
    assert_eq!(first.unique, "885,92");
}

#[test]
fn cleans_card_merchants() {
    let parsed = parse(&sample()).unwrap();
    assert_eq!(parsed.transactions[1].description, "JMP S.A. BIEDRONKA");
    assert_eq!(parsed.transactions[3].description, "Salon BeautyTime 61");
}

#[test]
fn combines_counterparty_and_title_for_transfers() {
    let parsed = parse(&sample()).unwrap();
    let transfer = &parsed.transactions[4];
    assert_eq!(
        transfer.description,
        "JAN PRZYKŁADOWY – WSPÓLNE WYDATKI WRZESIEŃ"
    );
    assert_eq!(transfer.amount_cents, -200_000);
    assert_eq!(parsed.transactions[5].amount_cents, 500_000);
}

#[test]
fn marks_internal_transfers() {
    let parsed = parse(&sample()).unwrap();
    assert_eq!(
        parsed.transactions[6].bank_category.as_deref(),
        Some("Przelew wewnętrzny")
    );
    assert_eq!(parsed.transactions[4].bank_category, None);
}

#[test]
fn rejects_other_files() {
    assert!(parse("just;some;text\n1;2;3\n").is_err());
}
