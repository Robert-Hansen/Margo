//! Starts Margo again after a crash. On Windows a small second process waits for the first
//! one to end. Linux and macOS only tell the parent how a program ended, so there the first
//! process waits and the second one is the app.
pub use margo_ui_settings::guard::*;

use super::*;

pub const FILE: &str = "recovery.json";
/// More crashes than this in ten minutes will not fix themselves.
pub const TRIES: usize = 3;
pub const SPAN: i64 = 600;

/// A panic of Rust, or one of the errors with which Windows ends a program. Closing the
/// app, ending it in Task Manager and signing out look different.
#[cfg(any(windows, test))]
pub fn crashed(code: u32) -> bool {
    // Ctrl+C, and a program that starts while Windows shuts down.
    const ORDERLY: [u32; 2] = [0xC000_013A, 0xC000_0142];
    code == 101 || (0xC000_0000..0xD000_0000).contains(&code) && !ORDERLY.contains(&code)
}

/// Note this crash. False when there were too many.
pub fn again(times: &mut Vec<i64>, now: i64) -> bool {
    times.retain(|t| (now - SPAN..=now).contains(t));
    if times.len() >= TRIES {
        return false;
    }
    times.push(now);
    true
}

/// Pictures and checks. They have neither a guard nor a log.
pub fn aside(mut args: impl Iterator<Item = std::ffi::OsString>) -> bool {
    let special = ["--snap", "--scene", "--output-preview"];
    args.any(|a| special.iter().any(|s| a == *s) || a.to_string_lossy().starts_with("--check-"))
}

pub fn plain(args: impl Iterator<Item = std::ffi::OsString>) -> bool {
    let args: Vec<_> = args.collect();
    // The guard itself is not guarded.
    let guard = args.iter().any(|a| a == "--guard" || a == "--no-guard");
    !guard && !aside(args.into_iter())
}

/// Whether this start needs the settings for itself. A window with a scene does not.
fn alone(mut args: impl Iterator<Item = std::ffi::OsString>) -> bool {
    !(cfg!(debug_assertions) && args.any(|a| a == "--window-preview"))
}

/// How long the Margo that is open may take to answer.
const PATIENCE: Duration = Duration::from_secs(10);
/// How long the system may take to let go of the lock of one that has ended.
#[cfg(windows)]
const ENDING: Duration = Duration::from_secs(3);

/// Tells that the Margo that is open does not answer. Ending it could lose settings.
fn silent() {
    languages::load();
    rune::MessageDialog::warning(t!("window-no-answer"))
        .title("Margo")
        .detail(t!("window-no-answer-help"))
        .show();
}

/// What a crash was, by the code that Windows gives for it.
pub fn story(code: u32) -> &'static str {
    match code {
        101 => "Margo stopped because of a mistake in its code",
        0xC000_0005 => "Margo stopped: it used memory that is not its own",
        0xC000_00FD => "Margo stopped: out of stack",
        0xC000_0409 => "Margo stopped itself",
        _ => "Margo stopped",
    }
}

/// Use the selected settings folder only when startup could actually enter it.
pub fn settings() -> Option<std::path::PathBuf> {
    let here = std::env::current_dir().ok()?;
    (here.canonicalize().ok()? == startup::home()?.canonicalize().ok()?).then_some(here)
}

