//! Puts Margo on a computer: the program for this user, a Start menu entry and an entry
//! in the list of installed apps. Running a newer one updates it. No administrator needed,
//! and settings stay where they are.
use margo_language::{self as language, t};
use margo_version::Version;
use std::{
    cmp::Ordering,
    fs, io,
    path::{Path, PathBuf},
};
use windows::{
    Win32::{
        Foundation::ERROR_SUCCESS,
        System::{Com::*, Registry::*},
        UI::{Shell::*, WindowsAndMessaging::*},
    },
    core::{HSTRING, Interface, PCWSTR, w},
};

const APP: &str = "margo.exe";
const PLAYER: &str = "margo-player.exe";
/// What the programs and the Start menu entry were called before.
const OLD_APP: &str = "edge-deck.exe";
const OLD_PLAYER: &str = "deck-audio.exe";
const OLD_MENU: &str = "Edge Deck.lnk";
const REMOVER: &str = "uninstall.exe";
const LICENSE: &str = "LICENSE";
const NOTICES: &str = "THIRD_PARTY_NOTICES.txt";
/// The name under which the app starts at sign-in.
const STARTS: &str = "app.edgedeck.controller";
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
#[cfg(all(not(test), packed))]
const FILES: [(&str, &[u8]); 4] = [
    (
        APP,
        include_bytes!(concat!(env!("MARGO_FILES"), "/margo.exe")),
    ),
    (
        PLAYER,
        include_bytes!(concat!(env!("MARGO_FILES"), "/margo-player.exe")),
    ),
    (
        LICENSE,
        include_bytes!(concat!(env!("MARGO_FILES"), "/LICENSE")),
    ),
    (
        NOTICES,
        include_bytes!(concat!(env!("MARGO_FILES"), "/THIRD_PARTY_NOTICES.txt")),
    ),
];
/// Tests, and builds that only check the code, have nothing to install.
#[cfg(any(test, not(packed)))]
const FILES: [(&str, &[u8]); 4] = [
    (APP, b"app"),
    (PLAYER, b"player"),
    (LICENSE, b"ours"),
    (NOTICES, b"others"),
];

type Done<T = ()> = Result<T, String>;

fn why(what: &str, e: impl std::fmt::Display) -> String {
    format!("{what}\n\n{e}")
}

/// Where everything goes. Tests use places of their own.
struct Place {
    folder: PathBuf,
    menu: PathBuf,
    entry: String,
}

impl Place {
    fn user() -> Done<Self> {
        // SAFETY: The path belongs to us. It is read before it is freed, once.
        let known = |id| unsafe {
            let path = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None)
                .map_err(|e| why(t!("installer-no-folder"), e))?;
            let text = path.to_string();
            CoTaskMemFree(Some(path.0 as _));
            text.map(PathBuf::from)
                .map_err(|e| why(t!("installer-no-folder"), e))
        };
        let programs = known(&FOLDERID_LocalAppData)?.join("Programs");
        // An installation from when the app was called Edge Deck is updated in place.
        let (folder, key) = if programs.join("Edge Deck").join(OLD_APP).exists()
            || programs.join("Edge Deck").join(APP).exists()
        {
            ("Edge Deck", "EdgeDeck")
        } else {
            ("Margo", "Margo")
        };
        Ok(Self {
            folder: programs.join(folder),
            menu: known(&FOLDERID_Programs)?.join("Margo.lnk"),
            entry: format!(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{key}"),
        })
    }

    fn app(&self) -> PathBuf {
        self.folder.join(APP)
    }
}

/// Windows lets a running program be renamed but not replaced. The old file makes room and
/// goes away with the next update.
fn replace(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let fresh = path.with_extension("new");
    fs::write(&fresh, bytes)?;
    if !path.exists() {
        return fs::rename(fresh, path);
    }
    let old = (0..100)
        .map(|i| path.with_extension(format!("old{i}")))
        .find(|p| !p.exists())
        .ok_or_else(|| io::Error::other(t!("installer-restart")))?;
    fs::rename(path, &old)?;
    if let Err(e) = fs::rename(&fresh, path) {
        // Keep the version that worked.
        let _ = fs::rename(&old, path);
        return Err(e);
    }
    let _ = fs::remove_file(old);
    Ok(())
}

