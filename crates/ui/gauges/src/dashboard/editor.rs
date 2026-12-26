//! The settings of a widget.
use super::*;

pub fn editor(s: &Deck, w: f32, k: &Kit, layer: &mut Vec<El>) -> El {
    let r = s.region;
    let mut rows = Vec::new();
    match r {
        0 | 1 => {
            let item = s.layouts[s.page][s.edit.selected];
            let mask = devices::sensor_mask(item.mode);
            let count = mask.count_ones() as usize;
            if let Some(slot) = s.edit.thresholds.slot {
                return thresholds::panel(s, w, k, slot);
            }
            let (keys, flags, rules) = devices::readings(s, item.id, r);
            let sensors = devices::catalogue(s);
            let slots = || (0..devices::MAX_SENSORS).filter(|j| mask & (1 << j) != 0);
            // The one that was open may be gone.
            let open = slots().find(|j| *j == s.edit.sensor).or(slots().next());
            let open = open.filter(|_| !s.edit.folded);
            for (position, j) in slots().enumerate() {
                let bit = 1 << j;
                let name = ["Sensor 1", "Sensor 2", "Sensor 3", "Sensor 4"][position];
                let here = open == Some(j);
                let sensor = sensors.iter().find(|m| m.key == keys[j]);
                let mut fold = col().w_full().child(sensor_head(s, sensor, j, here));
                if here {
                    let (select, _) = sensor_picker(
                        s,
                        k,
                        layer,
                        &sensors,
                        j,
                        name,
                        &keys[j],
                        w,
                        w,
                        move |s, id| devices::change(s, r, j, Some(id), None),
                    );
                    let line = |title: &str, control: El| {
                        row()
                            .w_full()
                            .min_h(36.)
                            .center_y()
                            .justify_between()
                            .gap(10.)
                            .child(body(title).shrink().min_w(0.).wrap())
                            .child(control)
                    };
                    let shown = controls::segments(
                        &[t!("sensors-gauge"), t!("sensors-value")],
                        Some(usize::from(flags & bit != 0)),
                    )
                    .width(Some(180.))
                    .on_pick(move |s: &mut Deck, i: usize, _: &mut rune::Tx| {
                        devices::change(s, r, j, None, Some(i));
                        save(s)
                    })
                    .build(k)
                    .clickable()
                    .key(name);
                    let field = devices::label_field(s, k, j, name, &keys[j], false);
                    let less = (count > 1).then(|| {
                        row().w_full().justify_end().child(
                            remove(t!("sensors-remove-one"))
                                .key(format!("sensor-remove-{j}"))
                                .on_press(move |s: &mut Deck| {
                                    layout::sensor_count_change(s, Some(j))
                                }),
                        )
                    });
                    fold = fold.child(
                        col()
                            .w_full()
                            .gap(10.)
                            .pb(12.)
                            .child(el().w_full().key(format!("sensor-field-{j}")).child(select))
                            .child(line(t!("common-name"), el().w(180.).child(field)))
                            .child(line(t!("sensors-shown-as"), shown))
                            .child(line(
                                t!("sensors-color-at"),
                                thresholds::button(k, &rules, j, &keys[j]),
                            ))
                            .children(less),
                    )
                }
                rows.push(fold)
            }
            let hint = if s.edit.sensor_blocked {
                t!("sensors-free-area", width = 4 * (count + 1))
            } else if count == devices::MAX_SENSORS {
                t!("sensors-full", count = count, max = devices::MAX_SENSORS)
            } else {
                t!("sensors-grows", count = count, max = devices::MAX_SENSORS)
            };
            let mut more = col().w_full().gap(10.).py(14.);
            if count < devices::MAX_SENSORS {
                more = more.child(
                    controls::button(t!("sensors-add"))
                        .leading(icons::symbol("plus", 15., ui(0.95)))
                        .control_size(rune_kit::ControlSize::Large)
                        .on_press(|s: &mut Deck| layout::sensor_count_change(s, None))
                        .build(k)
                        .clickable()
                        .w_full()
                        .key("sensor-add"),
                )
            }
            rows.push(more.child(muted(hint).w_full().wrap()));
            rows.push(updates::setting_row(s, k, layer));
            return group(w, rows);
        }
        3 => {
            rows.push(layout::variant(s, k));
            rows.push(setting(
                t!("weather-city"),
                t!("weather-city-shared"),
                lookup::menu(s, k, layer, w, None),
            ));
            rows.push(setting(
                t!("common-temperature"),
                t!("weather-source"),
                controls::choice(
                    k,
                    "units",
                    &[t!("weather-celsius"), t!("weather-fahrenheit")],
                    s.options.fahrenheit.into(),
                    |s, i| s.options.fahrenheit = i == 1,
                ),
            ));
        }
        _ => {
            let mode = s.layouts[s.page][s.edit.selected].mode;
            rows.push(layout::audio_view(s, k));
            let sizes: [(_, _, _, fn(&mut options::Options) -> &mut u8); 2] = [
                (2, t!("mixer-size-devices"), "device-size", |o| {
                    &mut o.device_size
                }),
                (1, t!("mixer-size-apps"), "app-size", |o| &mut o.app_size),
            ];
            for (hidden, name, key, size) in sizes {
                if mode == hidden {
                    continue;
                }
                rows.push(setting(
                    name,
                    "",
                    controls::choice(
                        k,
                        key,
                        &[
                            t!("common-small"),
                            t!("weather-size-medium"),
                            t!("common-large"),
                        ],
                        usize::from(*size(&mut s.options.clone())),
                        move |s, i| {
                            *size(&mut s.options) = i as u8;
                            s.mixer = 0;
                        },
                    ),
                ));
            }
            if mode != 1 {
                rows.push(setting(
                    t!("mixer-navigation"),
                    "",
                    controls::choice(
                        k,
                        "mixer-mode",
                        &[t!("mixer-scroll"), t!("mixer-buttons")],
                        usize::from(!s.options.scroll),
                        |s, i| {
                            s.options.scroll = i == 0;
                            s.mixer = 0;
                        },
                    ),
                ));
            }
            rows.push(setting(
                t!("mixer-audio-devices"),
                "",
                controls::button(t!("mixer-open-settings"))
                    .on_press(|_: &mut Deck| {
                        platform::sound_settings();
                    })
                    .build(k)
                    .clickable(),
            ));
        }
    }

    group(w, rows)
}

