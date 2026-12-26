pub use margo_ui_charts::thresholds::*;

use super::*;
use rune_kit::Hsv;

pub fn active<'a>(rules: &'a [Rule], slot: usize, sensor: &devices::Sensor) -> Option<&'a Rule> {
    active_value(rules, slot, &sensor.key, sensor.value)
}

pub fn count(rules: &[Rule], slot: usize, key: &str) -> usize {
    rules.iter().filter(|r| r.applies(slot, key)).count()
}

pub fn open(s: &mut Deck, slot: usize) {
    s.edit.thresholds = Editor {
        slot: Some(slot),
        rgb: [255, 168, 54],
        ..Default::default()
    };
}

pub fn button(k: &Kit, rules: &[Rule], slot: usize, key: &str) -> El {
    let title = match count(rules, slot, key) {
        0 => t!("sensors-thresholds").into(),
        n => t!("sensors-thresholds-count", n = n),
    };
    controls::action(k, &title, move |s| open(s, slot)).key(format!("thresholds-{slot}"))
}

pub fn source(s: &Deck, item: layout::Widget, slot: usize) -> (String, Vec<Rule>) {
    if kinds::is_sensors(item.kind) {
        let (keys, _, rules) = devices::readings(s, item.id, item.kind - kinds::SENSORS);
        (keys[slot].clone(), rules)
    } else {
        charts::panel::threshold_source(s, item, slot)
    }
}

pub fn modify(s: &mut Deck, remove: Option<usize>) {
    let state = &s.edit.thresholds;
    let Some(slot) = state.slot else { return };
    let item = s.layouts[s.page][s.edit.selected];
    let (key, mut rules) = source(s, item, slot);
    if let Some(i) = remove {
        if !rules.get(i).is_some_and(|r| r.applies(slot, &key)) {
            return;
        }
        rules.remove(i);
    } else {
        let Ok(value) = state.input.text.trim().replace(',', ".").parse::<f32>() else {
            s.edit.thresholds.error = t!("sensors-threshold-numeric");
            return;
        };
        if !value.is_finite() {
            s.edit.thresholds.error = t!("sensors-threshold-finite");
            return;
        }
        let rule = Rule {
            slot,
            key: key.clone(),
            below: state.below,
            value,
            rgb: state.rgb,
        };
        for (i, r) in rules.iter().enumerate() {
            if Some(i) == state.editing || !r.applies(slot, &key) {
                continue;
            }
            if r.value == value
                || (rule.below != r.below
                    && (rule.below && value > r.value || !rule.below && value < r.value))
            {
                s.edit.thresholds.error = t!("sensors-threshold-distinct");
                return;
            }
        }
        if let Some(i) = state.editing {
            rules[i] = rule
        } else {
            rules.push(rule)
        }
        rules.sort_by(|a, b| a.value.total_cmp(&b.value));
    }
    if kinds::is_sensors(item.kind) {
        let (keys, style, _) = devices::readings(s, item.id, item.kind - kinds::SENSORS);
        let id = devices::ensure(s);
        devices::store(s, id, keys, style, rules);
    } else {
        charts::panel::store_thresholds(s, item, rules);
    }
    open(s, slot);
    save(s)
}