/// The files of older versions that were in use.
fn leftovers(folder: &Path) -> Vec<PathBuf> {
    let ours = |p: &Path| {
        let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or_default();
        let end = p.extension().and_then(|s| s.to_str()).unwrap_or_default();
        [
            "margo",
            "margo-player",
            "edge-deck",
            "deck-audio",
            "uninstall",
            "LICENSE",
            "THIRD_PARTY_NOTICES",
        ]
        .contains(&stem)
            && (end.starts_with("old") || end == "new")
    };
    let list = fs::read_dir(folder).into_iter().flatten().flatten();
    list.map(|f| f.path()).filter(|p| ours(p)).collect()
}

fn install(p: &Place, run: &str) -> Done {
    fs::create_dir_all(&p.folder).map_err(|e| why(t!("installer-folder-not-made"), e))?;
    for path in leftovers(&p.folder) {
        let _ = fs::remove_file(path);
    }
    for (name, bytes) in FILES {
        replace(&p.folder.join(name), bytes)
            .map_err(|e| why(&t!("installer-not-written", name = name), e))?
    }
    let me = std::env::current_exe().and_then(fs::read);
    me.and_then(|b| replace(&p.folder.join(REMOVER), &b))
        .map_err(|e| why(t!("installer-remover-not-written"), e))?;
    shortcut(p).map_err(|e| why(t!("installer-menu-not-made"), e))?;
    register(p).map_err(|e| why(t!("installer-entry-not-made"), e))?;
    retire(p, run);
    Ok(())
}

/// Clear what the old names left: the programs, the Start menu entry, and the start at sign-in
/// that points to it.
fn retire(p: &Place, run: &str) {
    let away = |old: &Path| {
        if old.exists() && fs::remove_file(old).is_err() {
            // It is open. The next update clears it.
            let _ = fs::rename(old, old.with_extension("old0"));
        }
    };
    away(&p.folder.join(OLD_PLAYER));
    let old = p.folder.join(OLD_APP);
    if let Some(line) = read(run, STARTS)
        && let Some(at) = line
            .to_ascii_lowercase()
            .find(&old.display().to_string().to_ascii_lowercase())
    {
        let end = at + old.display().to_string().len();
        let line = format!("{}{}{}", &line[..at], p.app().display(), &line[end..]);
        let data: Vec<u16> = line.encode_utf16().chain([0]).collect();
        // SAFETY: `data` ends in zero, and its length is given in bytes.
        let done = unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                &HSTRING::from(run),
                &HSTRING::from(STARTS),
                REG_SZ.0,
                Some(data.as_ptr().cast()),
                data.len() as u32 * 2,
            )
        };
        // Keep the old program if it would still be started.
        if done != ERROR_SUCCESS {
            return;
        }
    }
    away(&old);
    let _ = fs::remove_file(p.menu.with_file_name(OLD_MENU));
}

fn shortcut(p: &Place) -> windows::core::Result<()> {
    // SAFETY: COM may have been running already, which is fine. Every text ends in zero.
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        link.SetPath(&HSTRING::from(p.app().as_path()))?;
        link.SetWorkingDirectory(&HSTRING::from(p.folder.as_path()))?;
        link.SetDescription(&HSTRING::from(t!("installer-about")))?;
        link.cast::<IPersistFile>()?
            .Save(&HSTRING::from(p.menu.as_path()), true)
    }
}

