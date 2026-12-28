//! Presses keys, moves the pointer and controls music for the user, on every system.
//! Only a deliberate touch on the display leads here.
#[cfg(target_os = "macos")]
pub use system::ask;
pub use system::click;
pub use system::key;
pub use system::letter;
pub use system::media;
pub use system::move_by;
pub use system::scroll;
#[cfg(target_os = "linux")]
pub use system::shortcut;

/// A key that is not a letter.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Key {
    Space,
    Delete,
    Enter,
    /// Shows what the system has to tell.
    Notifications,
}

/// What keeps the touchpad and the keyboard from working, in words. None when nothing does.
pub fn missing() -> Option<&'static str> {
    if cfg!(any(test, feature = "testing")) {
        return None;
    }
    #[cfg(target_os = "linux")]
    return (!system::deep() && !crate::platform::has("xdotool")).then(|| {
        if crate::platform::wayland() {
            crate::t!("media-needs-ydotool")
        } else {
            crate::t!("media-needs-xdotool")
        }
    });
    #[cfg(target_os = "macos")]
    return (!crate::mac::trusted(false)).then(|| crate::t!("media-needs-permission"));
    #[cfg(windows)]
    None
}

/// Only macOS asks for a permission.
#[cfg(not(target_os = "macos"))]
pub fn ask() {}

/// Media keys by the numbers Windows gives them.
pub const MUTE: u8 = 173;
pub const QUIETER: u8 = 174;
pub const LOUDER: u8 = 175;
pub const NEXT: u8 = 176;
pub const PREVIOUS: u8 = 177;
pub const STOP: u8 = 178;
pub const PLAY: u8 = 179;

#[cfg(windows)]
pub mod system {
    use super::*;
    use windows::Win32::UI::Input::KeyboardAndMouse::*;

    fn send(events: &[INPUT]) {
        // SAFETY: Windows copies the records before this returns.
        unsafe {
            SendInput(events, size_of::<INPUT>() as i32);
        }
    }

    fn stroke(vk: u16, scan: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(vk),
                    wScan: scan,
                    dwFlags: flags,
                    ..Default::default()
                },
            },
        }
    }

    fn mouse(dx: i32, dy: i32, flags: MOUSE_EVENT_FLAGS) -> INPUT {
        INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT {
                    dx,
                    dy,
                    dwFlags: flags,
                    ..Default::default()
                },
            },
        }
    }

    const DOWN: KEYBD_EVENT_FLAGS = KEYBD_EVENT_FLAGS(0);

    pub fn key(key: Key) {
        let tap = |vk| [stroke(vk, 0, DOWN), stroke(vk, 0, KEYEVENTF_KEYUP)];
        match key {
            Key::Space => send(&tap(VK_SPACE.0)),
            Key::Delete => send(&tap(VK_BACK.0)),
            Key::Enter => send(&tap(VK_RETURN.0)),
            Key::Notifications => {
                let [down, up] = tap(u16::from(b'N'));
                send(&[
                    stroke(VK_LWIN.0, 0, DOWN),
                    down,
                    up,
                    stroke(VK_LWIN.0, 0, KEYEVENTF_KEYUP),
                ])
            }
        }
    }

    pub fn letter(letter: char) {
        let mut units = [0u16; 2];
        for &unit in letter.encode_utf16(&mut units).iter() {
            send(
                &[KEYEVENTF_UNICODE, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP]
                    .map(|flags| stroke(0, unit, flags)),
            )
        }
    }

    pub fn move_by(dx: i32, dy: i32) {
        send(&[mouse(dx, dy, MOUSEEVENTF_MOVE)])
    }

    /// Turns the wheel by so many notches, up when positive.
    pub fn scroll(notches: i32) {
        let mut turn = mouse(0, 0, MOUSEEVENTF_WHEEL);
        turn.Anonymous.mi.mouseData = (notches * 120).cast_unsigned();
        send(&[turn])
    }

    pub fn click(right: bool) {
        let (down, up) = if right {
            (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP)
        } else {
            (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP)
        };
        send(&[mouse(0, 0, down), mouse(0, 0, up)])
    }

    pub fn media(code: u8) {
        let flags = KEYEVENTF_EXTENDEDKEY;
        send(&[
            stroke(code.into(), 0, flags),
            stroke(code.into(), 0, flags | KEYEVENTF_KEYUP),
        ])
    }
}

