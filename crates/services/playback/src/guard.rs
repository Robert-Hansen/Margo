//! Starts Margo again after a crash. On Windows a small second process waits for the first
//! one to end. Linux and macOS only tell the parent how a program ended, so there the first
//! process waits and the second one is the app.
use super::*;

pub const MUSIC: &str = "recovery-music.json";
pub const AGAIN: &str = "restart";

pub fn restart_when_done() -> bool {
    fs::write(profiles::file(0, AGAIN), []).is_ok()
}

pub fn wanted() -> bool {
    fs::remove_file(profiles::file(0, AGAIN)).is_ok()
}

/// Whether this start follows a crash.
pub fn recovered() -> bool {
    std::env::args().any(|a| a == "--recovered")
}

/// Remember whether music plays, so that it can go on after a crash.
pub fn note_music(plays: bool) {
    if !voice::preview() {
        let _ = fs::write(MUSIC, if plays { "true" } else { "false" });
    }
}

/// Whether music played when the app crashed.
pub fn music_was_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        !voice::preview() && recovered() && fs::read(MUSIC).is_ok_and(|b| b == b"true")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_restart_is_requested_once() {
        let folder = std::env::temp_dir().join(format!("margo-restart-{}", std::process::id()));
        fs::create_dir(&folder).unwrap();
        profiles::ROOT.with(|root| root.set(folder.clone()).unwrap());
        assert!(!wanted());
        assert!(restart_when_done());
        assert!(wanted());
        assert!(!wanted());
        fs::remove_dir(folder).unwrap();
    }
}
