pub use margo_ui_charts::charts::panel::*;

use super::*;
use layout::Widget;
use rune::{LineCap, Shape, canvas};
use std::{collections::HashMap, sync::Arc};

pub fn relabel(s: &mut Deck, j: usize, name: &str) {
    update(s, true, |c| c.labels[j] = devices::tidy(name));
}

pub fn threshold_source(s: &Deck, r: Widget, slot: usize) -> (String, Vec<thresholds::Rule>) {
    let c = Config::load(s, r);
    (c.keys[slot].clone(), c.rules)
}

pub fn store_thresholds(s: &mut Deck, r: Widget, rules: Vec<thresholds::Rule>) {
    let mut c = Config::load(s, r);
    c.rules = rules;
    let id = if r.id == 0 { devices::ensure(s) } else { r.id };
    s.work.set(id, serde_json::to_string(&c).unwrap(), 0);
}

pub fn value_only(s: &Deck, r: Widget) -> bool {
    Config::load(s, r).view == 6
}

pub fn enabled(r: Widget) -> bool {
    r.kind == kinds::CUSTOM_CHART || decode_face(r.face).is_some()
}

pub fn update(s: &mut Deck, active: bool, change: impl FnOnce(&mut Config)) -> bool {
    let i = s.edit.selected;
    let mut r = s.layouts[s.page][i];
    let mut c = Config::load(s, r);
    change(&mut c);
    r.face = if active { c.face() } else { 0 };
    if !layout::try_change_layout(s, i, r) {
        return false;
    }
    let id = devices::ensure(s);
    // The grid now controls whether a preset uses custom readings. Retain
    // the most recent config when disabled so switching back restores it.
    s.work.set(id, serde_json::to_string(&c).unwrap(), 0);
    true
}

fn switch(s: &mut Deck, active: bool, change: impl FnOnce(&mut Config)) {
    if update(s, active, change) {
        save(s)
    }
}

pub fn settings(
    s: &Deck,
    r: Widget,
    w: f32,
    k: &Kit,
    layer: &mut Vec<El>,
    rows: &mut Vec<El>,
) -> Option<El> {
    if r.kind != kinds::CUSTOM_CHART {
        let custom = enabled(r);
        rows.push(setting(
            t!("charts-data-source"),
            "",
            controls::choice_action(
                k,
                "chart-source",
                &[t!("charts-preset"), t!("widgets-sensors")],
                custom as usize,
                |s, n| switch(s, n == 1, |_| {}),
            ),
        ));
        if !custom {
            return None;
        }
    }
    let c = Config::load(s, r);
    if c.view != 5 {
        rows.push(setting(
            t!("charts-readings"),
            "",
            controls::choice_action(
                k,
                "chart-count",
                &[t!("charts-one"), t!("charts-two")],
                c.compare as usize,
                |s, n| switch(s, true, |c| c.compare = n == 1),
            ),
        ));
    }
    let sensors = devices::catalogue(s);
    for j in 0..c.count() {
        let name = if c.view == 5 {
            [t!("charts-x-axis"), t!("charts-y-axis")][j]
        } else if c.count() == 1 {
            t!("charts-sensor")
        } else {
            [t!("charts-sensor-a"), t!("charts-sensor-b")][j]
        };
        let (select, current) = dashboard::sensor_picker(
            s,
            k,
            layer,
            &sensors,
            j,
            name,
            &c.keys[j],
            w,
            w,
            move |s, key| {
                if update(s, true, |c| {
                    if c.keys[j] != key {
                        c.keys[j] = key.into();
                        c.labels[j].clear()
                    }
                }) {
                    let item = s.layouts[s.page][s.edit.selected];
                    devices::load_labels(s, item)
                }
            },
        );
        rows.push(setting(
            name,
            "",
            row()
                .center_y()
                .gap(12.)
                .child(select)
                .child(muted(current))
                .child(el().grow(1.))
                .child(thresholds::button(k, &c.rules, j, &c.keys[j])),
        ));
        rows.push(setting(
            &t!("charts-label-of", name = name),
            "",
            el().w(controls::FIELD)
                .child(devices::label_field(s, k, j, name, &c.keys[j], true)),
        ));
    }
    if c.view != 6 {
        rows.push(setting(
            t!("charts-time-range"),
            "",
            controls::choice(
                k,
                "chart-period",
                &[15, 30, 60]
                    .map(|n| t!("common-seconds-medium", count = n))
                    .each_ref()
                    .map(String::as_str),
                c.period,
                |s, n| {
                    update(s, true, |c| c.period = n);
                },
            ),
        ));
    }
    Some(picker(s, &c, &sensors, w))
}