/// Runs one job after the other away from the interface. Movements that wait are added up,
/// so the pointer never falls behind the finger.
#[cfg(not(windows))]
pub mod queue {
    use std::sync::{Condvar, Mutex, Once};

    #[derive(Clone, PartialEq, Debug)]
    pub enum Job {
        Move(i32, i32),
        /// Notches of the wheel, up when positive.
        Scroll(i32),
        Click(bool),
        Key(super::Key),
        Letter(char),
        Media(u8),
    }

    static WAITING: Mutex<Vec<Job>> = Mutex::new(Vec::new());
    static BELL: Condvar = Condvar::new();

    pub fn join(jobs: &mut Vec<Job>, job: Job) {
        if let (Some(Job::Move(x, y)), Job::Move(dx, dy)) = (jobs.last_mut(), &job) {
            *x += dx;
            *y += dy
        } else if let (Some(Job::Scroll(n)), Job::Scroll(more)) = (jobs.last_mut(), &job) {
            *n += more
        } else if jobs.len() < 64 {
            jobs.push(job)
        }
    }

    pub fn add(job: Job, act: fn(Job)) {
        static START: Once = Once::new();
        if cfg!(any(test, feature = "testing")) {
            return;
        }
        START.call_once(|| {
            std::thread::spawn(move || {
                loop {
                    let jobs = {
                        let mut jobs = WAITING.lock().unwrap();
                        while jobs.is_empty() {
                            jobs = BELL.wait(jobs).unwrap()
                        }
                        std::mem::take(&mut *jobs)
                    };
                    jobs.into_iter().for_each(act)
                }
            });
        });
        join(&mut WAITING.lock().unwrap(), job);
        BELL.notify_one()
    }
}

#[cfg(not(windows))]
pub mod shared {
    use super::queue::{Job, add};
    use super::system::act;

    pub fn key(key: super::Key) {
        add(Job::Key(key), act)
    }

    pub fn letter(letter: char) {
        add(Job::Letter(letter), act)
    }

    pub fn move_by(dx: i32, dy: i32) {
        add(Job::Move(dx, dy), act)
    }

    pub fn scroll(notches: i32) {
        add(Job::Scroll(notches), act)
    }

    pub fn click(right: bool) {
        add(Job::Click(right), act)
    }

    pub fn media(code: u8) {
        add(Job::Media(code), act)
    }
}

#[cfg(target_os = "linux")]
pub mod system {
    use super::queue::Job;
    pub use super::shared::*;
    use super::*;
    use crate::platform::{done, has, helper, output, wayland};
    use std::process::Command;

    /// Programs of Wayland itself do not listen to xdotool. ydotool reaches them, if the
    /// user has set it up. Before 1.0 it had other commands, and Debian and Ubuntu bring that.
    pub(super) fn deep() -> bool {
        static DEEP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *DEEP.get_or_init(|| {
            wayland() && has("ydotool") && new_enough(&output("ydotool", &["help"]))
        })
    }

    /// It does not tell its version, but only the new one lists this command.
    fn new_enough(help: &str) -> bool {
        help.lines().any(|l| l.trim() == "bakers")
    }

