use anyhow::Result;
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;

use crate::{import::clean::normalize, storage::db::Db};

/// Category of money moved between your own accounts. Left out of totals.
pub const INTERNAL: &str = "Przelewy własne";
pub const FALLBACK_EXPENSE: &str = "Inne wydatki";
pub const FALLBACK_INCOME: &str = "Inne wpływy";
const SALARY: &str = "Wynagrodzenie";

/// A category. `kind` is `expense`, `income` or `internal` (valid for both signs).
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Category {
    pub name: String,
    pub kind: String,
    pub builtin: bool,
}

pub fn list(db: &Db) -> Result<Vec<Category>> {
    db.with(|conn| {
        let mut stmt = conn.prepare("SELECT name, kind, builtin FROM categories ORDER BY position, name")?;
        let rows = stmt.query_map([], |row| {
            Ok(Category { name: row.get(0)?, kind: row.get(1)?, builtin: row.get::<_, i64>(2)? != 0 })
        })?;
        rows.collect()
    })
}

fn kind_for(amount_cents: i64) -> &'static str {
    if amount_cents < 0 {
        "expense"
    } else {
        "income"
    }
}

/// Whether a transaction of this sign may have this category.
pub fn is_valid(conn: &Connection, amount_cents: i64, category: &str) -> rusqlite::Result<bool> {
    let found: Option<i64> = conn
        .query_row(
            "SELECT 1 FROM categories WHERE name = ?1 AND kind IN (?2, 'internal')",
            params![category, kind_for(amount_cents)],
            |row| row.get(0),
        )
        .optional()?;
    Ok(found.is_some())
}

/// The category itself when it is valid for the sign, otherwise the fallback.
pub fn valid_or_fallback(conn: &Connection, amount_cents: i64, category: &str) -> rusqlite::Result<String> {
    if is_valid(conn, amount_cents, category)? {
        return Ok(category.to_string());
    }
    Ok(if amount_cents < 0 { FALLBACK_EXPENSE } else { FALLBACK_INCOME }.to_string())
}

struct Merchant {
    keywords: &'static [&'static str],
    name: Option<&'static str>,
    category: &'static str,
}

const fn merchant(keywords: &'static [&'static str], name: Option<&'static str>, category: &'static str) -> Merchant {
    Merchant { keywords, name, category }
}

const MERCHANTS: &[Merchant] = &[
    merchant(&["biedronka"], Some("Biedronka"), "Żywność"),
    merchant(&["zabka"], Some("Żabka"), "Żywność"),
    merchant(&["lidl"], Some("Lidl"), "Żywność"),
    merchant(&["kaufland"], Some("Kaufland"), "Żywność"),
    merchant(&["carrefour"], Some("Carrefour"), "Żywność"),
    merchant(&["auchan"], Some("Auchan"), "Żywność"),
    merchant(&["dino"], Some("Dino"), "Żywność"),
    merchant(&["stokrotka"], Some("Stokrotka"), "Żywność"),
    merchant(&["netto"], Some("Netto"), "Żywność"),
    merchant(&["lewiatan"], Some("Lewiatan"), "Żywność"),
    merchant(&["rossmann", "rossman"], Some("Rossmann"), "Uroda i higiena"),
    merchant(&["hebe"], Some("Hebe"), "Uroda i higiena"),
    merchant(&["sephora"], Some("Sephora"), "Uroda i higiena"),
    merchant(&["yves rocher"], Some("Yves Rocher"), "Uroda i higiena"),
    merchant(&["douglas"], Some("Douglas"), "Uroda i higiena"),
    merchant(&["fryzjer", "barber", "kosmetyczn", "beauty"], None, "Uroda i higiena"),
    merchant(&["ikea"], Some("Ikea"), "Mieszkanie"),
    merchant(&["pepco"], Some("Pepco"), "Mieszkanie"),
    merchant(&["jysk"], Some("Jysk"), "Mieszkanie"),
    merchant(&["homla"], Some("Homla"), "Mieszkanie"),
    merchant(&["castorama"], Some("Castorama"), "Mieszkanie"),
    merchant(&["leroy merlin"], Some("Leroy Merlin"), "Mieszkanie"),
    merchant(&["wspolnot", "spoldziel"], None, "Mieszkanie"),
    merchant(&["orlen"], Some("Orlen"), "Transport"),
    merchant(&["shell"], Some("Shell"), "Transport"),
    merchant(&["bp"], Some("BP"), "Transport"),
    merchant(&["circle k"], Some("Circle K"), "Transport"),
    merchant(&["moya"], Some("Moya"), "Transport"),
    merchant(&["lotos"], Some("Lotos"), "Transport"),
    merchant(&["uber"], Some("Uber"), "Transport"),
    merchant(&["bolt"], Some("Bolt"), "Transport"),
    merchant(&["jakdojade", "koleo", "intercity", "flixbus", "ztm", "mpk"], None, "Transport"),
    merchant(&["spotify"], Some("Spotify"), "Rozrywka"),
    merchant(&["netflix"], Some("Netflix"), "Rozrywka"),
    merchant(&["hbomax"], Some("HBO Max"), "Rozrywka"),
    merchant(&["disney"], Some("Disney+"), "Rozrywka"),
    merchant(&["youtube"], Some("YouTube"), "Rozrywka"),
    merchant(&["empik"], Some("Empik"), "Rozrywka"),
    merchant(&["cinema city", "multikino", "helios"], None, "Rozrywka"),
    merchant(&["pyszne"], Some("Pyszne.pl"), "Restauracje i kawiarnie"),
    merchant(&["glovo"], Some("Glovo"), "Restauracje i kawiarnie"),
    merchant(&["wolt"], Some("Wolt"), "Restauracje i kawiarnie"),
    merchant(&["mcdonald"], Some("McDonald's"), "Restauracje i kawiarnie"),
    merchant(&["kfc"], Some("KFC"), "Restauracje i kawiarnie"),
    merchant(&["starbucks"], Some("Starbucks"), "Restauracje i kawiarnie"),
    merchant(&["ccc"], Some("CCC"), "Odzież"),
    merchant(&["sinsay"], Some("Sinsay"), "Odzież"),
    merchant(&["reserved"], Some("Reserved"), "Odzież"),
    merchant(&["cropp"], Some("Cropp"), "Odzież"),
    merchant(&["zara"], Some("Zara"), "Odzież"),
    merchant(&["deichmann"], Some("Deichmann"), "Odzież"),
    merchant(&["zalando"], Some("Zalando"), "Odzież"),
    merchant(&["apteka", "pharm", "medicover", "luxmed", "diagnostyka", "stomat"], None, "Zdrowie"),
    merchant(
        &["tauron", "pge", "enea", "energa", "orange", "play", "plus", "t mobile", "netia", "vectra", "inea"],
        None,
        "Media i internet",
    ),
    merchant(&["zus", "ubezpiecz", "pzu", "urzad"], None, "Rachunki i opłaty"),
];