// The cards share a single snapshot, including the saved second axis that
// Scatter will activate even when the other views show just one reading.
fn picker(s: &Deck, c: &Config, sensors: &[devices::Sensor], w: f32) -> El {
    let period = PERIODS[c.period];
    let series = c.preview_series(s, sensors);
    faces::preview_row(
        "chart-view",
        t!("charts-visualization"),
        w,
        &VIEWS.map(language::text),
        c.view,
        |view, w, h| preview(s, &series, view, c.compare, period, w, h),
        |s, i| switch(s, true, |c| c.view = i),
    )
}

fn preview(
    s: &Deck,
    series: &[Series; 2],
    view: usize,
    compare: bool,
    period: usize,
    w: f32,
    h: f32,
) -> El {
    let message = |text: &str, height: f32, size: f32| {
        el().size(w, height)
            .center()
            .child(label(text, fit(text, w, size), ink(0.94)))
    };
    if view == 5 {
        let points = series[0].paired_points(&series[1]);
        if points.is_empty() {
            return message(t!("charts-no-pairs"), h, 12.);
        }
        return guides(
            metrics::scatter_plot(
                s,
                ("pair", &series[0].key, &series[1].key, period),
                &points,
                w,
                h,
                0.55,
                [Some(&series[0].bands), Some(&series[1].bands)],
            ),
            w,
            h,
            0.55,
            5. * 0.55,
            &series[0].guides,
            &series[1].guides,
        )
        .help(t!("charts-x-y", x = series[0].name, y = series[1].name));
    }
    let height = if compare { (h - 5.) / 2. } else { h };
    let draw = |i: usize| {
        let v = &series[i];
        if view == 6 {
            return el().size(w, height).center().child(v.text(
                &v.reading(),
                w,
                (height * 0.75).min(23.),
                ink(0.94),
                true,
            ));
        }
        let u = match view {
            0 => 0.56,
            3 => 0.68,
            _ => 0.42,
        };
        plot(s, v, view, period, w, height, u, i == 1).map_or_else(
            || message(t!("charts-no-data"), height, 11.),
            |(chart, _, _)| chart,
        )
    };
    if compare {
        col().gap(5.).child(draw(0)).child(draw(1))
    } else {
        draw(0)
    }
}

