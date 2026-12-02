use std::{
    cell::{Cell, RefCell},
    path::{Path, PathBuf},
};

use finance_lib::share::{
    store::FolderStore,
    volume::{mount_url, Volumes},
};

/// A share that appears when it is mounted. "Network" is whatever the test says.
struct FakeVolumes {
    mounts: RefCell<Vec<String>>,
    /// Folder created by mounting, if mounting works.
    creates: Option<PathBuf>,
    network: Cell<bool>,
    mounting_makes_it_network: bool,
}

impl FakeVolumes {
    fn new(creates: Option<PathBuf>) -> Self {
        Self {
            mounts: RefCell::new(Vec::new()),
            creates,
            network: Cell::new(false),
            mounting_makes_it_network: true,
        }
    }
}

impl Volumes for FakeVolumes {
    fn mount(&self, url: &str) -> anyhow::Result<()> {
        self.mounts.borrow_mut().push(url.to_string());
        if let Some(dir) = &self.creates {
            std::fs::create_dir_all(dir)?;
        }
        self.network.set(self.mounting_makes_it_network);
        Ok(())
    }

    fn is_network(&self, _path: &Path) -> bool {
        self.network.get()
    }

    fn wait(&self) {}
}

const URL: &str = "smb://nas.example.net/share";

#[test]
fn a_missing_share_is_mounted_and_then_used() {
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("share").join("finance");
    let volumes = FakeVolumes::new(Some(folder.clone()));

    let store =
        FolderStore::open_with_mount(folder.to_str().unwrap(), Some(URL), &volumes).unwrap();
    assert_eq!(store.path(), folder);
    assert_eq!(*volumes.mounts.borrow(), vec![URL.to_string()]);
}

#[test]
fn a_share_that_is_already_mounted_is_left_alone() {
    let root = tempfile::tempdir().unwrap();
    let volumes = FakeVolumes::new(None);
    volumes.network.set(true);

    FolderStore::open_with_mount(root.path().to_str().unwrap(), Some(URL), &volumes).unwrap();
    assert!(volumes.mounts.borrow().is_empty());
}

#[test]
fn a_leftover_mount_point_on_the_local_disk_is_not_mistaken_for_the_share() {
    let root = tempfile::tempdir().unwrap();
    let mut volumes = FakeVolumes::new(None);
    volumes.mounting_makes_it_network = false;

    let error = FolderStore::open_with_mount(root.path().to_str().unwrap(), Some(URL), &volumes)
        .err()
        .unwrap()
        .to_string();
    assert!(error.contains("not on the NAS"), "{error}");
    assert_eq!(volumes.mounts.borrow().len(), 1, "it tried to mount first");
}

#[test]
fn a_mounted_share_without_the_folder_is_an_error_and_nothing_is_created() {
    let root = tempfile::tempdir().unwrap();
    let missing = root.path().join("nothing-here");
    let volumes = FakeVolumes::new(None);

    let error = FolderStore::open_with_mount(missing.to_str().unwrap(), Some(URL), &volumes)
        .err()
        .unwrap()
        .to_string();
    assert!(error.contains("was not found"), "{error}");
    assert!(!missing.exists());
}

#[test]
fn without_a_share_address_nothing_is_mounted() {
    let root = tempfile::tempdir().unwrap();
    let missing = root.path().join("not-mounted");
    let volumes = FakeVolumes::new(Some(missing.clone()));

    let error = FolderStore::open_with_mount(missing.to_str().unwrap(), None, &volumes)
        .err()
        .unwrap()
        .to_string();
    assert!(error.contains("not found"), "{error}");
    assert!(volumes.mounts.borrow().is_empty());
}

#[test]
fn works_out_the_share_from_the_host_and_the_folder() {
    assert_eq!(
        mount_url("nas.example.net", "/Volumes/share/finance").as_deref(),
        Some("smb://nas.example.net/share")
    );
    assert_eq!(
        mount_url(" nas.local ", "/Volumes/My Share/a/b").as_deref(),
        Some("smb://nas.local/My%20Share")
    );
    assert_eq!(
        mount_url("100.64.0.7", "/Volumes/share").as_deref(),
        Some("smb://100.64.0.7/share")
    );
}

#[test]
fn no_share_is_worked_out_without_a_host_or_a_mounted_folder() {
    assert_eq!(mount_url("", "/Volumes/share/finance"), None);
    assert_eq!(mount_url("nas.local", "/Users/alex/finance"), None);
    assert_eq!(mount_url("nas.local", "/Volumes/"), None);
    assert_eq!(mount_url("nas.local", ""), None);
}

#[cfg(target_os = "macos")]
#[test]
fn this_macs_own_disk_is_not_a_network_volume() {
    use finance_lib::share::volume::SystemVolumes;

    let root = tempfile::tempdir().unwrap();
    assert!(!SystemVolumes.is_network(root.path()));
    assert!(!SystemVolumes.is_network(Path::new("/does/not/exist")));
}

#[test]
fn the_quiet_sync_never_mounts() {
    let volumes = FakeVolumes::new(None);
    let folder = "/Volumes/no-such-share-here/finance";
    assert!(FolderStore::open_ready(folder, "nas.local", &volumes).is_err());
    assert!(volumes.mounts.borrow().is_empty());
}