    /// The numbers that Linux has for the keys of a shortcut, first down and then up. They
    /// stand for places on a keyboard from the USA. `mods` and `key` are as Windows has them.
    fn codes(mods: u32, key: u32) -> Vec<String> {
        const ROWS: [(u32, &str); 4] = [
            (2, "1234567890"),
            (16, "QWERTYUIOP"),
            (30, "ASDFGHJKL"),
            (44, "ZXCVBNM"),
        ];
        let place = |c: char| ROWS.iter().find_map(|(at, r)| Some(at + r.find(c)? as u32));
        let last = match key {
            37..=40 => Some([105, 103, 106, 108][key as usize - 37]),
            _ => char::from_u32(key).and_then(place),
        };
        let held = [(2, 29), (1, 56), (4, 42)].into_iter();
        let keys = held.filter(|(bit, _)| mods & bit != 0).map(|(_, k)| k);
        let keys: Vec<u32> = keys.chain(last).collect();
        let down = keys.iter().map(|k| format!("{k}:1"));
        let up = keys.iter().rev().map(|k| format!("{k}:0"));
        down.chain(up).collect()
    }

    /// The command that presses a shortcut. `mods` and `key` are as Windows has them.
    pub fn shortcut(mods: u32, key: u32) -> Command {
        if deep() {
            let mut command = helper("ydotool");
            command.arg("key").args(codes(mods, key));
            return command;
        }
        let held = [(2, "ctrl"), (1, "alt"), (4, "shift")].into_iter();
        let keys = held.filter(|(bit, _)| mods & bit != 0).map(|(_, k)| k);
        let letter = char::from_u32(key).unwrap_or_default();
        let letter = letter.to_ascii_lowercase().to_string();
        let last = match key {
            37..=40 => ["Left", "Up", "Right", "Down"][key as usize - 37],
            _ => &letter,
        };
        let keys: Vec<&str> = keys.chain([last]).collect();
        let mut command = helper("xdotool");
        command.args(["key", &keys.join("+")]);
        command
    }

    /// How much louder it may get, from the answer of `pactl`. Above 100 % it would rattle.
    fn louder(volume: &str) -> u32 {
        let levels = volume
            .split_whitespace()
            .filter_map(|w| w.strip_suffix('%')?.parse::<u32>().ok());
        levels
            .max()
            .map_or(5, |now| 100_u32.saturating_sub(now).min(5))
    }

