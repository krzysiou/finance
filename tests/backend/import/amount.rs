use finance_lib::import::amount::*;

#[test]
fn parses_statement_amounts() {
    assert_eq!(parse_amount_cents("-2 000,00"), Some(-200_000));
    assert_eq!(parse_amount_cents("11 000,00"), Some(1_100_000));
    assert_eq!(parse_amount_cents("12,5 zł"), Some(1_250));
    assert_eq!(parse_amount_cents("+3.20 PLN"), Some(320));
    assert_eq!(parse_amount_cents("7"), Some(700));
    assert_eq!(parse_amount_cents("1.097,10"), Some(109_710));
    assert_eq!(parse_amount_cents("1.234,56"), Some(123_456));
    assert_eq!(parse_amount_cents("1,097.10 PLN"), Some(109_710));
    assert_eq!(parse_amount_cents("−0,05"), Some(-5));
    assert_eq!(parse_amount_cents("6\u{a0}466,44"), Some(646_644));
}

#[test]
fn rejects_garbage() {
    assert_eq!(parse_amount_cents(""), None);
    assert_eq!(parse_amount_cents("abc"), None);
    assert_eq!(parse_amount_cents("1,234"), None);
    assert_eq!(parse_amount_cents("154,99335,2"), None);
    assert_eq!(parse_amount_cents("1.234.567"), None);
    assert_eq!(parse_amount_cents(","), None);
}

#[test]
fn formats_for_the_spreadsheet() {
    assert_eq!(format_amount(646_644), "6466,44");
    assert_eq!(format_amount(-5), "0,05");
    assert_eq!(format_amount(1_200), "12,00");
}
