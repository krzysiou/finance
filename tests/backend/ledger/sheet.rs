use finance_lib::ledger::sheet::*;

fn row(date: &str, cents: i64, category: &str, shared: bool, description: &str) -> SheetRow {
    SheetRow {
        date: date.into(),
        amount_cents: cents,
        category: category.into(),
        person: "Alex".into(),
        shared,
        description: description.into(),
    }
}

#[test]
fn writes_the_spreadsheet_format() {
    let csv = to_csv(
        &[
            row("2025-09-05", -16_361, "Uroda i higiena", true, "Rossmann"),
            row(
                "2025-09-05",
                646_644,
                "Wynagrodzenie",
                true,
                "Firma; sp. z o.o.",
            ),
        ],
        true,
    );
    assert_eq!(
        csv,
        "\u{feff}DATA;TYP;KATEGORIA;ILOŚĆ;OSOBA;WSPÓLNE;OPIS\r\n\
         05.09.2025;Wydatek;Uroda i higiena;163,61;Alex;Tak;Rossmann\r\n\
         05.09.2025;Przychód;Wynagrodzenie;6466,44;Alex;Tak;\"Firma; sp. z o.o.\"\r\n"
    );
}

#[test]
fn header_is_optional() {
    let csv = to_csv(
        &[row("2025-09-01", -1_200, "Mieszkanie", false, "Ikea")],
        false,
    );
    assert_eq!(
        csv,
        "\u{feff}01.09.2025;Wydatek;Mieszkanie;12,00;Alex;Nie;Ikea\r\n"
    );
}

#[test]
fn neutralizes_formulas() {
    let csv = to_csv(
        &[row(
            "2025-09-01",
            -100,
            "Inne wydatki",
            true,
            "=HYPERLINK(\"x\")",
        )],
        false,
    );
    assert!(csv.contains(";\"'=HYPERLINK(\"\"x\"\")\"\r\n"), "{csv}");
}

#[test]
fn reads_back_what_it_wrote() {
    let rows = vec![
        row("2025-09-05", -16_361, "Uroda i higiena", true, "Rossmann"),
        row(
            "2025-09-05",
            646_644,
            "Wynagrodzenie",
            false,
            "Firma; \"sp.\" z o.o.",
        ),
        row("2025-09-06", -100, "Inne wydatki", true, "=1+1"),
    ];
    let (parsed, unreadable) = parse_csv(&to_csv(&rows, true));
    assert_eq!(unreadable, 0);
    assert_eq!(parsed, rows);
}

#[test]
fn counts_unreadable_lines_and_accepts_sheet_style_amounts() {
    let text = "DATA;TYP;KATEGORIA;ILOŚĆ;OSOBA;WSPÓLNE;OPIS\n\
                10.09.2025;Wydatek;Mieszkanie;1 500,00 zł;Alex;Tak;Materac\n\
                not a date;Wydatek;Mieszkanie;1;Alex;Tak;x\n\
                \n\
                11.09.2025;Nieznany;Mieszkanie;1;Alex;Tak;x\n";
    let (rows, unreadable) = parse_csv(text);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].amount_cents, -150_000);
    assert_eq!(unreadable, 2);
}