pub fn panel(s: &Deck, w: f32, k: &Kit, slot: usize) -> El {
    let item = s.layouts[s.page][s.edit.selected];
    let (key, rules) = source(s, item, slot);
    let key = &key;
    let sensors = devices::catalogue(s);
    let sensor = sensors.iter().find(|m| &m.key == key);
    let unit = sensor.map_or("", |m| m.unit);
    let state = &s.edit.thresholds;
    let header = col().gap(12.).w(w).child(
        row().child(
            controls::action(
                k,
                if kinds::is_sensors(item.kind) {
                    t!("sensors-back")
                } else {
                    t!("charts-back")
                },
                |s| s.edit.thresholds = Default::default(),
            )
            .key("threshold-back"),
        ),
    );
    let reading = row()
        .w(w)
        .center_y()
        .gap(12.)
        .child(
            body(sensor.map_or(key.as_str(), |m| m.name.as_str()))
                .min_w(0.)
                .shrink()
                .wrap(),
        )
        .child(el().grow(1.))
        .child(body(
            sensor
                .map_or(
                    t!("common-unavailable").into(),
                    margo_ui_charts::devices::Sensor::display,
                )
                .as_str(),
        ));
    let header = header.child(reading);
    let direction = controls::choice_action(
        k,
        "threshold-direction",
        &[t!("sensors-above"), t!("sensors-below")],
        usize::from(state.below),
        |s, n| s.edit.thresholds.below = n == 1,
    );
    let input = controls::field(t!("sensors-threshold-value"), &state.input)
        .placeholder(t!("sensors-value"))
        .width(Some(98.))
        .on_edit(|s: &mut Deck| &mut s.edit.thresholds.input)
        .on_submit(|s: &mut Deck, _| modify(s, None))
        .build(k)
        .key("threshold-value");
    let swatch = |rgb| {
        el().size(20., 20.)
            .radius(10.)
            .fill(Hsv::from_srgb8(rgb).to_color())
            .border(1., ui(0.55))
    };
    let mut entry = row()
        .w(w)
        .center_y()
        .flex_wrap()
        .gap(9.)
        .child(direction)
        .child(input)
        .child(body(unit))
        .child(swatch(state.rgb))
        .child(
            controls::action(k, t!("sensors-color"), appearance::open_threshold)
                .key("threshold-color"),
        );
    if state.editing.is_some() {
        entry = entry.child(controls::action(k, t!("common-cancel"), move |s| {
            open(s, slot)
        }))
    }
    entry = entry.child(
        controls::action(
            k,
            if state.editing.is_some() {
                t!("common-save")
            } else {
                t!("sensors-threshold-add")
            },
            |s| modify(s, None),
        )
        .key("threshold-add"),
    );
    let mut panel = col().min_h(0.).gap(10.).child(header);
    let gauge = kinds::is_sensors(item.kind);
    let has_graphic = if gauge {
        devices::readings(s, item.id, item.kind - kinds::SENSORS).1 & (1 << slot) == 0
            && sensor.is_none_or(|m| m.max > 0.)
    } else {
        !charts::panel::value_only(s, item)
    };
    let mut settings = Vec::new();
    if has_graphic {
        let target = controls::choice(
            k,
            "threshold-target",
            &[
                t!("common-both"),
                if gauge {
                    t!("style-ring")
                } else {
                    t!("charts-chart")
                },
                t!("style-number"),
            ],
            item.look.targets[slot] as usize,
            move |s, n| {
                s.layouts[s.page][s.edit.selected].look.targets[slot] = Target::from_index(n);
            },
        );
        settings.push(setting(t!("sensors-threshold-colors"), "", target));
        let guides = controls::toggle(t!("sensors-show-thresholds"), item.look.show_guides(slot))
            .on_toggle(move |s: &mut Deck| {
                s.layouts[s.page][s.edit.selected].look.guides ^= 1 << slot;
                save(s);
            })
            .build(k)
            .clickable()
            .key("threshold-guides");
        settings.push(setting(t!("sensors-show-thresholds"), "", guides));
    }
    let arrows = controls::toggle(t!("sensors-show-arrows"), item.look.show_arrows(slot))
        .on_toggle(move |s: &mut Deck| {
            s.layouts[s.page][s.edit.selected].look.hidden_arrows ^= 1 << slot;
            save(s);
        })
        .build(k)
        .clickable()
        .key("threshold-arrows");
    settings.push(setting(t!("sensors-show-arrows"), "", arrows));
    panel = panel.child(group(w, settings)).child(entry);
    if !state.error.is_empty() {
        panel = panel.child(body(state.error))
    }
    let mut rows = Vec::new();
    for (i, rule) in rules
        .iter()
        .enumerate()
        .filter(|(_, r)| r.applies(slot, key))
    {
        let r = rule.clone();
        let title = format!(
            "{} {}{}",
            if r.below {
                t!("sensors-below")
            } else {
                t!("sensors-above")
            },
            r.value,
            unit
        );
        let actions = row()
            .center_y()
            .gap(10.)
            .child(swatch(r.rgb))
            .child(
                controls::action(k, t!("common-edit"), move |s| {
                    s.edit.thresholds = Editor {
                        slot: Some(slot),
                        editing: Some(i),
                        below: r.below,
                        input: rune::TextEdit::new(r.value.to_string()),
                        rgb: r.rgb,
                        error: "",
                    };
                })
                .key(format!("threshold-edit-{i}")),
            )
            .child(
                controls::action(k, t!("common-remove"), move |s| modify(s, Some(i)))
                    .key(format!("threshold-remove-{i}")),
            );
        rows.push(setting(&title, "", actions))
    }
    panel = panel.child(muted(t!("sensors-thresholds-help")).w_full().wrap());
    if rows.is_empty() {
        panel.child(muted(t!("sensors-thresholds-empty")).w_full().wrap())
    } else {
        panel.child(
            col()
                .min_h(0.)
                .scroll(rune::ScrollSpec::default())
                .child(group(w, rows)),
        )
    }
}

