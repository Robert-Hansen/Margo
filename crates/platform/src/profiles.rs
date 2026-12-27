use super::*;
use std::{
    collections::BTreeSet,
    io,
    path::{Path, PathBuf},
};

thread_local! {
    /// Files that could not be read, for one message.
    static BROKEN: std::cell::RefCell<BTreeSet<PathBuf>> = Default::default();
    /// Those that are still in their place, so that nothing may be written over them.
    static KEPT: std::cell::RefCell<BTreeSet<PathBuf>> = Default::default();
}

#[cfg(any(test, feature = "testing"))]
thread_local! { static HOLD: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
#[cfg(not(any(test, feature = "testing")))]
static HOLD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// From now on no settings are written.
pub fn hold() {
    #[cfg(any(test, feature = "testing"))]
    HOLD.set(true);
    #[cfg(not(any(test, feature = "testing")))]
    HOLD.store(true, std::sync::atomic::Ordering::Relaxed);
}

pub fn held() -> bool {
    #[cfg(any(test, feature = "testing"))]
    return HOLD.get();
    #[cfg(not(any(test, feature = "testing")))]
    HOLD.load(std::sync::atomic::Ordering::Relaxed)
}

/// The names of the files that could not be read.
pub fn broken() -> Vec<String> {
    BROKEN.with_borrow(|set| {
        set.iter()
            .filter_map(|path| path.file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .collect()
    })
}

/// Reads a file. One that `parse` refuses is renamed to `<name>.broken`, so that Margo can save
/// its settings again and nothing is lost.
pub fn read<T>(id: u64, name: &str, parse: impl FnOnce(&[u8]) -> Option<T>) -> Option<T> {
    let path = file(id, name);
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return None,
        Err(_) => {
            BROKEN.with_borrow_mut(|set| set.insert(path.clone()));
            KEPT.with_borrow_mut(|set| set.insert(path));
            return None;
        }
    };
    if let Some(value) = parse(&bytes) {
        return Some(value);
    }
    if held() || fs::rename(&path, path.with_file_name(format!("{name}.broken"))).is_err() {
        KEPT.with_borrow_mut(|set| set.insert(path.clone()));
    }
    BROKEN.with_borrow_mut(|set| set.insert(path));
    None
}

pub fn json<T: serde::de::DeserializeOwned>(id: u64, name: &str) -> Option<T> {
    read(id, name, |bytes| serde_json::from_slice(bytes).ok())
}

// ID zero deliberately retains the original files, including media and timer state.
#[cfg(any(test, feature = "testing"))]
thread_local! {pub static ROOT:std::cell::OnceCell<PathBuf>=const{std::cell::OnceCell::new()};}

thread_local! { static WITHIN: std::cell::RefCell<Option<PathBuf>> = const { std::cell::RefCell::new(None) }; }

/// Reads and writes the settings in another folder while `work` runs on this thread.
pub fn within<T>(folder: &Path, work: impl FnOnce() -> T) -> T {
    struct Back(Option<PathBuf>);

    impl Drop for Back {
        fn drop(&mut self) {
            WITHIN.set(self.0.take())
        }
    }

    let _back = Back(WITHIN.replace(Some(folder.to_owned())));
    work()
}

pub fn stored() -> bool {
    #[cfg(any(test, feature = "testing"))]
    {
        ROOT.with(|v| v.get().is_some())
    }
    #[cfg(not(any(test, feature = "testing")))]
    {
        true
    }
}

pub fn file(id: u64, name: &str) -> PathBuf {
    #[cfg(any(test, feature = "testing"))]
    let root = ROOT.with(|v| v.get().cloned().unwrap_or_default());
    #[cfg(not(any(test, feature = "testing")))]
    let root = PathBuf::new();
    let root = WITHIN.with_borrow(|folder| folder.clone()).unwrap_or(root);
    if id == 0 {
        root
    } else {
        root.join("profiles").join(id.to_string())
    }
    .join(name)
}

pub fn write(id: u64, name: &str, data: &[u8]) -> io::Result<()> {
    let path = file(id, name);
    if held() || KEPT.with_borrow(|set| set.contains(&path)) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "settings are read-only",
        ));
    }
    replace(&path, data)
}

/// Writes a file so that a power cut leaves the old one or the new one, never half of it. The same
/// people can read it as before, and a new one only this person.
pub fn replace(path: &Path, data: &[u8]) -> io::Result<()> {
    let temp = beside(path, "tmp");
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(&temp)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let alone = |_| fs::Permissions::from_mode(0o600);
        file.set_permissions(fs::metadata(path).map_or_else(alone, |old| old.permissions()))?
    }
    io::Write::write_all(&mut file, data)?;
    // Without this, the new name can reach the disk before what is in the file.
    file.sync_all()?;
    drop(file);
    fs::rename(temp, path)
}

