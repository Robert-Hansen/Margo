//! The logo in the window, the taskbar and the tray: the dark one, the light one, or the one that
//! goes with the system.
use super::*;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering::Relaxed};

const FILE: &str = "logo.json";
pub const DARK: &[u8] = include_bytes!("../../../../assets/margo.png");
const LIGHT: &[u8] = include_bytes!("../../../../assets/margo-light.png");
/// 0 for dark, 1 for light and 2 for the system's colours.
static CHOICE: AtomicU8 = AtomicU8::new(0);
/// What the windows last knew about the system.
static SYSTEM_DARK: AtomicBool = AtomicBool::new(true);

/// Reads the choice. Before the first window opens, so that it opens with the right icon.
pub fn load() {
    let saved = fs::read(profiles::file(0, FILE))
        .ok()
        .and_then(|b| serde_json::from_slice::<u8>(&b).ok());
    CHOICE.store(saved.filter(|c| *c < 3).unwrap_or(0), Relaxed);
    if let Some(dark) = rune::tray::taskbar_dark() {
        SYSTEM_DARK.store(dark, Relaxed)
    }
    let light = light();
    #[cfg(windows)]
    rune::set_app_icon_resource(resource(light));
    #[cfg(not(windows))]
    let _ = rune::set_app_icon(picture(light));
}

/// The windows tell what colours the system has.
pub fn seen(dark: bool) {
    // The taskbar of Windows can differ from its windows, and knows better.
    if !cfg!(windows) {
        SYSTEM_DARK.store(dark, Relaxed)
    }
}

pub fn chosen(choice: u8, system_dark: bool) -> bool {
    choice == 1 || choice == 2 && !system_dark
}

pub fn light() -> bool {
    chosen(CHOICE.load(Relaxed), SYSTEM_DARK.load(Relaxed))
}

pub fn picture(light: bool) -> &'static [u8] {
    if light { LIGHT } else { DARK }
}

pub fn tray_icon() -> Result<rune::TrayIcon, rune::TrayError> {
    rune::TrayIcon::from_png_resized(picture(light()), 32)
}

/// Changes the icons when the choice or the system did.
pub fn follow(s: &Deck) {
    static SHOWN: AtomicU8 = AtomicU8::new(2);
    if let Some(dark) = rune::tray::taskbar_dark() {
        SYSTEM_DARK.store(dark, Relaxed)
    }
    let light = light();
    let before = SHOWN.swap(light as u8, Relaxed);
    // The first time, everything was just made with the right one.
    if before == light as u8 || before == 2 {
        return;
    }
    if let Ok(icon) = tray_icon() {
        s.setup.startup.show_icon(icon)
    }
    #[cfg(windows)]
    {
        rune::set_app_icon_resource(resource(light));
        platform::window_icon(resource(light));
    }
    #[cfg(not(windows))]
    let _ = rune::set_app_icon(picture(light));
}

/// The number of the icon in `assets/margo.rc`.
#[cfg(windows)]
fn resource(light: bool) -> u16 {
    if light { 102 } else { 101 }
}

pub fn setting(k: &Kit) -> El {
    controls::setting(
        t!("prefs-logo"),
        if cfg!(target_os = "linux") {
            t!("prefs-logo-help-linux")
        } else {
            t!("prefs-logo-help")
        },
        controls::choice(
            k,
            "logo",
            &[t!("common-dark"), t!("common-light"), t!("common-system")],
            CHOICE.load(Relaxed) as usize,
            |s, v| {
                CHOICE.store(v as u8, Relaxed);
                if profiles::stored() && profiles::write(0, FILE, v.to_string().as_bytes()).is_err()
                {
                    s.status = t!("prefs-logo-not-saved").into()
                }
                follow(s)
            },
        ),
    )
}

/// The logo at the top of the window.
pub fn mark() -> El {
    mark_at(36.)
}

pub fn mark_at(size: f32) -> El {
    thread_local! {
        static LOGO: [rune::Image; 2] = [DARK, LIGHT]
            .map(|png| rune::ImageCache::new(std::sync::Arc::new(|| {})).load(png));
    }
    LOGO.with(|logo| {
        el().size(size, size)
            .pixels_fit(logo[light() as usize].pixels(), rune::SurfaceFit::Fit)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_logo_follows_the_choice_and_the_system() {
        assert!(!chosen(0, false) && !chosen(0, true));
        assert!(chosen(1, false) && chosen(1, true));
        assert!(chosen(2, false) && !chosen(2, true));
        for light in [false, true] {
            assert!(rune::TrayIcon::from_png_resized(picture(light), 32).is_ok())
        }
    }
}