// Time-based views retain individual readings when a threshold is configured.
// A histogram instead partitions the height by the number of samples in each band.
fn columns(
    s: &Deck,
    v: &Series,
    view: usize,
    period: usize,
    w: f32,
    height: f32,
    u: f32,
    second: bool,
    color: Color,
) -> El {
    let samples = v.has_thresholds && view != 4;
    let mut bins = if samples {
        let mut values = vec![None; period];
        for (dst, src) in values.iter_mut().rev().zip(v.data.iter().rev()) {
            *dst = src.map(|x| v.norm(x));
        }
        values
    } else {
        v.bins(view == 4, period).to_vec()
    };
    motion::tween(
        s,
        ("bins", &v.key, period, view, second, samples),
        &mut bins,
    );
    let mut plot = el().size(w, height);
    let step = w / bins.len() as f32;
    let gap = (4. * u).min(step * 0.24);
    let width = step - gap;
    let radius = (4. * u).min(width * 0.32);
    let mut histogram: [Vec<f32>; 10] = Default::default();
    if view == 4 && !v.bands.empty() {
        for value in v.data.iter().flatten() {
            let x = v.norm(*value);
            histogram[((x * 10.) as usize).min(9)].push(x);
        }
    }
    for (i, bin) in bins.into_iter().enumerate() {
        let x = i as f32 * step + gap * 0.5;
        let Some(val) = bin else { continue };
        if view == 2 {
            plot = plot.child(
                el().absolute(x, 0.)
                    .size(width, height)
                    .radius(radius)
                    .fill(v.bands.at(val).unwrap_or(color))
                    .opacity(0.22 + 0.78 * val),
            );
            continue;
        }
        let bar = height * val;
        if bar <= 0. {
            continue;
        }
        let mut column = el()
            .absolute(x, height - bar)
            .size(width, bar)
            .clip_rounded(radius.min(bar / 2.));
        if view == 4 && !histogram[i].is_empty() {
            let values = &mut histogram[i];
            values.sort_by(f32::total_cmp);
            let mut j = 0;
            while j < values.len() {
                let c = v.bands.at(values[j]);
                let start = j;
                while j < values.len() && v.bands.at(values[j]) == c {
                    j += 1
                }
                let pitch = bar / values.len() as f32;
                column = column.child(
                    el().absolute(0., bar - j as f32 * pitch)
                        .size(width, (j - start) as f32 * pitch)
                        .fill(c.unwrap_or(color)),
                );
            }
        } else if samples && let Some(c) = v.bands.at(val) {
            if v.bands.low_color(val).is_some() {
                column = column.fill(c);
            } else {
                // A normal bar should not imply a low alert just because it starts at zero.
                for (a, b, band) in v.bands.spans(0., val, color) {
                    let fill = if v.bands.low_color(f32::midpoint(a, b) * val).is_some() {
                        color
                    } else {
                        band
                    };
                    column = column.child(
                        el().absolute(0., bar * (1. - b))
                            .size(width, bar * (b - a))
                            .fill(fill),
                    );
                }
                column = column.child(
                    el().absolute(0., 0.)
                        .size(width, bar.min(u.max(1.)))
                        .fill(c),
                );
            }
        } else {
            column = column.fill(color)
        }
        plot = plot.child(column);
    }
    plot
}

fn range_plot(
    [lo, avg, hi]: [f32; 3],
    w: f32,
    height: f32,
    u: f32,
    color: Color,
    bands: &thresholds::Bands,
) -> El {
    let pos = |x: f32| 6. * u + x * (w - 12. * u);
    let y = height / 2.;
    let mut plot = el().size(w, height).child(
        el().absolute(0., y - 4. * u)
            .size(w, 8. * u)
            .radius(4. * u)
            .fill(charts::paint(TRACK)),
    );
    let width = pos(hi) - pos(lo);
    if width > 0. {
        let mut line = el()
            .absolute(pos(lo), y - 4. * u)
            .size(width, 8. * u)
            .clip_rounded(4. * u);
        for (a, b, c) in bands.spans(lo, hi, color) {
            line = line.child(
                el().absolute(a * width, 0.)
                    .size((b - a) * width, 8. * u)
                    .fill(c),
            );
        }
        plot = plot.child(line)
    }
    plot.child(
        el().absolute(pos(avg) - 6. * u, y - 6. * u)
            .size(12. * u, 12. * u)
            .radius(6. * u)
            .fill(bands.at(avg).unwrap_or(ink(1.)))
            .border(u, ink(1.)),
    )
}

fn lane(s: &Deck, v: &Series, c: &Config, w: f32, h: f32, u: f32, second: bool) -> El {
    let reading = v.reading();
    let header = row()
        .size(w, 34. * u)
        .center_y()
        .justify_between()
        .child(label(&v.name, fit(&v.name, w * 0.55, 22. * u), ink(0.94)))
        .child(v.text(&reading, w * 0.43, 21. * u, ink(0.97), false));
    if c.view == 6 {
        return col()
            .size(w, h)
            .center()
            .child(label(
                &v.name,
                fit(&v.name, w, (h * 0.19).min(w * 0.09)),
                ink(0.8),
            ))
            .child(v.text(&reading, w, h * 0.43, ink(1.), true));
    }
    let top = col().size(w, h).child(header);
    let Some((chart, left, right)) =
        plot(s, v, c.view, PERIODS[c.period], w, h - 60. * u, u, second)
    else {
        return top.child(label(t!("charts-waiting-readings"), 17. * u, ink(0.8)));
    };
    top.child(chart).child(heading(&left, &right, w, u * 0.75))
}

