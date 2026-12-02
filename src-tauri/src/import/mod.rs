pub mod amount;
pub mod clean;
pub mod decode;
pub mod mbank;
pub mod pekao;

use anyhow::Result;

/// Banks whose statement exports can be imported.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bank {
    Pekao,
    Mbank,
}

impl Bank {
    pub fn id(self) -> &'static str {
        match self {
            Bank::Pekao => "pekao",
            Bank::Mbank => "mbank",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Bank::Pekao => "Pekao",
            Bank::Mbank => "mBank",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "pekao" => Some(Bank::Pekao),
            "mbank" => Some(Bank::Mbank),
            _ => None,
        }
    }
}

/// One statement row, independent of the bank it came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedTransaction {
    /// Booking date, `yyyy-mm-dd`.
    pub date: String,
    /// Negative for money going out.
    pub amount_cents: i64,
    pub description: String,
    /// The bank's own category or operation type, when it has one.
    pub bank_category: Option<String>,
    /// Bank reference or balance after the operation; tells identical rows apart.
    pub unique: String,
}

#[derive(Debug)]
pub struct ParsedFile {
    pub transactions: Vec<ParsedTransaction>,
    pub warnings: Vec<String>,
}

/// Recognizes the bank from the header of an export.
pub fn detect(text: &str) -> Option<Bank> {
    if text.contains("Nadawca / Odbiorca") {
        Some(Bank::Pekao)
    } else if text.contains("#Nadawca/Odbiorca") || text.contains("Elektroniczne zestawienie operacji") {
        Some(Bank::Mbank)
    } else {
        None
    }
}

pub fn parse(bank: Bank, text: &str) -> Result<ParsedFile> {
    match bank {
        Bank::Pekao => pekao::parse(text),
        Bank::Mbank => mbank::parse(text),
    }
}