pub fn chart_guides_scene(s: &mut Deck) {
    chart_target_scene(s);
    for r in &mut s.layouts[0] {
        r.look.guides = 3;
    }
}

pub fn ring_guides_scene(s: &mut Deck) {
    ring_scene(s);
    s.layouts[0][0].look.guides = 15;
}

pub fn chart_target_scene(s: &mut Deck) {
    chart_scene(s);
    layout::select(s, 0);
    s.layouts[0][0].look.targets[0] = Target::Graphic;
    s.layouts[0][1].look.targets[0] = Target::Number;
    open(s, 0);
}

pub fn chart_scene(s: &mut Deck) {
    charts::panel::scene(s, false);
    for r in s.layouts[0].clone() {
        if r.kind != kinds::CUSTOM_CHART {
            continue;
        }
        let (key, _) = charts::panel::threshold_source(s, r, 0);
        let (second, _) = charts::panel::threshold_source(s, r, 1);
        let rules = vec![
            Rule {
                slot: 0,
                key,
                below: false,
                value: 55.,
                rgb: [255, 110, 88],
            },
            Rule {
                slot: 1,
                key: second,
                below: true,
                value: 50.,
                rgb: [82, 233, 200],
            },
        ];
        charts::panel::store_thresholds(s, r, rules);
    }
}

pub fn target_scene(s: &mut Deck) {
    ring_scene(s);
    let r = &mut s.layouts[0][0];
    r.mode = 7;
    r.look.targets = [Target::Graphic, Target::Number, Target::Both, Target::Both];
    for (sample, name) in
        s.data
            .gpu_metrics
            .iter_mut()
            .zip([t!("style-ring"), t!("style-number"), t!("common-both")])
    {
        sample.short = name.into();
        sample.value = Some(94.);
    }
}

pub fn ring_scene(s: &mut Deck) {
    scene(s);
    let id = s.layouts[0][0].id;
    let (mut keys, style, mut rules) = devices::readings(s, id, 0);
    let original = rules.clone();
    for (slot, value) in [15., 52., 78., 94.].into_iter().enumerate() {
        let mut sample = s.data.gpu_metrics[0].clone();
        sample.value = Some(value);
        sample.short = [
            t!("charts-low"),
            t!("common-normal"),
            t!("sensors-warm"),
            t!("sensors-high"),
        ][slot]
            .into();
        if slot == 0 {
            s.data.gpu_metrics[0] = sample;
            continue;
        }
        sample.key = format!("sample-{slot}");
        keys[slot] = sample.key.clone();
        rules.extend(original.iter().cloned().map(|mut r| {
            r.slot = slot;
            r.key = sample.key.clone();
            r
        }));
        s.data.gpu_metrics.push(sample);
    }
    devices::store(s, id, keys, style, rules);
}

pub fn scene(s: &mut Deck) {
    layout::sensors_scene(s);
    let id = devices::ensure(s);
    let (keys, style, _) = devices::readings(s, id, 0);
    let rules = [
        (true, 20., [78, 179, 255]),
        (false, 70., [255, 175, 50]),
        (false, 85., [255, 90, 81]),
    ]
    .map(|(below, value, rgb)| Rule {
        slot: 0,
        key: keys[0].clone(),
        below,
        value,
        rgb,
    })
    .to_vec();
    devices::store(s, id, keys, style, rules);
    open(s, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gauge_bands_stop_at_the_reading() {
        let mut s = init();
        scene(&mut s);
        let (key, rules) = source(&s, s.layouts[0][0], 0);
        let b = Bands::new(&rules, 0, &key, 0., 100.);
        let base = ink(1.);
        for (end, count) in [(0.15, 1), (0.52, 2), (0.78, 3), (0.94, 4)] {
            let arcs = b.spans(0., end, base);
            assert_eq!(arcs.len(), count);
            for (i, &(start, stop, color)) in arcs.iter().enumerate() {
                assert!((start * end - [0., 0.2, 0.7, 0.85][i]).abs() < 0.0001);
                assert!(stop <= 1.);
                assert_eq!(
                    color,
                    [rules[0].color(), base, rules[1].color(), rules[2].color()][i]
                );
            }
        }
    }
}
