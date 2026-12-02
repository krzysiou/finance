pub mod folder;
pub mod others;
pub mod store;
pub mod view;
pub mod volume;

use std::hash::{DefaultHasher, Hash, Hasher};

use anyhow::{bail, Result};
use serde::Serialize;

use crate::{
    ledger::{
        export::to_rows,
        sheet::{self, SheetRow},
        transactions::{self, TransactionFilter},
    },
    share::{store::FolderStore, volume::Volumes},
    storage::{
        db::{now, Db},
        settings::Settings,
    },
};

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SyncReport {
    pub pushed: usize,
    pub people: usize,
    pub merged: usize,
    pub synced_at: String,
    /// Changes whenever anybody's shared rows do, so screens reload only then.
    pub revision: String,
}

/// Opens the shared folder, mounting its share first when that is needed.
pub fn open_store(settings: &Settings, volumes: &dyn Volumes) -> Result<FolderStore> {
    FolderStore::open_mounting(&settings.sync_folder, &settings.sync_host, volumes)
}

/// Opens the shared folder only when it is already there, without mounting.
pub fn open_ready_store(settings: &Settings, volumes: &dyn Volumes) -> Result<FolderStore> {
    FolderStore::open_ready(&settings.sync_folder, &settings.sync_host, volumes)
}

fn revision(contents: &str) -> String {
    let mut hasher = DefaultHasher::new();
    contents.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

/// Whether Settings name a shared folder at all.
pub fn is_configured(settings: &Settings) -> bool {
    !settings.sync_folder.is_empty()
}

/// Rows of everyone's shared transactions, read from the store.
pub fn load_rows(store: &FolderStore) -> Result<Vec<SheetRow>> {
    store::read_all(store)
}

/// Pushes this person's shared transactions to the store and rebuilds the
/// merged file from everybody's. Personal transactions never leave the app.
pub fn sync(db: &Db, person_name: &str, store: &FolderStore) -> Result<SyncReport> {
    if person_name.is_empty() {
        bail!("Enter your name in Settings first, so the others can see who paid");
    }

    let filter = TransactionFilter { shared: Some(true), ..TransactionFilter::default() };
    let mine = to_rows(&transactions::list_all(db, &filter)?, person_name);
    store.write(&folder::person_file_name(person_name), &sheet::to_csv(&mine, true))?;

    let mut all = store::read_all(store)?;
    all.sort_by(|a, b| a.date.cmp(&b.date));
    let merged = sheet::to_csv(&all, true);
    store.write(folder::MERGED_FILE, &merged)?;

    let mut people: Vec<&str> = all.iter().map(|row| row.person.as_str()).collect();
    people.sort_unstable();
    people.dedup();

    Ok(SyncReport {
        pushed: mine.len(),
        people: people.len(),
        merged: all.len(),
        synced_at: now(),
        revision: revision(&merged),
    })
}
