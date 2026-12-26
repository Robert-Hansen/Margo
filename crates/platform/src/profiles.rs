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
    let temp = file(id, &format!("{name}.tmp"));
    fs::write(&temp, data)?;
    fs::rename(temp, path)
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
