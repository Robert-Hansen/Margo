//! What Windows offers through its own functions, for Linux and macOS: volume, batteries,
//! the clipboard, the alarm sound and the time since the last input.
pub use margo_platform::unix::devices;
pub use margo_platform::unix::*;

#[cfg(target_os = "linux")]
use crate::platform::has;
use crate::platform::output;
use crate::t;
use crate::telemetry::Change;
use crate::telemetry::Channel;
use crate::telemetry::Feed;
use crate::telemetry::tell;
#[cfg(target_os = "macos")]
use std::sync::Mutex;
use std::{sync::mpsc, time::Duration};

// ---- Sound ----

/// The volume of the devices and, on Linux, of each app.
pub fn sound(feed: Feed, orders: mpsc::Receiver<Change>) {
    #[cfg(target_os = "linux")]
    if !has("pactl") {
        let error = Some(t!("mixer-needs-pulseaudio"));
        tell(&mut None, error);
        let mut data = feed.lock().unwrap();
        data.audio_error = error;
        data.looked.sound = true;
        return;
    }
    // Every look starts a few small programs.
    let every = Duration::from_secs(if cfg!(target_os = "macos") { 8 } else { 3 });
    // Apart, as each look forgets what went wrong with an order.
    let (mut missing, mut refused) = (None, None);
    loop {
        let list = channels();
        let none = list.is_empty().then_some(t!("mixer-no-device"));
        tell(&mut missing, none);
        {
            let mut data = feed.lock().unwrap();
            data.audio_error = none;
            data.channels = list;
            data.looked.sound = true
        }
        let mut error = None;
        match orders.recv_timeout(every) {
            Ok(order) => {
                // A finger on a slider sends many. Only the last of each kind counts.
                let mut all = vec![order];
                while let Ok(next) = orders.try_recv() {
                    if let (Some(Change::Level(a, Some(_))), Change::Level(b, Some(_))) =
                        (all.last(), &next)
                        && a == b
                    {
                        all.pop();
                    }
                    all.push(next)
                }
                for order in &all {
                    if let Err(e) = change(&feed, order) {
                        error = Some(e)
                    }
                }
                tell(&mut refused, error)
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => return,
        }
        if error.is_some() {
            feed.lock().unwrap().audio_error = error;
            std::thread::sleep(Duration::from_secs(2))
        }
    }
}

#[cfg(target_os = "linux")]
pub fn channels() -> Vec<Channel> {
    let ask = |what: &[&str]| {
        let mut args = vec!["--format=json"];
        args.extend(what);
        serde_json::from_str(&output("pactl", &args)).unwrap_or_default()
    };
    mixer(
        &ask(&["info"]),
        &ask(&["list", "sinks"]),
        &ask(&["list", "sources"]),
        &ask(&["list", "sink-inputs"]),
    )
}

/// Turns the answers of `pactl` into rows: the default devices, then the apps.
#[cfg(any(target_os = "linux", test))]
pub fn mixer(
    info: &serde_json::Value,
    sinks: &serde_json::Value,
    sources: &serde_json::Value,
    apps: &serde_json::Value,
) -> Vec<Channel> {
    let level = |v: &serde_json::Value| {
        let first = v["volume"].as_object()?.values().next()?;
        let percent = first["value_percent"].as_str()?.trim_end_matches('%');
        Some((percent.trim().parse::<f32>().ok()? / 100.).clamp(0., 1.))
    };
    let mut rows = Vec::new();
    for (list, default, role) in [
        (sinks, "default_sink_name", "Output"),
        (sources, "default_source_name", "Input"),
    ] {
        let name = info[default].as_str().unwrap_or_default();
        // With no microphone, Linux offers to record what is played.
        if role == "Input" && name.ends_with(".monitor") {
            continue;
        }
        let device = list.as_array().into_iter().flatten();
        if let Some(d) = device.into_iter().find(|d| d["name"] == name)
            && let Some(level) = level(d)
        {
            rows.push(Channel {
                id: format!("{role}:{name}"),
                name: d["description"].as_str().unwrap_or(name).into(),
                level,
                muted: d["mute"].as_bool().unwrap_or(false),
            })
        }
    }
    for app in apps.as_array().into_iter().flatten() {
        let facts = &app["properties"];
        let name = [
            "application.name",
            "application.process.binary",
            "media.name",
        ]
        .iter()
        .find_map(|k| facts[*k].as_str().filter(|n| !n.is_empty()));
        if let (Some(id), Some(name), Some(level)) = (app["index"].as_u64(), name, level(app)) {
            rows.push(Channel {
                id: format!("app:{id}"),
                name: name.into(),
                level,
                muted: app["mute"].as_bool().unwrap_or(false),
            })
        }
    }
    rows
}

#[cfg(target_os = "linux")]
pub fn change(feed: &Feed, order: &Change) -> Result<(), &'static str> {
    match order {
        Change::Level(id, level) => {
            let (kind, target) = match id.split_once(':') {
                Some(("Output", _)) => ("sink", "@DEFAULT_SINK@"),
                Some(("Input", _)) => ("source", "@DEFAULT_SOURCE@"),
                Some(("app", n)) => ("sink-input", n),
                _ => return Err(t!("mixer-volume-unavailable")),
            };
            let (what, value) = match level {
                Some(v) => ("volume", format!("{:.0}%", v.clamp(0., 1.) * 100.)),
                None => ("mute", "toggle".into()),
            };
            let ok = platform_ok("pactl", &[&format!("set-{kind}-{what}"), target, &value]);
            ok.then_some(()).ok_or(t!("mixer-volume-unavailable"))
        }
        Change::Cycle { input, forward } => {
            let role = if *input { "Input:" } else { "Output:" };
            let now = {
                let data = feed.lock().unwrap();
                let row = data.channels.iter().find(|c| c.id.starts_with(role));
                row.map(|c| c.id[role.len()..].to_owned())
            };
            let kind = if *input { "source" } else { "sink" };
            let text = output("pactl", &["list", "short", &format!("{kind}s")]);
            let names: Vec<_> = text
                .lines()
                .filter_map(|l| l.split('\t').nth(1))
                .filter(|n| !*input || !n.ends_with(".monitor"))
                .collect();
            if names.len() < 2 {
                return Err(t!("mixer-only-one-device"));
            }
            let at = names.iter().position(|n| Some(*n) == now.as_deref());
            let step = if *forward { 1 } else { names.len() - 1 };
            let next = names[(at.unwrap_or(0) + step) % names.len()];
            let ok = platform_ok("pactl", &[&format!("set-default-{kind}"), next]);
            ok.then_some(()).ok_or(t!("mixer-switch-failed"))
        }
    }
}