    pub(super) fn act(job: Job) {
        let text = |n: i32| n.to_string();
        match job {
            Job::Move(x, y) if deep() => {
                done("ydotool", &["mousemove", "-x", &text(x), "-y", &text(y)])
            }
            // The two dashes keep a movement to the left from being taken as an option.
            Job::Move(x, y) => done("xdotool", &["mousemove_relative", "--", &text(x), &text(y)]),
            Job::Scroll(n) if deep() => {
                done("ydotool", &["mousemove", "-w", "-x", "0", "-y", &text(n)])
            }
            // Buttons 4 and 5 are the wheel.
            Job::Scroll(n) => {
                let way = if n > 0 { "4" } else { "5" };
                let times = n.unsigned_abs().clamp(1, 20).to_string();
                done(
                    "xdotool",
                    &["click", "--repeat", &times, "--delay", "5", way],
                )
            }
            Job::Click(right) if deep() => {
                done("ydotool", &["click", if right { "0xC1" } else { "0xC0" }])
            }
            Job::Click(right) => done("xdotool", &["click", if right { "3" } else { "1" }]),
            Job::Letter(c) if deep() => done("ydotool", &["type", "--", &c.to_string()]),
            Job::Letter(c) => done("xdotool", &["type", "--", &c.to_string()]),
            Job::Key(Key::Space) if deep() => done("ydotool", &["key", "57:1", "57:0"]),
            Job::Key(Key::Delete) if deep() => done("ydotool", &["key", "14:1", "14:0"]),
            Job::Key(Key::Enter) if deep() => done("ydotool", &["key", "28:1", "28:0"]),
            Job::Key(key) => done(
                "xdotool",
                &[
                    "key",
                    match key {
                        Key::Space => "space",
                        Key::Delete => "BackSpace",
                        Key::Enter => "Return",
                        // The shortcut of GNOME for its list of notifications.
                        Key::Notifications => "super+v",
                    },
                ],
            ),
            Job::Media(code) => {
                let sound = |what: &str, value: &str| {
                    done("pactl", &[what, "@DEFAULT_SINK@", value]);
                };
                match code {
                    MUTE => sound("set-sink-mute", "toggle"),
                    QUIETER => sound("set-sink-volume", "-5%"),
                    LOUDER => {
                        let now = output("pactl", &["get-sink-volume", "@DEFAULT_SINK@"]);
                        sound("set-sink-volume", &format!("+{}%", louder(&now)))
                    }
                    NEXT => done("playerctl", &["next"]),
                    PREVIOUS => done("playerctl", &["previous"]),
                    STOP => done("playerctl", &["stop"]),
                    _ => done("playerctl", &["play-pause"]),
                }
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn shortcuts_as_numbers() {
            // Ctrl, Shift and P.
            let keys = ["29:1", "42:1", "25:1", "25:0", "42:0", "29:0"];
            assert_eq!(codes(6, 'P'.into()), keys);
            assert_eq!(codes(1, 37), ["56:1", "105:1", "105:0", "56:0"]);
            assert_eq!(codes(2, '0'.into())[1], "11:1");
            // Every key that a shortcut may have.
            for key in (37..=40).chain(48..=57).chain(65..=90) {
                assert_eq!(codes(2, key).len(), 4, "{key}")
            }
        }

        #[test]
        fn old_ydotool_is_known() {
            let new = "Usage: ydotool <cmd> <args>\nAvailable commands:\n  click\n  bakers\n";
            assert!(new_enough(new));
            assert!(!new_enough("Available commands:\n  click\n  recorder\n"));
            assert!(!new_enough(""));
        }

        #[test]
        fn louder_stops_at_the_top() {
            let line = |n: u32| format!("Volume: front-left: 1 / {n}% / 0.00 dB, right: 1 / 40%");
            assert_eq!([50, 97, 100, 130].map(|n| louder(&line(n))), [5, 3, 0, 0]);
            assert_eq!(louder(""), 5);
        }
    }
}

#[cfg(target_os = "macos")]
pub mod system {
    use super::queue::Job;
    pub use super::shared::*;
    use super::*;
    use crate::platform::done;
    use std::ffi::c_void;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Point {
        x: f64,
        y: f64,
    }

    type Event = *mut c_void;
    #[link(name = "ApplicationServices", kind = "framework")]
    unsafe extern "C" {
        fn CGEventCreateMouseEvent(s: *const c_void, kind: u32, at: Point, button: u32) -> Event;

        fn CGEventCreateScrollWheelEvent(
            s: *const c_void,
            unit: u32,
            wheels: u32,
            by: i32,
            ...
        ) -> Event;
        fn CGEventCreateKeyboardEvent(s: *const c_void, key: u16, down: bool) -> Event;
        fn CGEventKeyboardSetUnicodeString(event: Event, length: usize, text: *const u16);
        fn CGEventSetFlags(event: Event, flags: u64);
        fn CGEventPost(tap: u32, event: Event);
    }
    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CFRelease(what: *const c_void);
    }

    /// Sends an event and frees it. macOS ignores it until the user allows Margo under
    /// Privacy & Security > Accessibility.
    fn post(event: Event, change: impl FnOnce(Event)) {
        if event.is_null() {
            return;
        }
        change(event);
        // SAFETY: The event is not null, belongs to us and is freed once, after it was
        // sent.
        unsafe {
            CGEventPost(0, event);
            CFRelease(event)
        }
    }

    fn place() -> Point {
        let (x, y) = crate::mac::exact_pointer().unwrap_or_default();
        Point { x, y }
    }

    fn mouse(kind: u32, at: Point, button: u32) {
        // SAFETY: It may have no source, and `post` checks the answer.
        let event = unsafe { CGEventCreateMouseEvent(std::ptr::null(), kind, at, button) };
        post(event, |_| {})
    }

    fn stroke(key: u16, change: impl Fn(Event)) {
        for down in [true, false] {
            // SAFETY: It may have no source, and `post` checks the answer.
            let event = unsafe { CGEventCreateKeyboardEvent(std::ptr::null(), key, down) };
            post(event, &change)
        }
    }

    /// Lets macOS ask for the permission, once and only when it is needed.
    pub fn ask() {
        static ASKED: std::sync::Once = std::sync::Once::new();
        ASKED.call_once(|| {
            crate::mac::trusted(true);
        })
    }

    pub(super) fn act(job: Job) {
        if !matches!(job, Job::Media(_)) {
            ask()
        }
        match job {
            Job::Move(x, y) => {
                let at = place();
                let to = Point {
                    x: at.x + f64::from(x),
                    y: at.y + f64::from(y),
                };
                mouse(5, to, 0)
            }
            Job::Scroll(n) => {
                // Counted in lines, three for a notch.
                // SAFETY: It may have no source, one wheel has one number, and `post` checks
                // the answer.
                let event = unsafe { CGEventCreateScrollWheelEvent(std::ptr::null(), 1, 1, n * 3) };
                post(event, |_| {})
            }
            Job::Click(right) => {
                let (at, right) = (place(), u32::from(right));
                mouse(1 + 2 * right, at, right);
                mouse(2 + 2 * right, at, right)
            }
            Job::Letter(c) => {
                let mut units = [0u16; 2];
                let text = c.encode_utf16(&mut units);
                // SAFETY: The event is alive, and `text` is as long as it says.
                stroke(0, |e| unsafe {
                    CGEventKeyboardSetUnicodeString(e, text.len(), text.as_ptr())
                })
            }
            Job::Key(Key::Space) => stroke(49, |_| {}),
            Job::Key(Key::Delete) => stroke(51, |_| {}),
            Job::Key(Key::Enter) => stroke(36, |_| {}),
            // The globe key and N.
            Job::Key(Key::Notifications) => {
                // SAFETY: The event is alive while `post` changes it.
                stroke(45, |e| unsafe { CGEventSetFlags(e, 0x80_0000) })
            }
            Job::Media(code) => {
                let sound = |change: &str| done("osascript", &["-e", change]);
                let step = |by: &str| {
                    sound(&format!(
                        "set volume output volume ((output volume of (get volume settings)) {by})"
                    ))
                };
                let player = |order: &str| {
                    // Only a player that is open already, so that nothing starts by itself.
                    // A script that names one that is not installed does not run at all.
                    let mut players = ["Spotify", "Music"].into_iter();
                    if let Some(app) = players.find(|app| crate::mac::runs(app)) {
                        sound(&format!("tell application \"{app}\" to {order}"))
                    }
                };
                match code {
                    MUTE => sound(
                        "set volume output muted (not (output muted of (get volume settings)))",
                    ),
                    QUIETER => step("- 6"),
                    LOUDER => step("+ 6"),
                    NEXT => player("next track"),
                    PREVIOUS => player("previous track"),
                    STOP => player("pause"),
                    _ => player("playpause"),
                }
            }
        }
    }
}

#[cfg(all(test, not(windows)))]
mod tests {
    use super::queue::{Job, join};

    #[test]
    fn movements_add_up() {
        let mut jobs = Vec::new();
        for job in [
            Job::Move(3, 1),
            Job::Move(-1, 4),
            Job::Click(false),
            Job::Move(2, 2),
            Job::Scroll(1),
            Job::Scroll(2),
        ] {
            join(&mut jobs, job)
        }
        let [moved, clicked] = [Job::Move(2, 5), Job::Click(false)];
        assert_eq!(jobs, [moved, clicked, Job::Move(2, 2), Job::Scroll(3)]);
    }
}