fn register(p: &Place) -> windows::core::Result<()> {
    let app = p.app().display().to_string();
    let remover = p.folder.join(REMOVER).display().to_string();
    let size: usize = FILES.iter().map(|f| f.1.len()).sum();
    let texts = [
        ("DisplayName", "Margo".to_owned()),
        ("DisplayVersion", margo_version::current().to_string()),
        ("DisplayIcon", app),
        ("InstallLocation", p.folder.display().to_string()),
        ("UninstallString", format!("\"{remover}\" --uninstall")),
        (
            "QuietUninstallString",
            format!("\"{remover}\" --uninstall --quiet"),
        ),
    ];
    // SAFETY: The length is that of `data`, and both names end in zero.
    let set = |name: &str, kind: REG_VALUE_TYPE, data: &[u8]| unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(p.entry.as_str()),
            &HSTRING::from(name),
            kind.0,
            Some(data.as_ptr().cast()),
            data.len() as u32,
        )
        .ok()
    };
    for (name, text) in texts {
        let data: Vec<u8> = text
            .encode_utf16()
            .chain([0])
            .flat_map(u16::to_le_bytes)
            .collect();
        set(name, REG_SZ, &data)?
    }
    // The uninstaller holds all files once more.
    for (name, n) in [
        ("EstimatedSize", (size * 2 / 1024) as u32),
        ("NoModify", 1),
        ("NoRepair", 1),
    ] {
        set(name, REG_DWORD, &n.to_le_bytes())?
    }
    Ok(())
}

/// A text in the registry of this user.
fn read(key: &str, name: &str) -> Option<String> {
    let mut data = [0u16; 2048];
    let mut size = size_of_val(&data) as u32;
    // SAFETY: `size` is the length of `data` in bytes, so no more is written.
    let found = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(key),
            &HSTRING::from(name),
            RRF_RT_REG_SZ,
            None,
            Some(data.as_mut_ptr().cast()),
            Some(&mut size),
        )
    };
    (found == ERROR_SUCCESS)
        .then(|| String::from_utf16_lossy(&data[..(size as usize / 2).saturating_sub(1)]))
}

/// Remove only what the installer made. Settings stay.
fn uninstall(p: &Place, run: &str) -> Done {
    let app = p.app();
    let mut files = leftovers(&p.folder);
    files.extend(FILES.map(|f| p.folder.join(f.0)));
    // The player is only open while the app is.
    files.sort_by_key(|f| !f.ends_with(APP));
    for path in files {
        if path.exists() {
            fs::remove_file(&path).map_err(|e| why(t!("installer-still-open"), e))?
        }
    }
    // The app starts at sign-in through an entry of its own.
    let app = app.display().to_string().to_lowercase();
    if read(run, STARTS).is_some_and(|v| v.to_lowercase().contains(&app)) {
        // SAFETY: Both names end in zero and outlive the call.
        unsafe {
            let _ = RegDeleteKeyValueW(
                HKEY_CURRENT_USER,
                &HSTRING::from(run),
                &HSTRING::from(STARTS),
            );
        }
    }
    if p.menu.exists() {
        fs::remove_file(&p.menu).map_err(|e| why(t!("installer-menu-not-removed"), e))?
    }
    let remover = p.folder.join(REMOVER);
    if remover.exists() && fs::remove_file(&remover).is_err() {
        // This program itself. Windows clears the folder for temporary files.
        let away = std::env::temp_dir().join(format!("margo-{}.exe", std::process::id()));
        fs::rename(&remover, away).map_err(|e| why(t!("installer-remover-not-removed"), e))?
    }
    // Only when nothing else is in it.
    let _ = fs::remove_dir(&p.folder);
    // SAFETY: The name ends in zero and outlives the call.
    unsafe {
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(p.entry.as_str()));
    }
    Ok(())
}

/// The question before anything is changed, for the version that is installed now.
fn question(old: Option<&str>, new: Version) -> String {
    let same = t!("installer-settings-stay");
    let version = new.to_string();
    let Some(old) = old else {
        return t!("installer-install", version = version);
    };
    // A version that cannot be read counts as older.
    let what = match old.parse::<Version>().map(|v| v.cmp(&new)) {
        Ok(Ordering::Greater) => t!("installer-older", old = old, version = version),
        Ok(Ordering::Equal) => t!("installer-again", version = version),
        _ => t!("installer-update", old = old, version = version),
    };
    format!("{what}\n\n{same}")
}