fn guides(
    plot: El,
    w: f32,
    h: f32,
    u: f32,
    pad: f32,
    x: &[(f32, Color)],
    y: &[(f32, Color)],
) -> El {
    if x.is_empty() && y.is_empty() {
        return plot;
    }
    let mut path = Shape::new();
    let stroke = (1.8 * u).max(1.);
    for (vertical, limits) in [(true, x), (false, y)] {
        let (axis, length) = if vertical { (w, h) } else { (h, w) };
        let inset = pad.max(stroke * 0.5).min(axis * 0.5);
        for &(limit, c) in limits {
            let at = if vertical { limit } else { 1. - limit };
            let pos = (pad + at * (axis - 2. * pad)).clamp(inset, axis - inset);
            let pt = |d| if vertical { [pos, d] } else { [d, pos] };
            let step = (12. * u).max(6.);
            for j in 0..(length / step).ceil() as usize {
                let start = j as f32 * step + stroke;
                let end = (start + step * 0.46).min(length - stroke);
                if end <= start {
                    break;
                }
                for (width, color) in [
                    (stroke * 2.2, charts::paint(0x10131c).alpha(0.75)),
                    (stroke, c),
                ] {
                    path = path.stroke_with(
                        vec![pt(start), pt(end)],
                        false,
                        width,
                        LineCap::Round,
                        color,
                    );
                }
            }
        }
    }
    plot.child(canvas(path).absolute(0., 0.).size(w, h))
}

pub fn plot(
    s: &Deck,
    v: &Series,
    view: usize,
    period: usize,
    w: f32,
    height: f32,
    u: f32,
    second: bool,
) -> Option<(El, String, String)> {
    if v.data.iter().all(Option::is_none) {
        return None;
    }
    let color = charts::paint(if second { GOLD } else { SKY });

    let plot;
    let scale = format!("{}–{} {}", number(v.low), number(v.high), v.unit);
    let mut left = format!("{period}s");
    let mut right = scale;
    match view {
        1 | 2 | 4 => {
            if view == 2 && !v.guides.is_empty() {
                // Heat strips encode value by intensity, so mark a separate low-to-high scale.
                let h = (16. * u).min(height * 0.32);
                let mut scale = el().size(w, h);
                for i in 0..32 {
                    scale = scale.child(
                        el().absolute(w * i as f32 / 32., h * 0.3)
                            .size(w / 32., h * 0.4)
                            .fill(color)
                            .opacity(0.22 + 0.78 * i as f32 / 31.),
                    );
                }
                plot = col()
                    .size(w, height)
                    .child(columns(s, v, view, period, w, height - h, u, second, color))
                    .child(guides(scale, w, h, u, 0., &v.guides, &[]));
            } else {
                plot = columns(s, v, view, period, w, height, u, second, color);
            }
            if view == 4 {
                left = t!("charts-sample-share").into()
            }
            if view == 2 {
                left = t!("charts-low-high").into()
            }
        }
        3 => {
            let mut values = v.data.iter().flatten().copied();
            let first = values.next()?;
            let (lo, hi, sum, n) = values.fold((first, first, first, 1), |(lo, hi, sum, n), x| {
                (lo.min(x), hi.max(x), sum + x, n + 1)
            });
            let avg = sum / n as f32;
            left = t!("charts-lowest", value = number(lo));
            right = t!(
                "charts-average-high",
                average = number(avg),
                high = number(hi)
            );
            let mut range = [v.norm(lo), v.norm(avg), v.norm(hi)];
            motion::values(s, ("range", &v.key, period, second), &mut range);
            plot = range_plot(range, w, height, u, color, &v.bands);
        }
        _ => {
            let data: Vec<_> = v.data.iter().map(|x| x.map(|x| v.norm(x))).collect();
            plot = trace(
                s,
                ("panel", &v.key),
                &data,
                period,
                1.,
                w,
                height,
                u,
                second,
                Some(&v.bands),
            );
        }
    }
    let plot = match view {
        2 => plot,
        3 | 4 => guides(
            plot,
            w,
            height,
            u,
            if view == 3 { 6. * u } else { 0. },
            &v.guides,
            &[],
        ),
        _ => guides(
            plot,
            w,
            height,
            u,
            if view == 0 { (4. * u).max(1.) } else { 0. },
            &[],
            &v.guides,
        ),
    };
    Some((plot, left, right))
}

