pub use margo_look::devices::*;
pub use margo_sensors_hardware::devices::*;

use super::*;

/// Whether somebody can see a sensor, in the window or on the display. All screens count, so
/// that a chart has no hole when its screen opens.
pub fn seen(s: &Deck, window: bool) -> bool {
    window
        || s.scenes.sensors().next().is_some()
        || s.scenes
            .opened(|w| matches!(w, scenes::When::Sensor { .. }))
        || s.active
            && !s.strip.still()
            && s.layouts
                .iter()
                .flatten()
                .any(|r| kinds::reads_sensors(r.kind))
}

/// Lets the readers of the sensors work or rest.
pub fn wake(s: &Deck, window: bool) {
    use std::sync::atomic::Ordering::Relaxed;

    let sensors = seen(s, window);
    margo_sensors_hardware::SEEN.store(sensors, Relaxed);
    margo_sensors_hardware::MONITOR.store(sensors && monitored(s, window), Relaxed);
    let drives = || s.layouts.iter().flatten().any(|r| r.kind == kinds::DRIVES);
    let shown = s.active && !s.strip.still() && drives();
    margo_sensors_hardware::DRIVES.store(sensors || shown, Relaxed);
}

/// Whether something shows a sensor of Libre Hardware Monitor, or lets somebody choose one.
fn monitored(s: &Deck, window: bool) -> bool {
    let shows = |r: &layout::Widget| {
        matches!(r.kind, kinds::GAME | kinds::SENSOR_LIST | kinds::THERMAL)
            // Without a graphics card of their own these take one from there.
            || kinds::is_sensors(r.kind) && s.data.gpu_metrics.is_empty()
            || s.work.config(r.id).is_some_and(|(keys, _)| keys.contains("hw:"))
    };
    window
        || s.scenes.sensors().any(|key| key.starts_with("hw:"))
        || s.scenes
            .opened(|w| matches!(w, scenes::When::Sensor { .. }))
        || s.layouts.iter().flatten().any(shows)
}