fn ask(text: &str, style: MESSAGEBOX_STYLE) -> bool {
    // SAFETY: Both texts end in zero and outlive the call.
    let answer = unsafe {
        MessageBoxW(
            None,
            &HSTRING::from(text),
            w!("Margo"),
            style | MB_SETFOREGROUND,
        )
    };
    answer == IDYES || answer == IDOK
}

fn open(app: &Path) {
    // SAFETY: Both texts end in zero and outlive the call.
    unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &HSTRING::from(app),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
}

/// Speak like the app that is already here. Everybody else gets English.
fn use_language() {
    let roaming = std::env::var_os("APPDATA").map(PathBuf::from);
    let saved = roaming.into_iter().flat_map(|root| {
        ["Margo", "Edge Deck"].map(|folder| root.join(folder).join("language.txt"))
    });
    if let Some(tag) = saved
        .into_iter()
        .find_map(|file| fs::read_to_string(file).ok())
    {
        language::choose(tag.trim())
    }
}

pub fn run() {
    use_language();
    let has = |flag: &str| std::env::args().any(|a| a == flag);
    let quiet = has("--quiet");
    let sure = |text: &str| quiet || ask(text, MB_YESNO | MB_ICONQUESTION);
    let result = Place::user().and_then(|p| {
        if has("--uninstall") {
            if sure(t!("installer-remove")) {
                uninstall(&p, RUN)?;
                if !quiet {
                    ask(t!("installer-removed"), MB_OK | MB_ICONINFORMATION);
                }
            }
            return Ok(());
        }
        let mut args = std::env::args_os().skip(1);
        if args.any(|arg| arg == "--update-from") {
            let source = args
                .next()
                .ok_or_else(|| t!("installer-no-folder").to_owned())?;
            let source = fs::canonicalize(source).map_err(|e| why(t!("installer-no-folder"), e))?;
            let installed =
                fs::canonicalize(p.app()).map_err(|e| why(t!("installer-no-folder"), e))?;
            if source != installed {
                return Err(t!("installer-no-folder").into());
            }
        }
        let old = read(&p.entry, "DisplayVersion");
        if !sure(&question(old.as_deref(), margo_version::current())) {
            return Ok(());
        }
        install(&p, RUN)?;
        if quiet {
            return Ok(());
        }
        // The old version is in use if its file is still there.
        if !leftovers(&p.folder).is_empty() {
            ask(t!("installer-updated"), MB_OK | MB_ICONINFORMATION);
        } else if ask(t!("installer-installed"), MB_YESNO | MB_ICONINFORMATION) {
            open(&p.app())
        }
        Ok(())
    });
    if let Err(e) = result {
        if !quiet {
            ask(&e, MB_OK | MB_ICONERROR);
        }
        std::process::exit(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installs_updates_and_removes() {
        use std::os::windows::fs::OpenOptionsExt;

        let id = std::process::id();
        let root = std::env::temp_dir().join(format!("margo-installer-{id}"));
        fs::create_dir_all(&root).unwrap();
        let p = Place {
            folder: root.join("Margo"),
            menu: root.join("Margo.lnk"),
            entry: format!(r"Software\MargoSetupTest-{id}"),
        };
        let run = format!(r"{}\Run", p.entry);
        install(&p, &run).unwrap();
        assert_eq!(fs::read(p.app()).unwrap(), b"app");
        assert!(p.menu.metadata().unwrap().len() > 100);
        let installed = read(&p.entry, "DisplayVersion").unwrap();
        assert_eq!(installed, margo_version::current().to_string());
        let remove = read(&p.entry, "UninstallString").unwrap();
        assert!(remove.ends_with("uninstall.exe\" --uninstall"));
        // A file in use, like a running program: it can be renamed, not written.
        fs::write(p.app(), b"old").unwrap();
        let busy = fs::OpenOptions::new()
            .read(true)
            .share_mode(1 | 4)
            .open(p.app())
            .unwrap();
        install(&p, &run).unwrap();
        assert_eq!(fs::read(p.app()).unwrap(), b"app");
        drop(busy);
        install(&p, &run).unwrap();
        assert_eq!(leftovers(&p.folder), [] as [std::path::PathBuf; 0]);
        // Something else in the folder stays.
        fs::write(p.folder.join("mine.txt"), b"x").unwrap();
        let starts = |app: &Path| {
            let text = format!("\"{}\" --login", app.display());
            let data: Vec<u16> = text.encode_utf16().chain([0]).collect();
            // SAFETY: `data` ends in zero, and its length is given in bytes.
            unsafe {
                RegSetKeyValueW(
                    HKEY_CURRENT_USER,
                    &HSTRING::from(run.as_str()),
                    &HSTRING::from(STARTS),
                    REG_SZ.0,
                    Some(data.as_ptr().cast()),
                    data.len() as u32 * 2,
                )
                .ok()
                .unwrap()
            }
        };
        // The entry of another copy stays, its own goes.
        starts(Path::new(r"D:\Other\margo.exe"));
        uninstall(&p, &run).unwrap();
        install(&p, &run).unwrap();
        starts(&p.app());
        assert!(read(&run, STARTS).is_some());
        uninstall(&p, &run).unwrap();
        assert!(read(&run, STARTS).is_none());
        assert!(!p.app().exists() && !p.menu.exists() && !p.folder.join(REMOVER).exists());
        assert!(!p.folder.join(LICENSE).exists() && !p.folder.join(NOTICES).exists());
        assert!(p.folder.join("mine.txt").exists());
        assert!(read(&p.entry, "DisplayVersion").is_none());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn an_old_name_is_replaced() {
        let id = std::process::id();
        let root = std::env::temp_dir().join(format!("margo-rename-{id}"));
        let p = Place {
            folder: root.join("Edge Deck"),
            menu: root.join("Margo.lnk"),
            entry: format!(r"Software\MargoRenameTest-{id}"),
        };
        let run = format!(r"{}\Run", p.entry);
        fs::create_dir_all(&p.folder).unwrap();
        let old = p.folder.join(OLD_APP);
        fs::write(&old, b"old").unwrap();
        let player = p.folder.join(OLD_PLAYER);
        fs::write(&player, b"old").unwrap();
        fs::write(root.join(OLD_MENU), b"old").unwrap();
        let text = format!("\"{}\" --login", old.display());
        let data: Vec<u16> = text.encode_utf16().chain([0]).collect();
        // SAFETY: `data` ends in zero, and its length is given in bytes.
        unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                &HSTRING::from(run.as_str()),
                &HSTRING::from(STARTS),
                REG_SZ.0,
                Some(data.as_ptr().cast()),
                data.len() as u32 * 2,
            )
            .ok()
            .unwrap()
        }
        install(&p, &run).unwrap();
        assert!(
            !old.exists() && !player.exists() && !root.join(OLD_MENU).exists() && p.app().exists()
        );
        let line = read(&run, STARTS).unwrap();
        assert_eq!(line, format!("\"{}\" --login", p.app().display()));
        uninstall(&p, &run).unwrap();
        assert!(read(&run, STARTS).is_none());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn asks_what_fits_the_version() {
        let new = margo_version::current();
        let nightly = Some("0.2.0-nightly.202612250300");
        assert!(question(nightly, "0.2.0".parse().unwrap()).starts_with("Update"));
        assert!(question(Some("who knows"), new).starts_with("Update"));
        assert!(question(None, new).starts_with("Install"));
        assert!(question(Some("0.0.9"), new).starts_with("Update"));
        assert!(question(Some("99.10.0"), new).contains("newer"));
        assert!(question(Some(&new.to_string()), new).contains("again"));
    }
}
