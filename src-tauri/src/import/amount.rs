/// Parses a statement amount into cents: `-2 000,00`, `12,5 zł`, `+3.20 PLN`.
/// Returns `None` for anything that is not a plain decimal number.
pub fn parse_amount_cents(input: &str) -> Option<i64> {
    let mut text: String = input.chars().filter(|ch| !ch.is_whitespace()).collect();

    let lower = text.to_lowercase();
    if lower.ends_with("pln") {
        text.truncate(text.len() - 3);
    } else if lower.ends_with("zł") {
        text.truncate(text.len() - "zł".len());
    }

    let (negative, body) = match text.chars().next()? {
        '-' | '−' => (true, text.chars().skip(1).collect::<String>()),
        '+' => (false, text.chars().skip(1).collect::<String>()),
        _ => (false, text),
    };

    // `1.097,10` or `1,097.10`: the separator that comes last is the decimal one.
    let body = if body.contains(',') && body.contains('.') {
        let thousands = if body.rfind(',') > body.rfind('.') { '.' } else { ',' };
        body.replace(thousands, "")
    } else {
        body
    };
    let body = body.replace(',', ".");
    let (whole, fraction) = match body.split_once('.') {
        Some((whole, fraction)) => (whole, fraction),
        None => (body.as_str(), ""),
    };
    let digits_only = |part: &str| part.chars().all(|ch| ch.is_ascii_digit());
    if whole.is_empty() || !digits_only(whole) || !digits_only(fraction) || fraction.len() > 2 {
        return None;
    }

    let whole: i64 = whole.parse().ok()?;
    let fraction: i64 = format!("{fraction:0<2}").parse().ok()?;
    let cents = whole.checked_mul(100)?.checked_add(fraction)?;
    Some(if negative { -cents } else { cents })
}

/// Cents as a spreadsheet number with a decimal comma: `6466,44`.
pub fn format_amount(cents: i64) -> String {
    let cents = cents.unsigned_abs();
    format!("{},{:02}", cents / 100, cents % 100)
}