/// Call this first. True when this process was only the guard and is done.
pub fn run() -> bool {
    #[cfg(windows)]
    let mut args = std::env::args_os().skip(1).peekable();
    #[cfg(windows)]
    if args.next_if(|a| a == "--guard").is_some() {
        let process = args.next().and_then(|a| a.to_str()?.parse().ok());
        if let Some(process) = process {
            watch(process, args.collect())
        }
        return true;
    }
    if plain(std::env::args_os().skip(1)) && alone(std::env::args_os().skip(1)) {
        let place = std::env::current_dir();
        startup::use_settings_folder();
        if let Ok(exe) = std::env::current_exe()
            && let Some(settings) = settings()
        {
            // A viewer saves nothing, so it may run beside the others.
            let viewer = access::Session::load().viewer;
            let turn = match (!viewer).then(|| instance::start(&settings, PATIENCE)) {
                Some(instance::Start::Shown) => return true,
                Some(instance::Start::Silent) => {
                    silent();
                    return true;
                }
                Some(instance::Start::First(turn)) => Some(turn),
                None => None,
            };
            let _ = wanted();
            release::clean_programs(&exe);
            let taken_back = release::trial::interrupted(&settings, &exe);
            let installed =
                !viewer && release::carry_out(&settings, &exe).is_some_and(|r| r.is_ok());
            if taken_back || installed {
                drop(turn);
                return launch(
                    &exe,
                    std::env::args_os().skip(1),
                    place.as_deref().ok(),
                    false,
                );
            }
            // Until this process ends, however it ends.
            static TURN: std::sync::OnceLock<Option<instance::Turn>> = std::sync::OnceLock::new();
            let _ = TURN.set(turn);
        }
        if let Ok(place) = place {
            let _ = std::env::set_current_dir(place);
        }
    }
    #[cfg(not(windows))]
    if plain(std::env::args_os().skip(1)) {
        parent::run()
    }
    #[cfg(windows)]
    if plain(std::env::args_os().skip(1)) {
        let _ = std::env::current_exe().map(|exe| {
            let mut c = std::process::Command::new(exe);
            c.arg("--guard").arg(std::process::id().to_string());
            c.args(std::env::args_os().skip(1).filter(|a| a != "--recovered"));
            spawn(c)
        });
    }
    false
}

fn launch(
    exe: &Path,
    args: impl Iterator<Item = std::ffi::OsString>,
    place: Option<&Path>,
    recovered: bool,
) -> bool {
    let mut cmd = std::process::Command::new(exe);
    cmd.args(args.filter(|arg| arg != "--recovered" && arg != "--no-guard"));
    if recovered {
        cmd.arg("--recovered");
    }
    if let Some(place) = place {
        cmd.current_dir(place);
    }
    #[cfg(windows)]
    return spawn(cmd);
    #[cfg(not(windows))]
    {
        use std::os::unix::process::CommandExt;
        let _ = cmd.exec();
        false
    }
}

#[cfg(windows)]
pub fn spawn(mut c: std::process::Command) -> bool {
    use std::process::Stdio;

    c.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .is_ok()
}

/// Whether it may start again, after this crash is noted.
pub fn note() -> bool {
    let mut times: Vec<i64> = fs::read(FILE)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    let more = again(&mut times, Local::now().timestamp());
    let _ = fs::write(FILE, serde_json::to_vec(&times).unwrap());
    more
}

/// Notes and logs a crash. False when there were too many.
fn go_on(ending: &str) -> bool {
    margo_log::error("guard", ending);
    let more = note();
    if more {
        margo_log::info("guard", "Margo starts again")
    } else {
        margo_log::error(
            "guard",
            "More than three crashes in ten minutes. Margo stays closed",
        )
    }
    more
}

/// Call this only once the app has ended, so that two programs never write at once.
fn open_log() {
    if let Err(e) = margo_log::open(Path::new("log")) {
        margo_log::warning("guard", format!("Cannot write the log to its file: {e}"))
    }
}

#[cfg(windows)]
pub fn watch(process: u32, args: Vec<std::ffi::OsString>) {
    let place = std::env::current_dir();
    startup::use_settings_folder();
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let Some(settings) = settings() else { return };
    let Some(code) = wait(process) else { return };
    if code != 0 && !crashed(code) {
        return;
    }
    let viewer = access::Session::load().viewer;
    // Nobody may start Margo while this process installs. If somebody was faster, that one
    // does all of this by itself.
    let turn = (!viewer)
        .then(|| instance::take(&settings, ENDING))
        .flatten();
    if turn.is_none() && !viewer {
        return;
    }
    if code == 0 {
        open_log();
        if !viewer {
            release::carry_out(&settings, &exe);
            if wanted() {
                drop(turn);
                launch(&exe, args.into_iter(), place.as_deref().ok(), false);
            }
        }
        return;
    }
    open_log();
    if release::trial::crashed(&settings, &exe) {
        drop(turn);
        launch(&exe, args.into_iter(), place.as_deref().ok(), false);
        return;
    }
    if !go_on(&format!("{} (code {code:#X})", story(code))) {
        return;
    }
    // Give the sound device and the display time to notice.
    std::thread::sleep(Duration::from_secs(1));
    drop(turn);
    launch(&exe, args.into_iter(), place.as_deref().ok(), true);
}

