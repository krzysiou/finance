use std::{
    io::Read,
    path::Path,
    process::{Command, Stdio},
    thread::sleep,
    time::{Duration, Instant},
};

use anyhow::{bail, Context, Result};

/// How long to wait for macOS to mount a share, including the time a person
/// needs to type the password if it asks for it.
const MOUNT_TIMEOUT: Duration = Duration::from_secs(90);

/// What the app needs from the operating system to find a network share.
pub trait Volumes {
    /// Mounts the share at `url`, such as `smb://host/share`.
    fn mount(&self, url: &str) -> Result<()>;
    /// Whether `path` is on a network volume rather than on this Mac's disk.
    fn is_network(&self, path: &Path) -> bool;
    /// A short pause between checks while a mount settles.
    fn wait(&self) {
        sleep(Duration::from_millis(200));
    }
}

/// The real thing: Finder's own mounting, so the password comes from the
/// Keychain, or macOS asks for it once and offers to remember it.
pub struct SystemVolumes;

impl Volumes for SystemVolumes {
    fn mount(&self, url: &str) -> Result<()> {
        // The address is passed as an argument, never spliced into the script.
        let mut child = Command::new("/usr/bin/osascript")
            .args(["-e", "on run argv", "-e", "mount volume (item 1 of argv)", "-e", "end run", url])
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .context("Could not ask macOS to mount the share")?;

        let started = Instant::now();
        let status = loop {
            if let Some(status) = child.try_wait()? {
                break status;
            }
            if started.elapsed() > MOUNT_TIMEOUT {
                let _ = child.kill();
                let _ = child.wait();
                bail!("Mounting {url} took too long. Check that the NAS is reachable, for example that the VPN is on.");
            }
            sleep(Duration::from_millis(200));
        };

        if !status.success() {
            let mut reason = String::new();
            if let Some(mut stderr) = child.stderr.take() {
                let _ = stderr.read_to_string(&mut reason);
            }
            bail!("Could not mount {url}. Check that the NAS is reachable and the address is right. {}", reason.trim());
        }
        Ok(())
    }

    #[cfg(target_os = "macos")]
    fn is_network(&self, path: &Path) -> bool {
        use std::{ffi::CString, os::unix::ffi::OsStrExt};

        let Ok(c_path) = CString::new(path.as_os_str().as_bytes()) else {
            return false;
        };
        let mut stat: libc::statfs = unsafe { std::mem::zeroed() };
        // SAFETY: `c_path` is a valid C string and `stat` a valid out pointer.
        if unsafe { libc::statfs(c_path.as_ptr(), &mut stat) } != 0 {
            return false;
        }
        let name: Vec<u8> = stat.f_fstypename.iter().take_while(|&&byte| byte != 0).map(|&byte| byte as u8).collect();
        matches!(name.as_slice(), b"smbfs" | b"afpfs" | b"nfs" | b"webdav" | b"cifs")
    }

    #[cfg(not(target_os = "macos"))]
    fn is_network(&self, _path: &Path) -> bool {
        true
    }
}

/// The `smb://` address of the share a folder lives on. A folder on a mounted
/// share is `/Volumes/<share>/...`, so the share is its first component and
/// `host` says which NAS it is on. `None` when either is missing, or when the
/// folder is not on a mounted share at all.
pub fn mount_url(host: &str, folder: &str) -> Option<String> {
    let host = host.trim();
    let share = folder.trim().strip_prefix("/Volumes/")?.split('/').next().filter(|share| !share.is_empty())?;
    if host.is_empty() {
        return None;
    }
    let encoded: String = share
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => (byte as char).to_string(),
            other => format!("%{other:02X}"),
        })
        .collect();
    Some(format!("smb://{host}/{encoded}"))
}
