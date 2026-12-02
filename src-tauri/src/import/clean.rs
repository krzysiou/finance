use chrono::NaiveDate;

/// Collapses runs of whitespace into single spaces and trims the ends.
pub fn collapse(input: &str) -> String {
    input.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Lowercase, accent-free text where everything but letters and digits is a
/// single space. Used for searching and for matching merchants.
pub fn normalize(input: &str) -> String {
    let folded: String = input
        .chars()
        .flat_map(char::to_lowercase)
        .map(|ch| match ch {
            'ą' => 'a',
            'ć' => 'c',
            'ę' => 'e',
            'ł' => 'l',
            'ń' => 'n',
            'ó' => 'o',
            'ś' => 's',
            'ź' | 'ż' => 'z',
            other if other.is_alphanumeric() => other,
            _ => ' ',
        })
        .collect();
    collapse(&folded)
}

/// Stable key of a transaction description for remembering categories: the
/// normalized text without tokens that contain digits (store numbers,
/// references, dates), so "ZABKA Z6509 K.2 KRAKOW" matches every visit.
pub fn rule_key(raw: &str) -> String {
    normalize(raw)
        .split(' ')
        .filter(|token| !token.is_empty() && !token.chars().any(|c| c.is_ascii_digit()))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Splits one CSV line. Quoted fields may contain the delimiter and doubled
/// quotes; a quote in the middle of an unquoted field is kept literally.
pub fn split_fields(line: &str, delimiter: char) -> Vec<String> {
    let mut fields = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut chars = line.chars().peekable();

    while let Some(ch) = chars.next() {
        if in_quotes {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    current.push('"');
                    chars.next();
                } else {
                    in_quotes = false;
                }
            } else {
                current.push(ch);
            }
        } else if ch == '"' && current.is_empty() {
            in_quotes = true;
        } else if ch == delimiter {
            fields.push(std::mem::take(&mut current));
        } else {
            current.push(ch);
        }
    }
    fields.push(current);
    fields
}

/// Removes the card statement suffix "DATA TRANSAKCJI: yyyy-mm-dd".
pub fn strip_transaction_date(input: &str) -> String {
    match input.to_ascii_uppercase().find("DATA TRANSAKCJI") {
        Some(position) => collapse(&input[..position]),
        None => collapse(input),
    }
}

/// Joins a counterparty and a title into one description.
pub fn join_parts(first: &str, second: &str) -> String {
    match (first.is_empty(), second.is_empty()) {
        (false, false) => format!("{first} – {second}"),
        (false, true) => first.to_string(),
        _ => second.to_string(),
    }
}

/// Whether `input` is a valid `yyyy-mm-dd` date.
pub fn is_iso_date(input: &str) -> bool {
    input.len() == 10 && NaiveDate::parse_from_str(input, "%Y-%m-%d").is_ok()
}

/// `05.09.2025` to `2025-09-05`.
pub fn polish_date_to_iso(input: &str) -> Option<String> {
    NaiveDate::parse_from_str(input.trim(), "%d.%m.%Y").ok().map(|date| date.format("%Y-%m-%d").to_string())
}

/// `2025-09-05` to `05.09.2025`.
pub fn iso_date_to_polish(input: &str) -> Option<String> {
    NaiveDate::parse_from_str(input.trim(), "%Y-%m-%d").ok().map(|date| date.format("%d.%m.%Y").to_string())
}

/// Lowercase ascii slug for file names.
pub fn slug(input: &str) -> String {
    let normalized = normalize(input);
    let slug = normalized.replace(' ', "-");
    if slug.is_empty() {
        "person".to_string()
    } else {
        slug
    }
}

/// "1 row", "3 rows".
pub fn rows(count: usize) -> String {
    format!("{count} {}", if count == 1 { "row" } else { "rows" })
}
