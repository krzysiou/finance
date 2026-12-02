use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};

use crate::{
    import::decode::decode,
    ledger::sheet::{self, SheetRow},
    share::{
        folder::PERSON_PREFIX,
        volume::{mount_url, Volumes},
    },
};

/// The shared folder, which the people who share finances can all reach.
pub struct FolderStore {
    dir: PathBuf,
}

impl FolderStore {
    /// The folder must already exist. It is never created: a missing folder
    /// usually means the share is not mounted, and creating it would write
    /// into the wrong place.
    pub fn open(path: &str) -> Result<Self> {
        let path = PathBuf::from(path.trim());
        if path.as_os_str().is_empty() {
            bail!("Choose the shared folder in Settings first");
        }
        if !path.is_dir() {
            bail!("The shared folder {} was not found. Is the NAS connected?", path.display());
        }
        Ok(Self { dir: path })
    }

    /// Like [`FolderStore::open`], but a folder on a network share that is not
    /// mounted gets its share mounted first, when `host` says where it is.
    /// A folder that exists but sits on this Mac's own disk counts as missing
    /// then: it is a leftover mount point, and writing into it would hide the
    /// files once the share is back.
    pub fn open_mounting(path: &str, host: &str, volumes: &dyn Volumes) -> Result<Self> {
        Self::open_with_mount(path, mount_url(host, path).as_deref(), volumes)
    }

    /// Like [`FolderStore::open_mounting`], but never mounts anything: for the
    /// sync that runs by itself, which must not make macOS put up dialogs.
    pub fn open_ready(path: &str, host: &str, volumes: &dyn Volumes) -> Result<Self> {
        if mount_url(host, path).is_none() {
            return Self::open(path);
        }
        let dir = PathBuf::from(path.trim());
        if dir.is_dir() && volumes.is_network(&dir) {
            return Ok(Self { dir });
        }
        bail!("The shared folder {} is not connected. Press Sync now to connect.", dir.display())
    }

    /// [`FolderStore::open_mounting`] with the share address already worked out.
    pub fn open_with_mount(path: &str, url: Option<&str>, volumes: &dyn Volumes) -> Result<Self> {
        let Some(url) = url else {
            return Self::open(path);
        };

        let dir = PathBuf::from(path.trim());
        let ready = |dir: &Path| dir.is_dir() && volumes.is_network(dir);
        if ready(&dir) {
            return Ok(Self { dir });
        }

        volumes.mount(url)?;
        for _ in 0..25 {
            if ready(&dir) {
                return Ok(Self { dir });
            }
            volumes.wait();
        }
        if dir.is_dir() {
            bail!("{} is on this Mac's disk, not on the NAS. Check the address and folder.", dir.display());
        }
        bail!("The NAS was connected, but {} was not found on it.", dir.display())
    }

    pub fn path(&self) -> &Path {
        &self.dir
    }

    /// Names of the files in the folder.
    pub fn list(&self) -> Result<Vec<String>> {
        let entries = std::fs::read_dir(&self.dir).with_context(|| format!("Could not read {}", self.dir.display()))?;
        Ok(entries
            .filter_map(|entry| entry.ok().map(|entry| entry.file_name().to_string_lossy().into_owned()))
            .collect())
    }

    pub fn read(&self, name: &str) -> Result<Vec<u8>> {
        let path = self.dir.join(name);
        std::fs::read(&path).with_context(|| format!("Could not read {}", path.display()))
    }

    /// Replaces a file through a temporary one, so a reader never sees half of it.
    pub fn write(&self, name: &str, contents: &str) -> Result<()> {
        let path = self.dir.join(name);
        // The app syncs every minute: leave a file that has not changed alone.
        if std::fs::read(&path).is_ok_and(|old| old == contents.as_bytes()) {
            return Ok(());
        }
        let temporary = self.dir.join(format!(".{name}.tmp"));
        std::fs::write(&temporary, contents).with_context(|| format!("Could not write {}", temporary.display()))?;
        std::fs::rename(&temporary, &path).with_context(|| format!("Could not replace {}", path.display()))?;
        Ok(())
    }
}

/// Rows of every person's file, ordered by file name.
pub fn read_all(store: &FolderStore) -> Result<Vec<SheetRow>> {
    let mut files: Vec<String> =
        store.list()?.into_iter().filter(|name| name.starts_with(PERSON_PREFIX) && name.ends_with(".csv")).collect();
    files.sort();

    let mut rows = Vec::new();
    for file in files {
        rows.extend(sheet::parse_csv(&decode(&store.read(&file)?)).0);
    }
    Ok(rows)
}