pub fn catalogue(s: &Deck) -> Vec<Sensor> {
    let mut list = s.data.gpu_metrics.clone();
    list.extend_from_slice(&s.data.hardware);
    let cpu = s.sys.cpus().first().map_or("CPU", |c| c.brand().trim());
    let mut add = |key: String, name: String, short: String, value: f32, unit, max| {
        list.push(Sensor {
            key,
            name,
            short,
            value: Some(value),
            unit,
            max,
        })
    };
    add(
        "cpu".into(),
        t!("sensors-cpu-load-long", cpu = cpu),
        t!("sensors-cpu-load").into(),
        s.history[23],
        "%",
        100.,
    );
    add(
        "ram".into(),
        t!("sensors-memory-long").into(),
        t!("common-memory").into(),
        dashboard::reading(s, 2).unwrap_or(0.),
        "%",
        100.,
    );
    let memory = dashboard::memory(s);
    for (key, name, value) in [
        ("free", t!("sensors-memory-available"), memory.free),
        ("used", t!("sensors-memory-used"), memory.used),
        ("swap", t!("sensors-swap-used"), s.sys.used_swap()),
    ] {
        add(
            key.into(),
            name.into(),
            name.into(),
            value as f32 / 1e9,
            "GB",
            if key == "swap" {
                s.sys.total_swap()
            } else {
                memory.total
            } as f32
                / 1e9,
        )
    }
    for (i, &v) in s.activity.cores.iter().enumerate() {
        let label = t!("sensors-thread", number = i + 1);
        add(
            format!("thread-{i}"),
            format!("{cpu} · {label}"),
            label,
            v,
            "%",
            100.,
        )
    }
    for (path, free, total) in &s.data.drives {
        let name = t!("sensors-space-used", path = path);
        add(
            // Settings keep this name, so it is the same in every language.
            format!("{path} space used"),
            name.clone(),
            name,
            100. * (1. - *free as f32 / (*total).max(1) as f32),
            "%",
            100.,
        )
    }
    if let Some(rates) = s.data.rates {
        let names = [t!("common-download"), t!("common-upload")];
        for ((key, name), value) in ["Download", "Upload"].into_iter().zip(names).zip(rates) {
            add(
                key.into(),
                name.into(),
                name.into(),
                value as f32 / 1e3,
                "kB/s",
                0.,
            )
        }
    }
    if let Some((_, level, _)) = s.data.power
        && level <= 100
    {
        add(
            "battery".into(),
            t!("sensors-battery-long").into(),
            t!("common-battery").into(),
            level as f32,
            "%",
            100.,
        )
    }
    if let Some(weather) = &s.data.weather {
        add(
            "weather-temp".into(),
            t!("sensors-weather-temperature", city = s.data.city),
            t!("sensors-outdoor").into(),
            weather.temp as f32,
            "°C",
            0.,
        );
        add(
            "weather-wind".into(),
            t!("sensors-weather-wind", city = s.data.city),
            t!("common-wind").into(),
            weather.wind as f32,
            "km/h",
            0.,
        );
    }
    if let Some(air) = s.data.air {
        for ((key, name, unit), value) in [
            ("air-index", "AQI", "AQI"),
            ("air-pm25", "PM2.5", "µg/m³"),
            ("air-pm10", "PM10", "µg/m³"),
        ]
        .into_iter()
        .zip(air)
        {
            add(
                key.into(),
                t!("sensors-air", name = name),
                name.into(),
                value as f32,
                unit,
                0.,
            );
        }
    }
    for (prefix, key, name) in [
        ("Output:", "default-output", t!("common-volume")),
        ("Input:", "default-input", t!("sensors-microphone-level")),
    ] {
        if let Some(ch) = s.data.channels.iter().find(|ch| ch.id.starts_with(prefix)) {
            add(
                key.into(),
                format!("{} · {name}", ch.name),
                name.into(),
                ch.level * 100.,
                "%",
                100.,
            );
        }
    }
    list
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Settings {
    pub keys: [String; MAX_SENSORS],
    pub rules: Vec<thresholds::Rule>,
    /// Names of the user's own, empty where the name of the sensor is shown.
    #[serde(default)]
    pub labels: [String; MAX_SENSORS],
}

pub fn labels(s: &Deck, id: u64) -> [String; MAX_SENSORS] {
    s.work
        .config(id)
        .and_then(|(json, _)| serde_json::from_str::<Settings>(&json).ok())
        .map_or_default(|settings| settings.labels)
}

/// Fill the fields with the names of the widget that was selected.
pub fn load_labels(s: &mut Deck, item: layout::Widget) {
    let mut names = if kinds::is_sensors(item.kind) {
        labels(s, item.id)
    } else {
        charts::panel::labels(s, item)
    };
    s.edit.labels = std::array::from_fn(|j| rune::TextEdit::new(std::mem::take(&mut names[j])));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sensors_rest_while_nobody_sees_one() {
        let mut s = init();
        s.active = true;
        s.data.gpu_metrics = vec![Sensor {
            key: "gpu-load".into(),
            name: "GPU".into(),
            short: "GPU".into(),
            value: None,
            unit: "%",
            max: 100.,
        }];
        s.layouts[0] = vec![layout::Widget {
            kind: kinds::CLOCK,
            ..s.layouts[0][0]
        }];
        s.layouts.truncate(1);
        assert!(!seen(&s, false));
        assert!(seen(&s, true), "the window lists them all");
        for kind in [
            kinds::SENSORS,
            kinds::GAME,
            kinds::THERMAL,
            kinds::SENSOR_LIST,
        ] {
            s.layouts[0][0].kind = kind;
            assert!(seen(&s, false), "{kind}");
            assert_eq!(monitored(&s, false), kind != kinds::SENSORS, "{kind}");
        }
        s.layouts[0][0].kind = kinds::THREADS;
        assert!(seen(&s, false) && !monitored(&s, false));
        s.layouts[0][0].id = layout::fresh_id();
        let keys = r#"{"keys":["hw:/cpu/load/0"]}"#.to_owned();
        s.work.set(s.layouts[0][0].id, keys, 0);
        assert!(monitored(&s, false));
        // Nothing shows behind the clock of a dimmed display, or without a display.
        (s.strip.dim, s.strip.clock) = (true, true);
        assert!(!seen(&s, false));
        s.strip.dim = false;
        s.active = false;
        assert!(!seen(&s, false));
    }
}
