pub use margo_ui_unpack::startup::*;

use super::*;
use rune::{LoginItemOptions, LoginItemStatus as Login, Tray, TrayEvent, TrayItem, TraySpec};
use std::path::{Path, PathBuf};

const ID: &str = "app.edgedeck.controller";
const FILE: &str = "start-in-tray.json";
const CLOSE_FILE: &str = "close-to-tray.json";
/// Files that older versions kept beside wherever they were started.
const MOVED: [&str; 28] = [
    "accent.json",
    "access.json",
    "activity.jsonl",
    "bindings.json",
    "chart-speed.json",
    "close-to-tray.json",
    "controller-window.json",
    "deck-online-session.json",
    "discord-favorites.json",
    "gallery.json",
    "media.json",
    "music-login",
    "music-preferences.json",
    "music-stats.json",
    "overlay.json",
    "playback.json",
    "profiles",
    "profiles.json",
    "shortcuts.json",
    "start-in-tray.json",
    "strip.json",
    "tips.bin",
    "weather-location.json",
    "widget-font.txt",
    "widget-values.json",
    "work-widgets.json",
    "discord-settings.json",
    "timers.json",
];

pub fn home() -> Option<PathBuf> {
    // The second name is from when the app was called Edge Deck.
    for name in ["MARGO_SETTINGS", "EDGE_DECK_SETTINGS"] {
        if let Some(folder) = std::env::var_os(name) {
            return Some(folder.into());
        }
    }
    if let Some(folder) = std::env::current_exe().ok().and_then(|p| portable(&p)) {
        return Some(folder);
    }
    let user = |name: &str| std::env::var_os(name).map(PathBuf::from);
    let (base, new, old) = if cfg!(windows) {
        (user("APPDATA")?, "Margo", "Edge Deck")
    } else if cfg!(target_os = "macos") {
        let base = user("HOME")?.join("Library/Application Support");
        (base, "Margo", "Edge Deck")
    } else {
        let base = user("XDG_CONFIG_HOME").or_else(|| Some(user("HOME")?.join(".config")))?;
        (base, "margo", "edge-deck")
    };
    Some(settled(&base, new, old))
}

/// A copy with `portable.txt` beside it keeps its settings there too, in `data`.
fn portable(program: &Path) -> Option<PathBuf> {
    program
        .with_file_name("portable.txt")
        .is_file()
        .then(|| program.with_file_name("data"))
}

/// Settings made under the old name of the app stay in use where they are.
pub fn settled(base: &Path, new: &str, old: &str) -> PathBuf {
    let (new, old) = (base.join(new), base.join(old));
    if !new.join("layout.bin").exists() && old.join("layout.bin").exists() {
        old
    } else {
        new
    }
}

fn copy(from: &Path, to: &Path) -> std::io::Result<()> {
    if !from.is_dir() {
        return fs::copy(from, to).map(|_| ());
    }
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        copy(&entry.path(), &to.join(entry.file_name()))?
    }
    Ok(())
}

/// Bring settings from an old place. The originals stay where they are. The layout goes
/// last, because it marks a finished move.
pub fn adopt(old: &Path, home: &Path) -> std::io::Result<()> {
    for name in MOVED {
        let from = old.join(name);
        // A browser profile may hold files that cannot be read. Signing in again fixes that.
        if from.exists() && copy(&from, &home.join(name)).is_err() && name != "music-login" {
            return Err(std::io::Error::other(name));
        }
    }
    for entry in fs::read_dir(old)?.flatten() {
        let name = entry.file_name();
        let text = name.to_string_lossy();
        if text.starts_with("playback-") && text.ends_with(".json") {
            copy(&entry.path(), &home.join(&name))?
        }
    }
    copy(&old.join("layout.bin"), &home.join("layout.bin"))
}

/// Keep all settings in one place, no matter where the app is started from.
pub fn use_settings_folder() {
    let special = [
        "--snap",
        "--output-preview",
        "--check-output",
        "--check-playback",
        "--check-update",
    ];
    if std::env::args().any(|a| special.contains(&a.as_str())) {
        return;
    }
    // Sign-in items from older versions name the folder they were set up in.
    let named = std::env::args_os().skip(1).find_map(|arg| {
        arg.to_str()?
            .strip_prefix("--edge-directory=")
            .map(PathBuf::from)
    });
    let Some(home) = home() else { return };
    let ready = fs::create_dir_all(&home).and_then(|()| {
        if home.join("layout.bin").exists() {
            return Ok(());
        }
        let beside = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(Path::to_path_buf));
        let old = named
            .into_iter()
            .chain(std::env::current_dir())
            .chain(beside)
            .find(|p| p.join("layout.bin").is_file());
        old.map_or(Ok(()), |old| adopt(&old, &home))
    });
    // Without its folder the app keeps working where it was started.
    if let Err(e) = ready.and_then(|()| std::env::set_current_dir(&home)) {
        margo_log::error("app", format!("Cannot use the settings folder: {e}"))
    }
}