/// Reads something that is collected over time, which starts empty. None means that it is there
/// but cannot be read now, so that nothing may be written over it.
pub fn record<T: serde::de::DeserializeOwned + Default>(path: &Path) -> Option<T> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Some(T::default()),
        Err(_) => return None,
    };
    serde_json::from_slice(&bytes).ok().or_else(|| {
        fs::rename(path, beside(path, "broken")).ok()?;
        Some(T::default())
    })
}

fn beside(path: &Path, end: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".");
    name.push(end);
    name.into()
}

#[derive(Default)]
pub struct Apps {
    pub names: Vec<String>,
    pub focused: String,
    pub focused_title: String,
    pub titles: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn a_file_is_read_by_the_same_people_as_before() {
        use std::os::unix::fs::PermissionsExt;
        let folder = std::env::temp_dir().join(format!("margo-modes-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let path = folder.join("settings.json");
        let mode = || fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        replace(&path, b"1").unwrap();
        assert_eq!(mode(), 0o600);
        fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
        replace(&path, b"2").unwrap();
        assert_eq!(mode(), 0o640);
        fs::remove_dir_all(&folder).unwrap()
    }

    #[test]
    fn a_file_that_cannot_be_read_is_put_aside() {
        let folder = std::env::temp_dir().join(format!("margo-broken-{}", std::process::id()));
        fs::create_dir(&folder).unwrap();
        ROOT.with(|root| root.set(folder.clone()).unwrap());
        fs::write(file(0, "layout.bin"), b"broken").unwrap();
        assert_eq!(read::<()>(0, "layout.bin", |_| None), None);
        assert_eq!(broken(), ["layout.bin"]);
        write(0, "layout.bin", b"new").unwrap();
        assert_eq!(fs::read(file(0, "layout.bin")).unwrap(), b"new");
        assert_eq!(fs::read(file(0, "layout.bin.broken")).unwrap(), b"broken");
        hold();
        assert_eq!(read::<()>(0, "layout.bin", |_| None), None);
        assert!(write(0, "layout.bin", b"{}").is_err());
        assert_eq!(fs::read(file(0, "layout.bin")).unwrap(), b"new");
        fs::remove_dir_all(folder).unwrap();
    }

    /// Somebody's backup program holds the file for a moment.
    #[cfg(windows)]
    #[test]
    fn a_locked_file_is_not_written_over() {
        use std::os::windows::fs::OpenOptionsExt;

        let folder = std::env::temp_dir().join(format!("margo-locked-{}", std::process::id()));
        fs::create_dir(&folder).unwrap();
        ROOT.with(|root| root.set(folder.clone()).unwrap());
        let path = file(0, "layout.bin");
        fs::write(&path, b"screens").unwrap();
        let lock = fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&path)
            .unwrap();
        assert_eq!(read(0, "layout.bin", |_| Some(())), None);
        assert_eq!(broken(), ["layout.bin"]);
        drop(lock);
        assert!(write(0, "layout.bin", b"defaults").is_err());
        assert_eq!(fs::read(&path).unwrap(), b"screens");
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_record_starts_empty_only_when_there_is_none() {
        let folder = std::env::temp_dir().join(format!("margo-record-{}", std::process::id()));
        fs::create_dir(&folder).unwrap();
        let path = folder.join("list.json");
        assert_eq!(record::<Vec<u8>>(&path), Some(vec![]));
        replace(&path, b"[1,2]").unwrap();
        assert_eq!(record::<Vec<u8>>(&path), Some(vec![1, 2]));
        // Half a file is kept beside the new one.
        fs::write(&path, b"[1,").unwrap();
        assert_eq!(record::<Vec<u8>>(&path), Some(vec![]));
        assert_eq!(fs::read(folder.join("list.json.broken")).unwrap(), b"[1,");
        // A folder in its place cannot be read, like a file that is locked.
        fs::create_dir(&path).unwrap();
        assert_eq!(record::<Vec<u8>>(&path), None);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_file_stays_whole_when_the_new_one_cannot_be_written() {
        let folder = std::env::temp_dir().join(format!("margo-replace-{}", std::process::id()));
        fs::create_dir(&folder).unwrap();
        let path = folder.join("a.json");
        replace(&path, b"old").unwrap();
        fs::create_dir(folder.join("a.json.tmp")).unwrap();
        assert!(replace(&path, b"new").is_err());
        assert_eq!(fs::read(&path).unwrap(), b"old");
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn another_folder_for_a_while() {
        let folder = std::env::temp_dir().join(format!("margo-within-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let usual = file(0, "a.json");
        within(&folder, || write(0, "a.json", b"1").unwrap());
        assert_eq!(fs::read(folder.join("a.json")).unwrap(), b"1");
        assert_eq!(file(0, "a.json"), usual);
        fs::remove_dir_all(folder).unwrap()
    }

    #[test]
    fn local_app_picker_lists_processes() {
        assert_ne!(
            Apps::read(true).unwrap().names,
            [] as [std::string::String; 0]
        )
    }
}
