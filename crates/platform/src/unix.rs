//! What Windows offers through its own functions, for Linux and macOS: volume, batteries,
//! the clipboard, the alarm sound and the time since the last input.
#[cfg(target_os = "macos")]
use crate::platform::done;
#[cfg(target_os = "linux")]
use crate::platform::{has, wayland};
use crate::platform::{helper, output};
#[cfg(target_os = "linux")]
use crate::t;
use std::{
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

pub fn platform_ok(program: &str, args: &[&str]) -> bool {
    let done = std::process::Command::new(program).args(args).output();
    done.is_ok_and(|o| o.status.success())
}

// ---- Battery ----

/// Whether the computer is plugged in, its charge in percent and the seconds left, in the
/// way Windows tells them.
pub fn power() -> Option<(u8, u8, u32)> {
    #[cfg(target_os = "linux")]
    return batteries("/sys/class/power_supply").0;
    #[cfg(target_os = "macos")]
    charge(&output("pmset", &["-g", "batt"]))
}

/// Wireless devices that tell their charge, by name.
pub fn devices() -> Vec<(String, u8)> {
    #[cfg(target_os = "linux")]
    return batteries("/sys/class/power_supply").1;
    #[cfg(target_os = "macos")]
    bluetooth(&output(
        "system_profiler",
        &["SPBluetoothDataType", "-json"],
    ))
}

#[cfg(target_os = "linux")]
pub type Batteries = (Option<(u8, u8, u32)>, Vec<(String, u8)>);

#[cfg(target_os = "linux")]
pub fn batteries(root: &str) -> Batteries {
    let mut plugged = None;
    let mut own: Option<(f32, f32, f32)> = None;
    let mut others = Vec::new();
    let mut resting = false;
    for entry in std::fs::read_dir(root).into_iter().flatten().flatten() {
        let read = |name: &str| {
            let text = std::fs::read_to_string(entry.path().join(name)).ok()?;
            Some(text.trim().to_owned())
        };
        let number = |name: &str| read(name)?.parse::<f32>().ok();
        if read("type").as_deref() != Some("Battery") {
            if let Some(on) = number("online") {
                plugged = Some(plugged.unwrap_or(false) || on > 0.)
            }
            continue;
        }
        let level = number("capacity").or_else(|| {
            // Some devices only say a word.
            let rough = match read("capacity_level")?.as_str() {
                "Full" => 100.,
                "High" => 80.,
                "Normal" => 55.,
                "Low" => 20.,
                "Critical" => 5.,
                _ => return None,
            };
            Some(rough)
        });
        let Some(level) = level else { continue };
        if read("scope").as_deref() == Some("Device") {
            let name = read("model_name").unwrap_or_else(|| t!("battery-wireless-device").into());
            others.push((name, level.clamp(0., 100.) as u8));
            continue;
        }
        resting |= read("status").is_some_and(|s| s != "Discharging");
        let left = number("energy_now").or_else(|| number("charge_now"));
        let rate = number("power_now").or_else(|| number("current_now"));
        let (sum, energy, flow) = own.unwrap_or_default();
        // Two batteries of one laptop empty as one.
        let sum = if own.is_some() {
            f32::midpoint(sum, level)
        } else {
            level
        };
        own = Some((
            sum,
            energy + left.unwrap_or(0.),
            flow + rate.unwrap_or(0.).abs(),
        ));
    }
    others.sort();
    let state = own.map(|(level, energy, flow)| {
        let plugged = plugged.unwrap_or(resting);
        let left = if plugged || flow <= 0. {
            u32::MAX
        } else {
            (energy / flow * 3600.) as u32
        };
        (plugged as u8, level.clamp(0., 100.) as u8, left)
    });
    (state, others)
}

/// `-InternalBattery-0 (id=1)    85%; discharging; 4:12 remaining present: true`
#[cfg(any(target_os = "macos", test))]
pub fn charge(text: &str) -> Option<(u8, u8, u32)> {
    let line = text.lines().find(|l| l.contains("InternalBattery"))?;
    let level = line.split_once('%')?.0.rsplit(['\t', ' ']).next()?;
    let left = line.split("; ").nth(2).and_then(|t| {
        let (hours, minutes) = t.split_once(' ')?.0.split_once(':')?;
        Some(hours.parse::<u32>().ok()? * 3600 + minutes.parse::<u32>().ok()? * 60)
    });
    let plugged = text.contains("'AC Power'");
    let left = left.filter(|l| *l > 0 && !plugged).unwrap_or(u32::MAX);
    Some((plugged as u8, level.parse().ok()?, left))
}

#[cfg(any(target_os = "macos", test))]
pub fn bluetooth(json: &str) -> Vec<(String, u8)> {
    let all: serde_json::Value = serde_json::from_str(json).unwrap_or_default();
    let mut list = Vec::new();
    let connected = &all["SPBluetoothDataType"][0]["device_connected"];
    for device in connected.as_array().into_iter().flatten() {
        for (name, facts) in device.as_object().into_iter().flatten() {
            // Earphones have one battery on each side. The weaker one ends the music.
            let level = ["Main", "Left", "Right"].iter().filter_map(|part| {
                let text = facts[format!("device_batteryLevel{part}")].as_str()?;
                text.trim_end_matches('%').trim().parse::<u8>().ok()
            });
            if let Some(level) = level.min() {
                list.push((name.clone(), level.min(100)))
            }
        }
    }
    list.sort();
    list
}

// ---- Clipboard ----

#[cfg(target_os = "linux")]
pub fn board() -> Option<&'static str> {
    static TOOL: std::sync::OnceLock<Option<&str>> = std::sync::OnceLock::new();
    *TOOL.get_or_init(|| {
        let x = std::env::var_os("DISPLAY").is_some();
        // Not xsel: it cannot tell when a password manager asks to forget a text.
        // xclip comes first, because wl-paste has to take the focus on some desktops.
        if x && has("xclip") {
            Some("xclip")
        } else {
            has("wl-paste").then_some("wl-paste")
        }
    })
}

