//! One Margo for each settings folder. The first one locks a file there until it ends, also
//! when it crashes. A later one leaves a call beside it, which asks the first for its window.
use std::{
    fs::{self, File, OpenOptions, TryLockError},
    path::Path,
    thread,
    time::{Duration, Instant},
};

const LOCK: &str = "running";
const CALL: &str = "show";
/// A start that takes over from a Margo that is just ending gets its turn within this time.
const LOOK: Duration = Duration::from_millis(50);

/// The right to use a settings folder, until it is dropped. Empty where files cannot be
/// locked: Margo then starts as if it were alone.
pub struct Turn(#[expect(dead_code, reason = "Only held, for its lock")] Option<File>);

pub enum Start {
    First(Turn),
    /// The one that is open shows its window.
    Shown,
    /// One is open, but does not answer.
    Silent,
}

/// Nothing while another Margo has the folder.
fn attempt(folder: &Path) -> Option<Turn> {
    let file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(folder.join(LOCK));
    let Ok(file) = file else {
        return Some(Turn(None));
    };
    match file.try_lock() {
        Ok(()) => Some(Turn(Some(file))),
        Err(TryLockError::WouldBlock) => None,
        Err(TryLockError::Error(_)) => Some(Turn(None)),
    }
}

/// Takes the folder over from a Margo that has ended. The system may need a moment to notice.
pub fn take(folder: &Path, patience: Duration) -> Option<Turn> {
    let start = Instant::now();
    loop {
        let turn = attempt(folder);
        if turn.is_some() || start.elapsed() >= patience {
            return turn;
        }
        thread::sleep(LOOK)
    }
}

/// Starts here, or asks the Margo that is open to show itself.
pub fn start(folder: &Path, patience: Duration) -> Start {
    let call = folder.join(CALL);
    let start = Instant::now();
    let mut called = false;
    loop {
        if let Some(turn) = attempt(folder) {
            // Nobody else is there to answer it.
            let _ = fs::remove_file(&call);
            return Start::First(turn);
        }
        if !called {
            let_forward();
            called = fs::write(&call, token()).is_ok()
        } else if !call.exists() {
            return Start::Shown;
        }
        if start.elapsed() >= patience {
            let _ = fs::remove_file(&call);
            return Start::Silent;
        }
        thread::sleep(LOOK)
    }
}

pub fn called(folder: &Path) -> bool {
    folder.join(CALL).exists()
}

/// Answers the call. Gives what lets the window come to the front, empty where nothing is needed.
pub fn answer(folder: &Path) -> Option<String> {
    let call = folder.join(CALL);
    let token = fs::read_to_string(&call).ok()?;
    fs::remove_file(call).ok()?;
    Some(token)
}

/// Linux desktops give this to a program that the person opens.
fn token() -> String {
    if !cfg!(target_os = "linux") {
        return String::new();
    }
    ["XDG_ACTIVATION_TOKEN", "DESKTOP_STARTUP_ID"]
        .iter()
        .find_map(|name| std::env::var(name).ok())
        .unwrap_or_default()
}

/// Windows lets only the program that the person just opened come to the front.
fn let_forward() {
    // SAFETY: It takes a number and touches no memory.
    #[cfg(windows)]
    unsafe {
        use windows::Win32::UI::WindowsAndMessaging::{ASFW_ANY, AllowSetForegroundWindow};

        let _ = AllowSetForegroundWindow(ASFW_ANY);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{path::PathBuf, process::Command};

    const SHORT: Duration = Duration::from_millis(300);
    const LONG: Duration = Duration::from_secs(20);

    struct Place(PathBuf);

    impl Place {
        fn new(name: &str) -> Self {
            let id = std::process::id();
            let folder = std::env::temp_dir().join(format!("margo-instance-{name}-{id}"));
            fs::create_dir_all(&folder).unwrap();
            Self(folder)
        }
    }

    impl Drop for Place {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_second_start_shows_the_first() {
        let place = Place::new("second");
        let Start::First(_turn) = start(&place.0, SHORT) else {
            panic!("the first start found another")
        };
        thread::scope(|scope| {
            let second = scope.spawn(|| start(&place.0, LONG));
            while !called(&place.0) {
                thread::sleep(LOOK)
            }
            while answer(&place.0).is_none() {
                thread::sleep(LOOK)
            }
            assert!(matches!(second.join().unwrap(), Start::Shown));
        });
        assert!(!called(&place.0));
    }

    #[test]
    fn a_margo_that_hangs_is_told_apart() {
        let place = Place::new("hangs");
        let _turn = take(&place.0, SHORT).unwrap();
        assert!(matches!(start(&place.0, SHORT), Start::Silent));
        assert!(!called(&place.0), "the call would open it later");
        assert!(take(&place.0, SHORT).is_none());
    }

    #[test]
    fn a_restart_waits_for_the_old_one() {
        let place = Place::new("restart");
        let turn = take(&place.0, SHORT).unwrap();
        thread::scope(|scope| {
            let next = scope.spawn(|| start(&place.0, LONG));
            while !called(&place.0) {
                thread::sleep(LOOK)
            }
            drop(turn);
            assert!(matches!(next.join().unwrap(), Start::First(_)));
        });
        assert!(!called(&place.0), "its own call would open it again");
    }

    #[test]
    fn other_settings_have_their_own() {
        let (one, two) = (Place::new("one"), Place::new("two"));
        let _turn = take(&one.0, SHORT).unwrap();
        assert!(matches!(start(&two.0, SHORT), Start::First(_)));
    }

    #[test]
    fn a_crash_leaves_no_lock() {
        const FOLDER: &str = "MARGO_TEST_INSTANCE";
        // The second process: it holds the folder until it is ended.
        if let Some(folder) = std::env::var_os(FOLDER) {
            let _turn = take(Path::new(&folder), SHORT).unwrap();
            fs::write(Path::new(&folder).join("ready"), []).unwrap();
            thread::sleep(LONG);
            return;
        }
        let place = Place::new("crash");
        let mut other = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "instance::tests::a_crash_leaves_no_lock"])
            .env(FOLDER, &place.0)
            .spawn()
            .unwrap();
        let begin = Instant::now();
        while !place.0.join("ready").exists() && begin.elapsed() < LONG {
            thread::sleep(LOOK)
        }
        let busy = take(&place.0, Duration::ZERO).is_none();
        other.kill().unwrap();
        other.wait().unwrap();
        assert!(busy);
        assert!(take(&place.0, LONG).is_some());
    }
}