/// How a process ended, once it has.
#[cfg(windows)]
pub fn wait(process: u32) -> Option<u32> {
    use windows::Win32::{Foundation::CloseHandle, System::Threading::*};

    // SAFETY: The handle is checked, only used here and closed once.
    unsafe {
        let rights = PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE;
        let handle = OpenProcess(rights, false, process).ok()?;
        WaitForSingleObject(handle, INFINITE);
        let mut code = 0;
        let read = GetExitCodeProcess(handle, &mut code);
        let _ = CloseHandle(handle);
        read.ok().map(|()| code)
    }
}

#[cfg(not(windows))]
pub mod parent {
    use super::*;
    use std::{
        os::unix::process::ExitStatusExt,
        process::{Command, ExitStatus},
        sync::atomic::{AtomicI32, Ordering},
    };

    static CHILD: AtomicI32 = AtomicI32::new(0);

    /// What ends this process is meant for the app.
    extern "C" fn pass(signal: libc::c_int) {
        let child = CHILD.load(Ordering::Relaxed);
        if child > 0 {
            // SAFETY: This is one of the few calls that a signal handler may make.
            unsafe { libc::kill(child, signal) };
        }
    }

    /// A panic of Rust, or a mistake that the system stops. Closing the app, ending it and
    /// signing out look different.
    pub fn crashed(status: ExitStatus) -> bool {
        use libc::*;

        const FAULTS: [c_int; 6] = [SIGILL, SIGTRAP, SIGABRT, SIGBUS, SIGFPE, SIGSEGV];
        status.code() == Some(101) || status.signal().is_some_and(|s| FAULTS.contains(&s))
    }

    /// How a crash is told in the log.
    pub fn ending(status: ExitStatus) -> String {
        let Some(signal) = status.signal() else {
            let code = status.code().unwrap_or_default();
            return format!("{} (code {code:#X})", story(code as u32));
        };
        // What Windows calls the same.
        let code = match signal {
            libc::SIGSEGV | libc::SIGBUS => 0xC000_0005,
            libc::SIGABRT => 0xC000_0409,
            _ => 0,
        };
        format!("{} (signal {signal})", story(code))
    }

