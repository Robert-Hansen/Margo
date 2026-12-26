pub use margo_ui_instruments::layout::*;

use super::*;

pub fn sensor_count_change(s: &mut Deck, remove: Option<usize>) {
    let i = s.edit.selected;
    let Some(mut item) = s.layouts[s.page]
        .get(i)
        .copied()
        .filter(|r| kinds::is_sensors(r.kind))
    else {
        return;
    };
    let mask = devices::sensor_mask(item.mode);
    item.mode = match remove {
        Some(j) if j < devices::MAX_SENSORS && mask.count_ones() > 1 && mask & (1 << j) != 0 => {
            mask & !(1 << j)
        }
        None if mask != devices::ALL_SENSORS => mask | (1 << mask.trailing_ones()),
        _ => return,
    };
    let old = devices::sensor_mask(s.layouts[s.page][i].mode);
    if !try_change_layout(s, i, item) {
        s.edit.sensor_blocked = true;
        return;
    }
    for menu in &mut s.sensors {
        menu.close()
    }
    if remove.is_none() {
        // The new one is there to be set up.
        s.edit.sensor = (item.mode & !old).trailing_zeros() as usize;
        s.edit.folded = false;
    }
    s.edit.sensor_blocked = false;
    s.edit.thresholds = Default::default();
    save(s);
}

pub fn change_layout(s: &mut Deck, i: usize, r: Widget) {
    if try_change_layout(s, i, r) {
        save(s)
    }
}

pub fn surface(s: &Deck, k: &Kit) -> El {
    let p = s.page;
    let i = s.edit.selected;
    setting(
        t!("style-background"),
        "",
        controls::choice(
            k,
            "widget-background",
            &[t!("prefs-surface-flat"), t!("prefs-surface-card")],
            s.layouts[p][i].style as usize,
            move |s, n| s.layouts[p][i].style = n as u8,
        ),
    )
}

pub fn audio_view(s: &Deck, k: &Kit) -> El {
    let p = s.page;
    let i = s.edit.selected;
    let r = s.layouts[p][i];
    setting(
        t!("mixer-view"),
        "",
        controls::choice_action(
            k,
            "audio-view",
            &[
                t!("mixer-all"),
                t!("mixer-devices-only"),
                t!("mixer-apps-only"),
            ],
            r.mode as usize,
            move |s, n| {
                change_layout(s, i, Widget { mode: n as u8, ..r });
                s.mixer = 0;
            },
        ),
    )
}