const SALARY_KEYWORDS: &[&str] = &["wynagrodzenie", "wyplata", "pensja", "salary", "premia"];

/// Pekao's own categories and where they land. Looked up ignoring case and accents.
const BANK_CATEGORIES: &[(&str, &str)] = &[
    ("Wynagrodzenie", "Wynagrodzenie"),
    ("Premia, nagroda", "Wynagrodzenie"),
    ("Emerytura, renta", FALLBACK_INCOME),
    ("Odsetki, zwrot z inwestycji", FALLBACK_INCOME),
    ("Przychody z najmu", FALLBACK_INCOME),
    ("Sprzedaż", FALLBACK_INCOME),
    ("Gotówka", FALLBACK_INCOME),
    ("Przelew wewnętrzny", INTERNAL),
    ("Wpłata w bankomacie", INTERNAL),
    ("Wpłata gotówkowa", INTERNAL),
    ("Kino i teatr", "Rozrywka"),
    ("Sport", "Rozrywka"),
    ("Hobby", "Rozrywka"),
    ("Książki", "Rozrywka"),
    ("Gazety lub czasopisma", "Rozrywka"),
    ("Multimedia", "Rozrywka"),
    ("Restauracje i kawiarnie", "Restauracje i kawiarnie"),
    ("Puby i kluby", "Restauracje i kawiarnie"),
    ("Podróże", "Wakacje"),
    ("Hotele", "Wakacje"),
    ("Paliwo", "Transport"),
    ("Transport publiczny", "Transport"),
    ("Myjnia, przeglądy i naprawy", "Transport"),
    ("Części i akcesoria", "Transport"),
    ("Taxi", "Transport"),
    ("Zakup śr. transportu", "Transport"),
    ("Bilety lotnicze", "Transport"),
    ("Czynsz", "Mieszkanie"),
    ("Najem", "Mieszkanie"),
    ("Zakup domu/mieszkania", "Mieszkanie"),
    ("Wyposażenie", "Mieszkanie"),
    ("Naprawy i remonty", "Mieszkanie"),
    ("Sprzątanie", "Mieszkanie"),
    ("Sprzęt AGD i RTV", "Mieszkanie"),
    ("Komputer, konsola", "Mieszkanie"),
    ("Artykuły dekoracyjne", "Mieszkanie"),
    ("Ogród", "Mieszkanie"),
    ("Chemia i środki czystości", "Mieszkanie"),
    ("Woda", "Media i internet"),
    ("Śmieci", "Media i internet"),
    ("Prąd", "Media i internet"),
    ("Gaz", "Media i internet"),
    ("Internet, TV, telefon", "Media i internet"),
    ("Ubezpieczenia", "Rachunki i opłaty"),
    ("Podatki", "Rachunki i opłaty"),
    ("Opłaty bankowe", "Rachunki i opłaty"),
    ("Odsetki", "Rachunki i opłaty"),
    ("Kary i mandaty", "Rachunki i opłaty"),
    ("Ubrania", "Odzież"),
    ("Obuwie", "Odzież"),
    ("Dodatki, biżuteria", "Odzież"),
    ("Usługi (pralnia, krawiec, szewc,...)", "Odzież"),
    ("Lekarstwa", "Zdrowie"),
    ("Opieka medyczna", "Zdrowie"),
    ("Akcesoria medyczne", "Zdrowie"),
    ("Okulary, soczewki", "Zdrowie"),
    ("Czesne, opłaty organizacyjne", "Edukacja"),
    ("Kursy i szkolenia", "Edukacja"),
    ("Artykuły szkolne/biurowe", "Edukacja"),
    ("Prezenty, upominki", "Prezenty i okazje"),
    ("Darowizny", "Prezenty i okazje"),
    ("Opieka nad dzieckiem", "Dzieci"),
    ("Opłaty za przedszkole i szkołę", "Dzieci"),
    ("Ubrania i akcesoria", "Dzieci"),
    ("Zabawki", "Dzieci"),
    ("Kieszonkowe", "Dzieci"),
    ("Artykuły spożywcze", "Żywność"),
    ("Uroda, fryzjer, kosmetyczka", "Uroda i higiena"),
    ("Kosmetyki", "Uroda i higiena"),
    ("Papierosy", FALLBACK_EXPENSE),
    ("Alkohol", FALLBACK_EXPENSE),
    ("Zwierzęta domowe", FALLBACK_EXPENSE),
    ("Fotografia", FALLBACK_EXPENSE),
    ("Zakupy przez internet", FALLBACK_EXPENSE),
    ("Pożyczki", FALLBACK_EXPENSE),
    ("Przelew", FALLBACK_EXPENSE),
    ("Wypłata z bankomatu", FALLBACK_EXPENSE),
    ("Wypłata z rachunku", FALLBACK_EXPENSE),
    ("Spłata karty kredytowej", FALLBACK_EXPENSE),
    ("Spłata kredytu/pożyczki", FALLBACK_EXPENSE),
    ("Bez kategorii", FALLBACK_EXPENSE),
];