/// Shows a folder below the settings folder, or that one itself for an empty name.
pub fn show_folder(s: &mut Deck, name: &str) {
    if cfg!(any(test, feature = "testing")) {
        return;
    }
    let program = if cfg!(windows) {
        "explorer.exe"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    // Without this check the file manager would open some other folder.
    let opened = std::env::current_dir()
        .and_then(|home| home.join(name).canonicalize().map(|_| home.join(name)))
        .and_then(|folder| std::process::Command::new(program).arg(folder).spawn());
    match opened {
        Ok(mut child) => {
            std::thread::spawn(move || child.wait());
        }
        Err(_) => s.status = t!("prefs-folder-not-opened").into(),
    }
}

pub fn options() -> LoginItemOptions {
    LoginItemOptions::new().app_id(ID).display_name("Margo")
}

// Resolve stable IDs again when the native menu closes. A rule may have
// changed profiles or a screen may have moved while the menu was open.
pub fn choose(s: &mut Deck, id: &str) -> bool {
    if s.access.viewer && !id.starts_with("screen:") {
        return false;
    }
    if profiles::busy(s) {
        return false;
    }
    if id == "automatic" {
        profiles::shortcut(s, 0);
        return s.profiles.automatic();
    }
    if let Some(key) = id
        .strip_prefix("profile:")
        .and_then(|v| v.parse::<u64>().ok())
    {
        let index = s.profiles.choices().position(|(k, _)| k == key);
        if let Some(index) = index {
            profiles::shortcut(s, index + 1);
            return s.profile == key && !s.profiles.automatic();
        }
    }
    if let Some((profile, screen)) = id.strip_prefix("screen:").and_then(|v| v.split_once(':'))
        && profile.parse::<u64>().ok() == Some(s.profile)
        && let Ok(key) = screen.parse::<usize>()
        && let Some(p) = s.names.iter().position(|n| *n == key)
    {
        if (2..SETUP).contains(&s.panel) {
            s.panel = p + 2
        }
        select_page(s, p);
        return true;
    }
    false
}

fn tray(app: rune::AppHandle<Deck>, items: Vec<TrayItem>) -> Result<Tray, rune::TrayError> {
    let icon = logo::tray_icon()?;
    let spec = TraySpec::new(ID, "Margo", icon)
        .tooltip("Margo")
        .menu(items);
    Tray::new(spec, move |event| match event {
        TrayEvent::Activate { token: Some(t) } => app.activate(t),
        TrayEvent::Activate { token: None } => app.open(),
        TrayEvent::Menu(id) => match id.as_str() {
            "open" => app.open(),
            "hide" => app.hide(),
            "overlay" => app.update(|s, _| toggle_output(s)),
            "quit" => app.quit(),
            _ => app.update(move |s, tx| {
                if choose(s, &id) && (2..SETUP).contains(&s.panel) {
                    tx.scroll_into_view(screens::row_key(s, s.page));
                }
            }),
        },
        _ => {}
    })
}

pub fn toggle_output(s: &mut Deck) {
    if s.access.viewer {
        return;
    }
    if output::requested(s) {
        stop(s)
    } else {
        start(s)
    }
}

fn preference(file: &str) -> bool {
    fs::read(profiles::file(0, file))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or(false)
}

pub fn initialize(s: &mut Deck, app: rune::AppHandle<Deck>) -> bool {
    let items = menu(s);
    let state = &mut s.setup.startup;
    state.tray = tray(app.clone(), items.clone()).ok();
    state.menu = items;
    state.minimized = preference(FILE);
    state.close_to_tray = preference(CLOSE_FILE);
    std::thread::spawn(move || {
        let login = rune::login_item::status_with(&options());
        app.update(move |s, _| s.setup.startup.login = Some(login));
    });
    state.hide_on_minimize()
}

fn set_login(s: &mut Deck) {
    let Some(app) = s.identify.app.clone() else {
        return;
    };
    let state = &mut s.setup.startup;
    if state.busy {
        return;
    }
    let enable = state.login != Some(Login::Enabled);
    state.busy = true;
    s.status.clear();
    std::thread::spawn(move || {
        let result = rune::login_item::set_enabled_with(enable, &options());
        app.update(move |s, _| {
            s.setup.startup.busy = false;
            match result {
                Ok(status) => {
                    access::audit(s, "sign-in launch", enable);
                    s.setup.startup.login = Some(status);
                    s.status = notices::done(t!("prefs-startup-saved"))
                }
                Err(_) => s.status = t!("prefs-startup-not-saved").into(),
            }
        });
    });
}

fn toggle_preference(s: &mut Deck, file: &str, access: fn(&mut Startup) -> &mut bool) {
    let value = access(&mut s.setup.startup);
    let enabled = !*value;
    if profiles::stored()
        && profiles::write(0, file, if enabled { b"true" } else { b"false" }).is_err()
    {
        s.status = t!("prefs-tray-not-saved").into();
        return;
    }
    *value = enabled;
    access::audit(s, file, enabled);
    s.status.clear();
}

pub fn settings(s: &Deck, w: f32, k: &Kit) -> El {
    let state = &s.setup.startup;
    let available = state.ready() || s.output.is_none();
    let desc = match state.login {
        Some(Login::RequiresApproval) => t!("prefs-login-allow"),
        Some(Login::NotFound) => t!("prefs-login-bundle"),
        Some(Login::Unsupported) => t!("prefs-login-unavailable"),
        _ => t!("prefs-login-help"),
    };
    let login = controls::toggle(t!("prefs-login"), state.login == Some(Login::Enabled))
        .on_toggle(set_login)
        .build(k)
        .key("start-login");
    let disabled = state.busy
        || (state.login.is_none() && s.output.is_some())
        || matches!(state.login, Some(Login::NotFound | Login::Unsupported));
    let tray = controls::toggle(t!("prefs-tray"), state.minimized)
        .on_toggle(|s: &mut Deck| toggle_preference(s, FILE, |v| &mut v.minimized))
        .build(k)
        .key("start-tray");
    let close = controls::toggle(t!("prefs-close-to-tray"), state.close_to_tray)
        .on_toggle(|s: &mut Deck| toggle_preference(s, CLOSE_FILE, |v| &mut v.close_to_tray))
        .build(k)
        .key("close-tray");
    group(
        w,
        vec![
            also(
                setting(
                    t!("prefs-login"),
                    desc,
                    controls::interactive(login, disabled).help(if disabled {
                        desc
                    } else {
                        t!("prefs-login-hint")
                    }),
                ),
                t!("prefs-login-words"),
            ),
            also(
                setting(
                    t!("prefs-tray"),
                    if available {
                        t!("prefs-tray-help")
                    } else {
                        t!("prefs-tray-none")
                    },
                    controls::interactive(tray, !available && !state.minimized).help(
                        if available {
                            t!("prefs-tray-hint")
                        } else {
                            t!("prefs-tray-required")
                        },
                    ),
                ),
                t!("prefs-tray-words"),
            ),
            also(
                setting(
                    t!("prefs-close-to-tray"),
                    if available {
                        t!("prefs-close-help")
                    } else {
                        t!("prefs-close-none")
                    },
                    controls::interactive(close, !available && !state.close_to_tray).help(
                        if available {
                            t!("prefs-close-hint")
                        } else {
                            t!("prefs-tray-required")
                        },
                    ),
                ),
                t!("prefs-close-words"),
            ),
            also(
                setting(
                    t!("prefs-folder"),
                    t!("prefs-folder-help"),
                    controls::button(t!("common-open"))
                        .on_press(|s: &mut Deck| show_folder(s, ""))
                        .build(k)
                        .key("settings-folder")
                        .clickable(),
                ),
                t!("prefs-folder-words"),
            ),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_of_the_old_name_stay_in_use() {
        let base = std::env::temp_dir().join(format!("margo-home-{}", std::process::id()));
        let pick = || settled(&base, "Margo", "Edge Deck");
        assert_eq!(pick(), base.join("Margo"));
        for (made, expected) in [("Edge Deck", "Edge Deck"), ("Margo", "Margo")] {
            fs::create_dir_all(base.join(made)).unwrap();
            fs::write(base.join(made).join("layout.bin"), b"x").unwrap();
            assert_eq!(pick(), base.join(expected));
        }
        fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn a_portable_copy_keeps_its_settings_beside_it() {
        let base = std::env::temp_dir().join(format!("margo-portable-{}", std::process::id()));
        fs::create_dir_all(&base).unwrap();
        let program = base.join("margo");
        assert_eq!(portable(&program), None);
        fs::write(base.join("portable.txt"), b"x").unwrap();
        assert_eq!(portable(&program), Some(base.join("data")));
        fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn old_settings_are_copied_once_and_kept() {
        let root = std::env::temp_dir().join(format!("margo-move-{}", std::process::id()));
        let (old, home) = (root.join("old"), root.join("home"));
        fs::create_dir_all(old.join("profiles/7")).unwrap();
        fs::create_dir_all(&home).unwrap();
        for name in [
            "layout.bin",
            "media.json",
            "playback-3.json",
            "profiles/7/layout.bin",
            "package.json",
        ] {
            fs::write(old.join(name), name).unwrap();
        }
        adopt(&old, &home).unwrap();
        for name in [
            "layout.bin",
            "media.json",
            "playback-3.json",
            "profiles/7/layout.bin",
        ] {
            assert_eq!(fs::read_to_string(home.join(name)).unwrap(), name);
            assert!(old.join(name).exists());
        }
        assert!(!home.join("package.json").exists());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn login_registration_in_memory() {
        // Never change a developer's OS login preferences in a test.
        if std::env::var("RUNE_LOGIN_ITEM").as_deref() != Ok("memory") {
            return;
        }
        let opts = options();
        for enabled in [true, false] {
            let result = rune::login_item::set_enabled_with(enabled, &opts).unwrap();
            assert_eq!(result.is_enabled(), enabled);
            assert_eq!(rune::login_item::status_with(&opts), result);
        }
    }
}