/// The text on the clipboard now.
pub fn copied() -> Option<String> {
    #[cfg(target_os = "macos")]
    return Some(output("pbpaste", &[]));
    #[cfg(target_os = "linux")]
    Some(match board()? {
        "xclip" => output("xclip", &["-selection", "clipboard", "-o"]),
        _ => output("wl-paste", &["--no-newline", "--type", "text"]),
    })
}

/// Whether a password manager asked not to remember it.
pub fn secret() -> bool {
    #[cfg(target_os = "macos")]
    let kinds = output(
        "osascript",
        &[
            "-l",
            "JavaScript",
            "-e",
            "ObjC.import('AppKit'); ObjC.deepUnwrap($.NSPasteboard.generalPasteboard.types).join(' ')",
        ],
    );
    #[cfg(target_os = "linux")]
    let kinds = match board() {
        Some("xclip") => output("xclip", &["-selection", "clipboard", "-o", "-t", "TARGETS"]),
        Some("wl-paste") => output("wl-paste", &["--list-types"]),
        _ => String::new(),
    };
    hidden(&kinds)
}

/// Without any kinds nobody knows, so it stays private.
pub fn hidden(kinds: &str) -> bool {
    let unknown = kinds.trim().is_empty();
    let secret = [
        "x-kde-passwordManagerHint",
        "org.nspasteboard.ConcealedType",
        "org.nspasteboard.TransientType",
    ]
    .iter()
    .any(|k| kinds.contains(k));
    unknown || secret
}

pub fn copy(text: &str) -> bool {
    use std::{io::Write, process::Stdio};

    #[cfg(target_os = "macos")]
    let (tool, args): (_, &[&str]) = ("pbcopy", &[]);
    #[cfg(target_os = "linux")]
    let (tool, args): (_, &[&str]) = match board() {
        Some("xclip") => ("xclip", &["-selection", "clipboard", "-i"]),
        Some(_) => ("wl-copy", &[]),
        None => return false,
    };
    let started = helper(tool)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    let Ok(mut child) = started else { return false };
    let sent = child
        .stdin
        .take()
        .is_some_and(|mut to| to.write_all(text.as_bytes()).is_ok());
    child.wait().is_ok_and(|s| s.success()) && sent
}

// ---- Alarm ----

pub static RINGS: AtomicBool = AtomicBool::new(false);

/// Plays the alarm of the system until it is turned off.
pub fn ring(on: bool) {
    static PLAYER: Mutex<bool> = Mutex::new(false);
    RINGS.store(on, Ordering::Relaxed);
    let mut playing = PLAYER.lock().unwrap();
    if !on || *playing {
        return;
    }
    *playing = true;
    std::thread::spawn(|| {
        loop {
            {
                let mut playing = PLAYER.lock().unwrap();
                if !RINGS.load(Ordering::Relaxed) {
                    *playing = false;
                    return;
                }
            }
            alarm();
            // Without any player this must not spin.
            std::thread::sleep(Duration::from_millis(400))
        }
    });
}