/// The line of a sensor: its name, what it reads now, and an arrow. A press opens it.
fn sensor_head(s: &Deck, sensor: Option<&devices::Sensor>, j: usize, open: bool) -> El {
    let own = s.edit.labels[j].text.trim();
    let title = match sensor {
        _ if !own.is_empty() => own,
        Some(m) => m.name.rsplit_once(" · ").map_or(m.name.as_str(), |v| v.1),
        None => t!("common-unavailable"),
    };
    let now = sensor.map_or_else(|| t!("common-unavailable").into(), |m| m.display());
    let turn = if open { std::f32::consts::PI } else { 0. };
    row()
        .w_full()
        .min_h(50.)
        .py(6.)
        .center_y()
        .gap(8.)
        .key(format!("sensor-{j}"))
        .role("button")
        .label(title.to_owned())
        .expanded(open)
        .focusable(true)
        .clickable()
        .child(
            body(title)
                .font(rune::TextStyle::new(13.5, 600.))
                .grow(1.)
                .min_w(0.)
                .wrap(),
        )
        .child(muted(now))
        .child(
            el().size(15., 15.)
                .center()
                .rotate(turn)
                .child(icons::symbol("disclosure", 15., ui(0.76))),
        )
        .on_press(move |s: &mut Deck| {
            for menu in &mut s.sensors {
                menu.close()
            }
            s.edit.folded = open;
            s.edit.sensor = j
        })
}

/// A button that takes something away. It is only text.
fn remove(name: &str) -> El {
    el().h(32.)
        .px(8.)
        .mr(-8.)
        .center()
        .radius(9.)
        .role("button")
        .label(name.to_owned())
        .focusable(true)
        .clickable()
        .hover(controls::mark().alpha(0.08))
        .press(controls::mark().alpha(0.16))
        .child(label(name, 13., oklcha(0.76, 0.13, 25., 1.)))
}