pub fn variant(s: &Deck, k: &Kit) -> El {
    let p = s.page;
    let i = s.edit.selected;
    let r = s.layouts[p][i];
    let (title, items): (&str, &[&str]) = match r.kind {
        kinds::PROCESSOR => (
            id!("charts-chart"),
            &[id!("charts-view-bars"), id!("charts-dots")],
        ),
        kinds::MEMORY => (
            id!("sensors-memory-usage"),
            &[id!("sensors-percent"), "GiB"],
        ),
        kinds::VOLUME => (
            id!("mixer-device"),
            &[id!("mixer-output"), id!("mixer-microphone")],
        ),
        kinds::MUSIC => (
            id!("editor-layout"),
            &[id!("editor-app-icon"), id!("music-player")],
        ),
        kinds::NOW_PLAYING => (
            id!("common-shortcut"),
            &["YouTube Music", "YouTube", id!("common-both")],
        ),
        kinds::TRANSPORT => (
            id!("media-caption"),
            &[id!("common-show"), id!("style-hide")],
        ),
        kinds::FOCUS => (
            id!("timers-focus-duration"),
            &[
                id!("common-minutes-short", 25),
                id!("common-minutes-short", 5),
                id!("common-minutes-short", 50),
            ],
        ),
        kinds::CALENDAR => (
            id!("calendar-view"),
            &[id!("common-week"), id!("common-month")],
        ),
        kinds::LAUNCH => (
            id!("common-shortcuts"),
            &[id!("mixer-all"), id!("folder-notes-files")],
        ),
        kinds::SYSTEM => (
            id!("widgets-processor"),
            &[id!("sensors-threads-title"), id!("sensors-cores-title")],
        ),
        kinds::WEATHER => (
            id!("weather-forecast"),
            &[id!("weather-overview"), id!("weather-hourly")],
        ),
        kinds::SENSOR_LIST => (
            id!("widgets-sensors"),
            &[id!("mixer-all"), "GPU", id!("sensors-cpu-ram")],
        ),
        kinds::CHRONOGRAPH => (
            id!("clock-precision"),
            &[id!("clock-tenths"), id!("clock-seconds")],
        ),
        kinds::COIN => (
            id!("dice-results"),
            &[id!("dice-heads-tails"), id!("dice-yes-no")],
        ),
        kinds::AIR => (
            id!("weather-particles-title"),
            &[id!("common-show"), id!("style-hide")],
        ),
        kinds::TOUCHPAD => (
            id!("media-pointer-speed"),
            &[
                id!("common-normal"),
                id!("prefs-animation-slow"),
                id!("prefs-animation-fast"),
            ],
        ),
        kinds::IMAGE => (id!("media-scaling"), &[id!("media-fit"), id!("media-fill")]),
        kinds::SLIDESHOW => (
            id!("media-slide-duration"),
            &[
                id!("common-seconds-medium", 10),
                id!("common-seconds-medium", 5),
                id!("common-seconds-medium", 30),
            ],
        ),
        kinds::NOTIFICATIONS => (
            id!("media-caption"),
            &[id!("common-show"), id!("style-hide")],
        ),
        kinds::DAYLIGHT => (
            id!("weather-highlight"),
            &[id!("weather-sunrise"), id!("weather-sunset")],
        ),
        kinds::WORLD_CLOCK => (
            id!("clock-time-zone"),
            &["UTC", id!("clock-new-delhi"), id!("clock-tokyo")],
        ),
        kinds::PROGRESS => (
            id!("clock-period"),
            &[id!("common-day"), id!("common-week"), id!("common-year")],
        ),
        kinds::COUNTDOWN => (
            id!("clock-count-to"),
            &[
                id!("clock-midnight"),
                id!("dates-monday"),
                id!("clock-new-year"),
            ],
        ),
        kinds::COUNTER => (id!("counters-step"), &["1", "5", "10"]),
        kinds::MUTE | kinds::SWITCH_AUDIO => (
            id!("mixer-device"),
            &[id!("mixer-microphone"), id!("mixer-output")],
        ),
        kinds::WIND => (
            id!("weather-wind-speed"),
            &[id!("weather-unit-kmh"), "mph", "m/s"],
        ),
        kinds::UPTIME => (
            id!("clock-time-format"),
            &[id!("clock-hours"), id!("clock-days"), id!("clock-minutes")],
        ),
        kinds::SCREEN_JUMP => (
            id!("screens-destination"),
            &[
                id!("common-next"),
                id!("common-previous"),
                id!("screens-first"),
            ],
        ),
        kinds::THREADS => (id!("charts-full-intensity"), &["100%", "50%", "25%"]),
        kinds::RESOURCES => (id!("charts-first-row"), &["CPU", "RAM", "GPU"]),
        kinds::ACTIVITY => (id!("charts-source"), &["CPU", "RAM", "GPU"]),
        kinds::TOP_THREADS => (
            id!("common-show"),
            &[
                id!("charts-top", 3),
                id!("charts-top", 4),
                id!("charts-top", 5),
            ],
        ),
        kinds::THREAD_SPREAD => (
            id!("charts-load-bands"),
            &[
                id!("charts-band-count", 4),
                id!("charts-band-count", 5),
                id!("charts-band-count", 10),
            ],
        ),
        kinds::LOAD_TIMELINE => (id!("charts-source"), &["CPU", "RAM", "GPU"]),
        kinds::LOAD_RANGE => (id!("charts-source"), &["CPU", "RAM", "GPU"]),
        kinds::LOAD_HISTOGRAM => (id!("charts-source"), &["CPU", "RAM", "GPU"]),
        kinds::LOAD_CORRELATION => (
            id!("charts-compare"),
            &["CPU / RAM", "CPU / GPU", "RAM / GPU"],
        ),
        kinds::MEMORY_SPLIT => (id!("charts-units"), &["GiB", "GB", id!("sensors-percent")]),
        kinds::TRAFFIC_SPLIT => (
            id!("charts-time-range"),
            &[
                id!("common-seconds-medium", 60),
                id!("common-seconds-medium", 30),
                id!("common-seconds-medium", 15),
            ],
        ),
        kinds::SPEED_PEAKS => (
            id!("charts-direction"),
            &[
                id!("common-download"),
                id!("common-upload"),
                id!("common-both"),
            ],
        ),
        kinds::THERMAL => (
            id!("common-display"),
            &[
                id!("charts-hot-c"),
                id!("charts-hot-f"),
                id!("charts-cool-c"),
            ],
        ),
        kinds::MIXER_LEVELS => (
            id!("common-show"),
            &[id!("mixer-apps"), id!("mixer-devices"), id!("mixer-all")],
        ),
        kinds::GPU_HEAT => (
            id!("charts-time-range"),
            &[
                id!("common-seconds-medium", 60),
                id!("common-seconds-medium", 30),
                id!("common-seconds-medium", 15),
            ],
        ),
        kinds::RESOURCE_TRENDS => (
            id!("charts-compare"),
            &["CPU / RAM", "CPU / GPU", "RAM / GPU"],
        ),
        kinds::TRAFFIC => (
            id!("charts-time-range"),
            &[
                id!("common-seconds-medium", 60),
                id!("common-seconds-medium", 30),
                id!("common-seconds-medium", 15),
            ],
        ),
        kinds::DRIVE_COMPARISON => (
            id!("charts-rank-by"),
            &[
                id!("charts-used-percent"),
                id!("charts-free-percent"),
                id!("charts-capacity"),
            ],
        ),
        kinds::TEMPERATURE => (id!("style-unit"), &["°C", "°F"]),
        kinds::WEEK => (
            id!("dates-start-on"),
            &[id!("dates-monday"), id!("dates-sunday"), id!("dates-today")],
        ),
        kinds::BINARY_CLOCK => (
            id!("common-display"),
            &[
                id!("clock-24-hour"),
                id!("clock-12-hour"),
                id!("clock-dots-only"),
            ],
        ),
        kinds::SCOREBOARD => (id!("counters-points"), &["+1", "+2", "+3"]),
        kinds::WATER if drinks::drink(r.mode) == drinks::WATER => {
            (id!("counters-glass-goal"), &["6", "8", "10"])
        }
        kinds::WATER => (id!("counters-glass-goal"), &["2", "4", "6"]),
        kinds::TEMPO => (id!("counters-intervals"), &["2", "4", "8"]),
        kinds::REST => (
            id!("timers-duration"),
            &[
                id!("common-seconds-medium", 30),
                id!("common-minutes-short", 1),
                id!("common-minutes-short", 2),
            ],
        ),

        kinds::NETWORK => (id!("charts-units"), &[id!("profiles-auto"), "MB/s", "Mb/s"]),
        kinds::BATTERY => (
            id!("battery-detail"),
            &[id!("sensors-power"), id!("battery-time-left")],
        ),
        _ => return el(),
    };
    let title = language::text(title);
    let items: Vec<_> = items.iter().map(|item| language::named(item)).collect();
    let items: Vec<_> = items.iter().map(String::as_str).collect();
    if matches!(r.kind, kinds::CALENDAR | kinds::WEATHER | kinds::MUSIC) {
        return setting(
            title,
            if r.kind == ytm::KIND {
                t!("music-widen")
            } else {
                ""
            },
            controls::choice_action(k, "variant", &items, r.mode as usize, move |s, n| {
                change_layout(s, i, Widget { mode: n as u8, ..r })
            }),
        );
    }
    setting(
        title,
        "",
        controls::choice(k, "variant", &items, (r.mode % 3) as usize, move |s, n| {
            let kept = if r.kind == kinds::WATER {
                r.mode - drinks::goal(r.mode)
            } else {
                0
            };
            s.layouts[p][i].mode = n as u8 + kept;
            if s.layouts[p][i].kind == kinds::IMAGE {
                s.edit.reposition = n == 1 && extras::selected_clip(s).is_some()
            }
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sensors_keep_legacy_pair_and_reject_blocked_growth() {
        let mut s = init();
        let mut old = rect(kinds::SENSOR_VALUES, 0, 0, 8, 4);
        old.id = fresh_id();
        s.work.set(old.id, r#"["ram","cpu"]"#.into(), 2);
        s.layouts[0] = vec![
            old,
            rect(kinds::IMAGE, 8, 0, 40, 12),
            rect(kinds::IMAGE, 0, 4, 8, 8),
        ];
        select(&mut s, 0);
        assert_eq!(devices::sensor_mask(old.mode), 3);
        let (keys, flags, _) = devices::readings(&s, old.id, 1);
        assert_eq!(&keys[..2], ["ram", "cpu"]);
        assert_eq!(flags, 2);
        let before = s.layouts.clone();
        sensor_count_change(&mut s, None);
        assert!(s.edit.sensor_blocked);
        assert_eq!(s.layouts, before);
        sensor_count_change(&mut s, Some(0));
        sensor_count_change(&mut s, Some(1));
        assert_eq!(s.layouts[0][0].mode, 2);
    }
}