pub fn alarm() {
    #[cfg(target_os = "macos")]
    done("afplay", &["/System/Library/Sounds/Sosumi.aiff"]);
    #[cfg(target_os = "linux")]
    {
        let file = "/usr/share/sounds/freedesktop/stereo/alarm-clock-elapsed.oga";
        for (tool, args) in [
            ("pw-play", &[file][..]),
            ("paplay", &[file]),
            ("canberra-gtk-play", &["-i", "alarm-clock-elapsed"]),
        ] {
            if has(tool) && platform_ok(tool, args) {
                return;
            }
        }
    }
}

// ---- Time without input ----

/// Seconds since the last key, mouse or touch input anywhere.
pub fn idle() -> Option<Duration> {
    #[cfg(target_os = "macos")]
    {
        #[link(name = "ApplicationServices", kind = "framework")]
        unsafe extern "C" {
            fn CGEventSourceSecondsSinceLastEventType(state: i32, kind: u32) -> f64;
        }
        // Any kind of input, in the session of this user.
        // SAFETY: It takes numbers only.
        let seconds = unsafe { CGEventSourceSecondsSinceLastEventType(0, u32::MAX) };
        Some(Duration::from_secs_f64(seconds.clamp(0., 1e6)))
    }
    #[cfg(target_os = "linux")]
    {
        let ask = |to: &str, path: &str, method: &str| {
            let text = output(
                "gdbus",
                &[
                    "call",
                    "--session",
                    "--timeout",
                    "2",
                    "--dest",
                    to,
                    "--object-path",
                    path,
                    "--method",
                    method,
                ],
            );
            reply(&text)
        };
        // Both count milliseconds. On Wayland xprintidle misses what most programs are sent,
        // and the display would get dark while somebody works.
        ask(
            "org.gnome.Mutter.IdleMonitor",
            "/org/gnome/Mutter/IdleMonitor/Core",
            "org.gnome.Mutter.IdleMonitor.GetIdletime",
        )
        .or_else(|| {
            if wayland() {
                return None;
            }
            output("xprintidle", &[]).trim().parse().ok()
        })
        .map(Duration::from_millis)
    }
}

/// `(uint64 1234,)`
#[cfg(any(target_os = "linux", test))]
pub fn reply(text: &str) -> Option<u64> {
    let inside = text.trim().strip_prefix('(')?.split(',').next()?;
    inside.rsplit(' ').next()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn battery_of_a_mac() {
        let on = "Now drawing from 'Battery Power'\n -InternalBattery-0 (id=1)\t85%; discharging; 4:12 remaining present: true\n";
        assert_eq!(charge(on), Some((0, 85, 4 * 3600 + 12 * 60)));
        let off = "Now drawing from 'AC Power'\n -InternalBattery-0 (id=1)\t100%; charged; 0:00 remaining present: true\n";
        assert_eq!(charge(off), Some((1, 100, u32::MAX)));
        assert_eq!(charge("Now drawing from 'AC Power'\n"), None);
        let json = r#"{"SPBluetoothDataType":[{"device_connected":[{"Mouse":{"device_batteryLevelMain":"63%"}},{"Pods":{"device_batteryLevelLeft":"40%","device_batteryLevelRight":"35%"}},{"Keys":{}}]}]}"#;
        assert_eq!(
            bluetooth(json),
            [("Mouse".to_owned(), 63), ("Pods".to_owned(), 35)]
        );
    }

    #[test]
    fn passwords_and_replies() {
        assert!(hidden("text/plain\nx-kde-passwordManagerHint\n"));
        assert!(!hidden("text/plain"));
        // The kinds could not be read.
        assert!(hidden("") && hidden("\n"));
        assert_eq!(reply("(uint64 1234,)\n"), Some(1234));
        assert_eq!(reply(""), None);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn batteries_of_linux() {
        let root = std::env::temp_dir().join(format!("margo-power-{}", std::process::id()));
        let put = |name: &str, value: &str| {
            let path = root.join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, format!("{value}\n")).unwrap()
        };
        for (name, value) in [
            ("AC/type", "Mains"),
            ("AC/online", "0"),
            ("BAT0/type", "Battery"),
            ("BAT0/capacity", "64"),
            ("BAT0/status", "Discharging"),
            ("BAT0/energy_now", "30000000"),
            ("BAT0/power_now", "10000000"),
            ("hid/type", "Battery"),
            ("hid/scope", "Device"),
            ("hid/model_name", "Mouse"),
            ("hid/capacity_level", "Low"),
        ] {
            put(name, value)
        }
        let (own, others) = batteries(root.to_str().unwrap());
        assert_eq!(own, Some((0, 64, 10800)));
        assert_eq!(others, [("Mouse".to_owned(), 20)]);
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(batteries("/nowhere"), (None, Vec::new()));
    }
}