#[cfg(target_os = "macos")]
pub fn channels() -> Vec<Channel> {
    let mut rows = settings(&output("osascript", &["-e", "get volume settings"]));
    for row in &mut rows {
        if let Some(name) = crate::mac::device_name(row.id.starts_with("Input:")) {
            row.name = name
        }
    }
    rows
}

/// `output volume:44, input volume:75, alert volume:100, output muted:false`
#[cfg(any(target_os = "macos", test))]
pub fn settings(text: &str) -> Vec<Channel> {
    let value = |name: &str| {
        let part = text.split(',').find_map(|p| p.trim().strip_prefix(name))?;
        Some(part.trim_start_matches(':').trim().to_owned())
    };
    let level = |name| Some(value(name)?.parse::<f32>().ok()? / 100.);
    let mut rows = Vec::new();
    // A display or a sound card with its own knob says "missing value".
    if let Some(v) = level("output volume") {
        rows.push(Channel {
            id: "Output:default".into(),
            name: t!("mixer-speakers").into(),
            level: v,
            muted: value("output muted").as_deref() == Some("true"),
        })
    }
    if let Some(v) = level("input volume") {
        rows.push(Channel {
            id: "Input:default".into(),
            name: t!("mixer-microphone").into(),
            level: v,
            muted: v == 0.,
        })
    }
    rows
}

#[cfg(target_os = "macos")]
pub fn change(_: &Feed, order: &Change) -> Result<(), &'static str> {
    /// The level of the microphone before it was muted.
    static BEFORE: Mutex<f32> = Mutex::new(0.75);
    let script = match order {
        Change::Cycle { input, forward } => return crate::mac::next_device(*input, *forward),
        Change::Level(id, level) if id.starts_with("Input:") => {
            let mut before = BEFORE.lock().unwrap();
            let level = level.unwrap_or_else(|| {
                let now = channels().into_iter().find(|c| c.id == *id);
                let now = now.map_or(0., |c| c.level);
                if now > 0. {
                    *before = now;
                    0.
                } else {
                    *before
                }
            });
            format!("set volume input volume {:.0}", level * 100.)
        }
        Change::Level(_, Some(level)) => format!("set volume output volume {:.0}", level * 100.),
        Change::Level(_, None) => {
            "set volume output muted (not (output muted of (get volume settings)))".into()
        }
    };
    let ok = platform_ok("osascript", &["-e", &script]);
    ok.then_some(()).ok_or(t!("mixer-volume-unavailable"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn rows_of_the_linux_mixer() {
        let volume = |p: &str| json!({"front-left": {"value": 1, "value_percent": p}});
        let rows = mixer(
            &json!({"default_sink_name": "b", "default_source_name": "b.monitor"}),
            &json!([
                {"name": "a", "description": "HDMI", "mute": false, "volume": volume("10%")},
                {"name": "b", "description": "Headphones", "mute": true, "volume": volume("45%")}
            ]),
            &json!([{"name": "b.monitor", "mute": false, "volume": volume("100%")}]),
            &json!([{"index": 7, "mute": false, "volume": volume("150%"),
                     "properties": {"application.name": "Firefox"}},
                    {"index": 8, "mute": false, "volume": {}, "properties": {}}]),
        );
        assert_eq!(rows.len(), 2);
        assert_eq!((rows[0].id.as_str(), rows[0].level), ("Output:b", 0.45));
        assert!(rows[0].muted && rows[0].name == "Headphones");
        assert_eq!((rows[1].id.as_str(), rows[1].level), ("app:7", 1.));
        assert!(mixer(&json!(null), &json!(null), &json!(null), &json!(null)).is_empty());
    }

    #[test]
    fn volume_of_a_mac() {
        let rows =
            settings("output volume:44, input volume:75, alert volume:100, output muted:true\n");
        assert_eq!((rows[0].level, rows[0].muted), (0.44, true));
        assert_eq!((rows[1].level, rows[1].muted), (0.75, false));
        assert_eq!(
            settings("output volume:missing value, input volume:3").len(),
            1
        );
    }
}
