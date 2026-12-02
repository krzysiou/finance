use finance_lib::{
    import::Bank,
    ledger::{categories::*, imports, transactions},
    storage::db::open_in_memory,
};

#[test]
fn guesses_known_merchants_and_bank_categories() {
    let groceries = guess("ZABKA Z6509 K.2 KRAKOW", -550, Some("Artykuły spożywcze"));
    assert_eq!(
        groceries,
        Guess {
            category: "Żywność".into(),
            merchant: Some("Żabka".into())
        }
    );

    assert_eq!(
        guess("HELP.HBOMAX.COM PRAGUE", -1999, Some("Bez kategorii")).category,
        "Rozrywka"
    );
    assert_eq!(
        guess("Salon BeautyTime 61", -13500, None).category,
        "Uroda i higiena"
    );
    assert_eq!(
        guess("SEPHORAPOLSKASP.ZO./KRAKOW", -11500, None).category,
        "Uroda i higiena"
    );
    assert_eq!(
        guess("Some local shop", -100, Some("Lekarstwa")).category,
        "Zdrowie"
    );
    assert_eq!(
        guess("Some local shop", -100, None).category,
        FALLBACK_EXPENSE
    );
}

#[test]
fn maps_every_pekao_category() {
    let cases = [
        ("Artykuły spożywcze", -100, "Żywność"),
        ("Restauracje i kawiarnie", -100, "Restauracje i kawiarnie"),
        ("Czynsz", -100, "Mieszkanie"),
        ("Sprzęt AGD i RTV", -100, "Mieszkanie"),
        ("Prąd", -100, "Media i internet"),
        ("Internet, TV, telefon", -100, "Media i internet"),
        ("Podatki", -100, "Rachunki i opłaty"),
        ("Paliwo", -100, "Transport"),
        ("Hotele", -100, "Wakacje"),
        ("Kosmetyki", -100, "Uroda i higiena"),
        ("Obuwie", -100, "Odzież"),
        ("Prezenty, upominki", -100, "Prezenty i okazje"),
        ("Zabawki", -100, "Dzieci"),
        ("Lekarstwa", -100, "Zdrowie"),
        ("Kursy i szkolenia", -100, "Edukacja"),
        ("Zakupy przez internet", -100, FALLBACK_EXPENSE),
        ("Wypłata z bankomatu", -100, FALLBACK_EXPENSE),
        ("Bez kategorii", -100, FALLBACK_EXPENSE),
        ("Wynagrodzenie", 100, "Wynagrodzenie"),
        ("Premia, nagroda", 100, "Wynagrodzenie"),
        ("Sprzedaż", 100, FALLBACK_INCOME),
        ("Wpłata w bankomacie", 100, INTERNAL),
        ("Przelew wewnętrzny", -100, INTERNAL),
        ("PRZELEW WEWNĘTRZNY", 100, INTERNAL),
    ];
    for (bank, amount, expected) in cases {
        assert_eq!(
            guess("Unknown counterparty", amount, Some(bank)).category,
            expected,
            "{bank}"
        );
    }
}

#[test]
fn short_keywords_must_be_whole_words() {
    assert_eq!(guess("CCC.EU", -100, None).category, "Odzież");
    assert_eq!(
        guess("ACCCOUNT SERVICES", -100, None).category,
        FALLBACK_EXPENSE
    );
    assert_eq!(
        guess("Player One Games", -100, None).category,
        FALLBACK_EXPENSE
    );
}

#[test]
fn guesses_income() {
    assert_eq!(
        guess(
            "FIRMA SP. Z O.O. – Wynagrodzenie za wrzesień",
            500_000,
            None
        )
        .category,
        "Wynagrodzenie"
    );
    assert_eq!(
        guess("Someone – gift", 10_000, None).category,
        FALLBACK_INCOME
    );
    assert_eq!(
        guess(
            "Bank – interest",
            5_595,
            Some("Odsetki, zwrot z inwestycji")
        )
        .category,
        FALLBACK_INCOME
    );
    assert_eq!(
        guess(
            "JAN – Przelew środków",
            1_100_000,
            Some("Przelew wewnętrzny")
        )
        .category,
        INTERNAL
    );
}

#[test]
fn every_built_in_rule_points_at_a_seeded_category() {
    let db = open_in_memory();
    let known: Vec<String> = list(&db)
        .unwrap()
        .into_iter()
        .map(|category| category.name)
        .collect();
    for name in rule_categories() {
        assert!(
            known.iter().any(|candidate| candidate == name),
            "missing category {name}"
        );
    }
}

#[test]
fn validates_categories_against_the_sign() {
    let db = open_in_memory();
    db.with(|conn| {
        assert!(is_valid(conn, -100, "Żywność")?);
        assert!(!is_valid(conn, 100, "Żywność")?);
        assert!(is_valid(conn, 100, "Wynagrodzenie")?);
        assert!(is_valid(conn, 100, INTERNAL)?);
        assert!(is_valid(conn, -100, INTERNAL)?);
        assert!(!is_valid(conn, -100, "Nonexistent")?);
        assert_eq!(
            valid_or_fallback(conn, -100, "Wynagrodzenie")?,
            FALLBACK_EXPENSE
        );
        Ok(())
    })
    .unwrap();
}

#[test]
fn new_transactions_are_never_shared_automatically() {
    let db = open_in_memory();
    imports::import_text(
        &db,
        Bank::Mbank,
        "a.csv",
        include_str!("../fixtures/mbank-utf8.csv"),
    )
    .unwrap();
    let page = transactions::list(&db, &Default::default()).unwrap();
    assert!(page.total > 0);
    assert!(page.items.iter().all(|t| !t.shared));
}