    /// Runs the app as a second process until it ends in good order. Comes back only when
    /// that is not possible.
    pub fn run() {
        let Ok(exe) = std::env::current_exe() else {
            return;
        };
        let place = std::env::current_dir();
        let args: Vec<_> = std::env::args_os().skip(1).collect();
        let mut again = false;
        loop {
            let mut c = Command::new(&exe);
            c.args(args.iter().filter(|a| *a != "--recovered"));
            c.arg("--no-guard");
            if again {
                c.arg("--recovered");
            }
            if let Ok(place) = &place {
                c.current_dir(place);
            }
            let Ok(mut child) = c.spawn() else { return };
            CHILD.store(child.id() as i32, Ordering::Relaxed);
            // Only now, because the app would start with the same settings.
            for signal in [libc::SIGTERM, libc::SIGINT, libc::SIGHUP, libc::SIGQUIT] {
                let pass = pass as extern "C" fn(libc::c_int);
                // SAFETY: `pass` only reads an atomic number and calls `kill`,
                // which are both allowed in a handler.
                unsafe { libc::signal(signal, pass as libc::sighandler_t) };
            }
            let status = child.wait();
            CHILD.store(0, Ordering::Relaxed);
            let status = status.unwrap_or_default();
            if !again {
                startup::use_settings_folder()
            }
            let crash = crashed(status);
            if status.success()
                && let Some(settings) = settings()
            {
                open_log();
                if !access::Session::load().viewer {
                    release::carry_out(&settings, &exe);
                    if wanted() {
                        launch(&exe, args.iter().cloned(), place.as_deref().ok(), false);
                    }
                }
            }
            if crash {
                open_log();
                if let Some(settings) = settings()
                    && release::trial::crashed(&settings, &exe)
                {
                    launch(&exe, args.iter().cloned(), place.as_deref().ok(), false);
                }
            }
            if !crash || !go_on(&ending(status)) {
                std::process::exit(status.code().unwrap_or(0))
            }
            again = true;
            // Give the sound device and the display time to notice.
            std::thread::sleep(Duration::from_secs(1))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_crashes_start_it_again() {
        // Closed, ended by Task Manager, ended by a script, stopped with Ctrl+C.
        for code in [0, 1, 0xFFFF_FFFF, 0xC000_013A, 0x4001_0004] {
            assert!(!crashed(code), "{code:x}");
        }
        // Panic, access violation, aborted, out of stack.
        for code in [101, 0xC000_0005, 0xC000_0409, 0xC000_00FD] {
            assert!(crashed(code), "{code:x}");
        }
    }

    #[cfg(not(windows))]
    #[test]
    fn tells_a_crash_from_an_end() {
        let ends = |script: &str| {
            let mut c = std::process::Command::new("sh");
            parent::crashed(c.args(["-c", script]).status().unwrap())
        };
        for script in ["exit 0", "exit 1", "kill -TERM $$", "kill -KILL $$"] {
            assert!(!ends(script), "{script}")
        }
        for script in ["exit 101", "kill -SEGV $$", "kill -ABRT $$"] {
            assert!(ends(script), "{script}")
        }
    }

    #[test]
    fn tells_how_it_ended() {
        assert_eq!(story(101), "Margo stopped because of a mistake in its code");
        assert_eq!(
            story(0xC000_0005),
            "Margo stopped: it used memory that is not its own"
        );
        assert_eq!(story(0xC000_00FD), "Margo stopped: out of stack");
        assert_eq!(story(0xC000_0409), "Margo stopped itself");
        assert_eq!(story(0xC000_001D), "Margo stopped");
    }

    #[cfg(not(windows))]
    #[test]
    fn tells_the_signal_that_ended_it() {
        let ends = |script: &str| {
            let mut c = std::process::Command::new("sh");
            parent::ending(c.args(["-c", script]).status().unwrap())
        };
        assert_eq!(
            ends("kill -SEGV $$"),
            "Margo stopped: it used memory that is not its own (signal 11)"
        );
        assert_eq!(ends("kill -ABRT $$"), "Margo stopped itself (signal 6)");
        assert_eq!(
            ends("exit 101"),
            "Margo stopped because of a mistake in its code (code 0x65)"
        );
    }

    #[test]
    fn pictures_and_checks_write_no_log() {
        let args = |a: &[&str]| aside(a.iter().map(std::ffi::OsString::from));
        for special in ["--snap", "--scene", "--output-preview", "--check-output"] {
            assert!(args(&[special]), "{special}");
        }
        // On Linux and macOS the app itself has `--no-guard`.
        for app in ["--no-guard", "--recovered", "--window-preview", "--hidden"] {
            assert!(!args(&[app]), "{app}");
        }
    }

    #[test]
    fn gives_up_after_three_crashes() {
        let mut times = Vec::new();
        for i in 0..3 {
            assert!(again(&mut times, 1000 + i))
        }
        assert!(!again(&mut times, 1010));
        assert!(again(&mut times, 1000 + SPAN + 5));
    }

    #[test]
    fn a_window_with_a_scene_runs_beside_the_app() {
        let args = |a: &[&str]| alone(a.iter().map(std::ffi::OsString::from));
        assert!(args(&[]) && args(&["--recovered"]));
        assert_eq!(args(&["--window-preview", "main"]), !cfg!(debug_assertions));
    }

    #[test]
    fn previews_are_not_guarded() {
        let args = |a: &[&str]| plain(a.iter().map(std::ffi::OsString::from));
        assert!(args(&[]) && args(&["--hidden"]) && args(&["--recovered"]));
        assert!(!args(&["--guard", "4"]) && !args(&["--check-output"]) && !args(&["--snap", "x"]));
    }
}
