//! Presses keys, moves the pointer and controls music for the user, on every system.
//! Only a deliberate touch on the display leads here.
pub use system::click;
pub use system::key;
pub use system::letter;
pub use system::media;
pub use system::move_by;

/// A key that is not a letter.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Key {
    Space,
    Delete,
    /// Shows what the system has to tell.
    Notifications,
}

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
    use crate::platform::{done, has};

    /// Programs of Wayland itself do not listen to xdotool. ydotool reaches them, if the
    /// user has set it up.
    fn deep() -> bool {
        static DEEP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *DEEP.get_or_init(|| std::env::var_os("WAYLAND_DISPLAY").is_some() && has("ydotool"))
    }

    pub(super) fn act(job: Job) {
        let text = |n: i32| n.to_string();
        match job {
            Job::Move(x, y) if deep() => {
                done("ydotool", &["mousemove", "-x", &text(x), "-y", &text(y)])
            }
            // The two dashes keep a movement to the left from being taken as an option.
            Job::Move(x, y) => done("xdotool", &["mousemove_relative", "--", &text(x), &text(y)]),
            Job::Click(right) if deep() => {
                done("ydotool", &["click", if right { "0xC1" } else { "0xC0" }])
            }
            Job::Click(right) => done("xdotool", &["click", if right { "3" } else { "1" }]),
            Job::Letter(c) if deep() => done("ydotool", &["type", "--", &c.to_string()]),
            Job::Letter(c) => done("xdotool", &["type", "--", &c.to_string()]),
            Job::Key(Key::Space) if deep() => done("ydotool", &["key", "57:1", "57:0"]),
            Job::Key(Key::Delete) if deep() => done("ydotool", &["key", "14:1", "14:0"]),
            Job::Key(key) => done(
                "xdotool",
                &[
                    "key",
                    match key {
                        Key::Space => "space",
                        Key::Delete => "BackSpace",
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
                    LOUDER => sound("set-sink-volume", "+5%"),
                    NEXT => done("playerctl", &["next"]),
                    PREVIOUS => done("playerctl", &["previous"]),
                    STOP => done("playerctl", &["stop"]),
                    _ => done("playerctl", &["play-pause"]),
                }
            }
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

    pub(super) fn act(job: Job) {
        match job {
            Job::Move(x, y) => {
                let at = place();
                let to = Point {
                    x: at.x + f64::from(x),
                    y: at.y + f64::from(y),
                };
                mouse(5, to, 0)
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
                    let mut script = String::new();
                    for app in ["Spotify", "Music"] {
                        script += &format!(
                            "if application \"{app}\" is running then\ntell application \"{app}\" to {order}\nreturn\nend if\n"
                        )
                    }
                    sound(&script)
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
        ] {
            join(&mut jobs, job)
        }
        assert_eq!(jobs, [Job::Move(2, 5), Job::Click(false), Job::Move(2, 2)]);
    }
}
