use crate::import::clean::slug;

/// Each person writes only their own file; this is its name prefix.
pub const PERSON_PREFIX: &str = "transactions-";
/// All people's rows together, rebuilt on every sync, ready for the spreadsheet.
pub const MERGED_FILE: &str = "shared.csv";

/// File name of one person's shared transactions.
pub fn person_file_name(person: &str) -> String {
    format!("{PERSON_PREFIX}{}.csv", slug(person))
}