/// Names of every category the built-in rules can produce.
pub fn rule_categories() -> Vec<&'static str> {
    let mut names: Vec<&str> = MERCHANTS.iter().map(|entry| entry.category).collect();
    names.extend(BANK_CATEGORIES.iter().map(|(_, category)| *category));
    names.extend([SALARY, FALLBACK_EXPENSE, FALLBACK_INCOME, INTERNAL]);
    names.sort_unstable();
    names.dedup();
    names
}

/// The category and, when the merchant is known, a short display name.
/// The category may not be valid for the transaction's sign: callers check it
/// with [`valid_or_fallback`].
#[derive(Debug, PartialEq, Eq)]
pub struct Guess {
    pub category: String,
    pub merchant: Option<String>,
}

/// A keyword matches at the start of a word; short keywords must be whole words.
fn keyword_matches(text: &str, keyword: &str) -> bool {
    let padded = format!(" {text} ");
    if keyword.len() <= 4 {
        padded.contains(&format!(" {keyword} "))
    } else {
        padded.contains(&format!(" {keyword}"))
    }
}

/// Best guess without the user's own rules: internal transfers, salaries,
/// known merchants, then the bank's category, then the fallback.
pub fn guess(description: &str, amount_cents: i64, bank_category: Option<&str>) -> Guess {
    let text = normalize(description);
    let bank = bank_category
        .map(normalize)
        .and_then(|key| BANK_CATEGORIES.iter().find(|(name, _)| normalize(name) == key).map(|(_, category)| *category));
    let known = MERCHANTS.iter().find(|entry| entry.keywords.iter().any(|keyword| keyword_matches(&text, keyword)));
    let merchant = known.and_then(|entry| entry.name).map(str::to_string);
    let income = amount_cents >= 0;

    let category = if bank == Some(INTERNAL) {
        INTERNAL
    } else if income && SALARY_KEYWORDS.iter().any(|keyword| keyword_matches(&text, keyword)) {
        SALARY
    } else if let Some(entry) = known.filter(|_| !income) {
        entry.category
    } else if let Some(category) = bank {
        category
    } else if income {
        FALLBACK_INCOME
    } else {
        FALLBACK_EXPENSE
    };

    Guess { category: category.to_string(), merchant }
}