pub fn draw(s: &Deck, r: Widget, w: f32, h: f32) -> El {
    let c = Config::load(s, r);
    let sensors = devices::catalogue(s);
    let series = |j: usize| c.series(s, &sensors, j);
    let u = (w / 405.).min(h / 206.).max(0.01);
    let width = w - 28. * u;
    let height = h - 20. * u;
    let a = series(0);
    let content = if c.view == 5 {
        let b = series(1);
        let points = a.paired_points(&b);
        let axis = |dir: &str, v: &Series| {
            let title = format!("{dir} {}", v.name);
            let bounds = format!("{}–{} {}", number(v.low), number(v.high), v.unit);
            row()
                .size(width, 32. * u)
                .center_y()
                .justify_between()
                .child(label(&title, fit(&title, width * 0.44, 20. * u), ink(0.95)))
                .child(v.text(&v.reading(), width * 0.25, 20. * u, ink(0.97), false))
                .child(label(
                    &bounds,
                    fit(&bounds, width * 0.27, 17. * u),
                    ink(0.8),
                ))
        };
        let plot = if points.is_empty() {
            el().size(width, height - 64. * u).center().child(label(
                t!("charts-waiting-both"),
                18. * u,
                ink(0.8),
            ))
        } else {
            guides(
                metrics::scatter_plot(
                    s,
                    ("pair", &a.key, &b.key, PERIODS[c.period]),
                    &points,
                    width,
                    height - 64. * u,
                    u,
                    [Some(&a.bands), Some(&b.bands)],
                ),
                width,
                height - 64. * u,
                u,
                5. * u,
                &a.guides,
                &b.guides,
            )
        };
        col()
            .child(axis("Y ·", &b))
            .child(plot)
            .child(axis("X ·", &a))
    } else if c.count() == 2 {
        col()
            .child(lane(s, &a, &c, width, height / 2., u, false))
            .child(lane(s, &series(1), &c, width, height / 2., u, true))
    } else {
        lane(s, &a, &c, width, height, u, false)
    };
    el().size(w, h)
        .center()
        .radius(15. * u)
        .fill(charts::paint(BACK))
        .child(content)
}

pub fn scene(s: &mut Deck, picker: bool) {
    layout::chart_scene(s);
    for values in &s.activity.samples {
        let frame = [
            ("cpu".to_owned(), values[0].unwrap_or_default()),
            ("ram".to_owned(), values[2].unwrap_or_default()),
        ];
        s.activity
            .sensors
            .0
            .push_back(Arc::new(HashMap::from(frame)));
    }
    for (r, view) in s.layouts[0].iter_mut().zip([0, 1, 5, 2, 3, 4, 6]) {
        r.kind = 76;
        r.id = layout::fresh_id();
        let c = Config {
            labels: Default::default(),
            look: Default::default(),
            rules: Vec::new(),
            keys: ["cpu".into(), "ram".into()],
            period: 2,
            view,
            compare: view == 0,
        };
        r.face = c.face();
        r.constrain();
        s.work.set(r.id, serde_json::to_string(&c).unwrap(), 0);
    }
    if picker {
        s.sensors[0].step(rune_kit::ComboboxEvent::Toggle { current: None });
    }
}

#[cfg(test)]
mod tests;
