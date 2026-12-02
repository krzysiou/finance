use anyhow::Result;

use crate::{
    import::clean::normalize,
    ledger::{
        sheet::SheetRow,
        transactions::{self, Transaction, TransactionFilter, TransactionPage},
    },
    share::folder::person_file_name,
    storage::{db::Db, settings::Settings},
};

/// Whether a filter asks for other people's transactions and could include any:
/// not when it is about one upload or about personal (unshared) ones only.
pub fn wants_others(filter: &TransactionFilter, settings: &Settings) -> bool {
    filter.include_others == Some(true)
        && super::is_configured(settings)
        && filter.import_id.is_none()
        && filter.shared != Some(false)
}

fn matches(row: &SheetRow, filter: &TransactionFilter) -> bool {
    if filter.from.as_deref().is_some_and(|from| row.date.as_str() < from)
        || filter.to.as_deref().is_some_and(|to| row.date.as_str() > to)
    {
        return false;
    }
    match filter.kind.as_deref() {
        Some("expense") if row.amount_cents >= 0 => return false,
        Some("income") if row.amount_cents < 0 => return false,
        _ => {}
    }
    if filter.category.as_deref().is_some_and(|category| !category.is_empty() && row.category != category) {
        return false;
    }
    if filter
        .person
        .as_deref()
        .is_some_and(|person| !person.is_empty() && person_file_name(person) != person_file_name(&row.person))
    {
        return false;
    }
    if let Some(search) = &filter.search {
        let text = normalize(&format!("{} {}", row.description, row.person));
        if normalize(search).split(' ').filter(|token| !token.is_empty()).any(|token| !text.contains(token)) {
            return false;
        }
    }
    true
}

/// What other people shared, as transactions that match the filter. Rows of
/// the person themself are skipped: those are already in the local list.
/// Their ids are negative, which no stored transaction has.
pub fn others_from(rows: Vec<SheetRow>, my_name: &str, filter: &TransactionFilter) -> Vec<Transaction> {
    let mine = person_file_name(my_name);
    rows.into_iter()
        .filter(|row| row.shared && person_file_name(&row.person) != mine && matches(row, filter))
        .enumerate()
        .map(|(index, row)| Transaction {
            id: -(index as i64) - 1,
            import_id: 0,
            file_name: String::new(),
            manual: false,
            date: row.date,
            amount_cents: row.amount_cents,
            raw_description: row.description.clone(),
            description: row.description,
            category: row.category,
            shared: true,
            person: Some(row.person),
        })
        .collect()
}

/// Your transactions and the others', newest first (yours first on a tie).
pub fn merge(mut local: Vec<Transaction>, others: Vec<Transaction>) -> Vec<Transaction> {
    local.extend(others);
    local.sort_by(|a, b| b.date.cmp(&a.date));
    local
}

/// One page of an already merged, newest-first list, with totals for all of it.
pub fn page(
    items: &[Transaction],
    filter: &TransactionFilter,
    warning: Option<String>,
    people: Vec<String>,
) -> TransactionPage {
    let (limit, offset) = transactions::page_bounds(filter);
    let income_cents = items.iter().filter(|item| item.amount_cents > 0).map(|item| item.amount_cents).sum();
    let expense_cents = items.iter().filter(|item| item.amount_cents < 0).map(|item| -item.amount_cents).sum();
    TransactionPage {
        items: items.iter().skip(offset as usize).take(limit as usize).cloned().collect(),
        total: items.len() as i64,
        income_cents,
        expense_cents,
        warning,
        people,
    }
}

/// What [`collect`] found.
pub struct Collected {
    /// Newest first.
    pub items: Vec<Transaction>,
    /// Why the others' transactions are missing, when they could not be read.
    pub warning: Option<String>,
    /// Everyone who shares, you included; empty when the others were not asked for.
    pub people: Vec<String>,
}

/// Everyone who shared something, plus you, without repeats.
fn people_of(rows: &[SheetRow], my_name: &str) -> Vec<String> {
    let mut people: Vec<String> = Vec::new();
    let names = rows.iter().filter(|row| row.shared).map(|row| row.person.as_str()).chain(Some(my_name));
    for name in names.filter(|name| !name.is_empty()) {
        if !people.iter().any(|known| person_file_name(known) == person_file_name(name)) {
            people.push(name.to_string());
        }
    }
    people.sort_by_key(|name| name.to_lowercase());
    people
}

/// Everything the filter matches, newest first, including what others shared
/// when the filter asks for it. When the shared folder cannot be read the list
/// is just yours and `warning` says why.
pub fn collect(
    db: &Db,
    settings: &Settings,
    filter: &TransactionFilter,
    shared_rows: impl FnOnce() -> Result<Vec<SheetRow>>,
) -> Result<Collected> {
    let mut local = transactions::list_all(db, filter)?;
    local.reverse();
    if !wants_others(filter, settings) {
        return Ok(Collected { items: local, warning: None, people: Vec::new() });
    }

    // Asking for somebody else's transactions leaves out your own.
    let mine = person_file_name(&settings.person_name);
    if filter.person.as_deref().is_some_and(|person| !person.is_empty() && person_file_name(person) != mine) {
        local.clear();
    }

    Ok(match shared_rows() {
        Ok(rows) => {
            let people = people_of(&rows, &settings.person_name);
            let others = others_from(rows, &settings.person_name, filter);
            Collected { items: merge(local, others), warning: None, people }
        }
        Err(error) => {
            Collected { items: local, warning: Some(error.to_string()), people: people_of(&[], &settings.person_name) }
        }
    })
}
