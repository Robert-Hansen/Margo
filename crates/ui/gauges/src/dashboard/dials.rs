//! Round gauges and clocks.
use super::*;

pub fn typeface(t: impl Into<String>, size: f32, weight: f32, c: Color) -> El {
    text(t.into())
        .font(studio::font(size, weight))
        .color(studio::foreground(c))
}

pub fn gauge_arc(
    u: f32,
    stroke: f32,
    end: &themes::Glide,
    base: Color,
    bands: &thresholds::Bands,
) -> El {
    let angle = |v: f32| (135. + 270. * v).to_radians();
    let point = move |a: f32, r: f32| [(140. + r * a.cos()) * u, (140. + r * a.sin()) * u];
    let half = stroke * 0.5;
    let bands = bands.clone();
    end.shape(280. * u, 280. * u, move |v, mut shape| {
        let end = v[0];
        if end <= 0. {
            return shape;
        }
        let spans = bands.spans(0., end, base);
        for &(a, b, color) in &spans {
            let steps = ((b - a) * end * 96.).ceil().max(1.) as usize;
            let theta = |j: usize| angle(end * (a + (b - a) * j as f32 / steps as f32));
            if spans.len() == 1 {
                let path: Vec<_> = (0..=steps).map(|j| point(theta(j), 122.)).collect();
                shape = shape.stroke_with(path, false, stroke * u, LineCap::Round, color);
                continue;
            }
            // One filled strip per band avoids seams between individual stroke segments.
            // Round only the two outside ends, keeping internal joins radial.
            let cap = |t: f32| {
                let [x, y] = point(t, 122.);
                (1..24).map(move |j| {
                    let phi = t + std::f32::consts::PI * j as f32 / 24.;
                    [x + half * u * phi.cos(), y + half * u * phi.sin()]
                })
            };
            let mut path: Vec<_> = (0..=steps).map(|j| point(theta(j), 122. + half)).collect();
            if b == 1. {
                path.extend(cap(theta(steps)))
            }
            path.extend((0..=steps).rev().map(|j| point(theta(j), 122. - half)));
            if a == 0. {
                let t = theta(0);
                let [x, y] = point(t, 122.);
                path.extend(cap(t).map(|[px, py]| [2. * x - px, 2. * y - py]));
            }
            shape = shape.fill(path, color);
        }
        shape
    })
    .absolute(0., 0.)
}

pub fn dial(
    s: &Deck,
    id: u64,
    slot: usize,
    sensor: Option<&devices::Sensor>,
    own: &str,
    plain: bool,
    u: f32,
    rules: &[thresholds::Rule],
) -> El {
    let alert = sensor.and_then(|m| thresholds::active(rules, slot, m));
    let c = charts::accent(s);
    let target = studio::threshold_target(slot);
    let foreground = alert
        .filter(|_| {
            plain || sensor.is_none_or(|m| m.max <= 0.) || target != thresholds::Target::Graphic
        })
        .map_or_else(
            || studio::foreground(ink(0.99)),
            margo_ui_instruments::thresholds::Rule::color,
        );
    let value = sensor.and_then(|m| m.value);
    let unit = sensor.map_or("", |m| m.unit);
    let max = sensor.map_or(0., |m| m.max);
    let digits = value.map_or("—".into(), |v| format!("{v:.0}"));
    let stroke = [15., 9., 20., 26.][studio::thickness()];
    let mut g = el().size(280. * u, 280. * u);
    if !plain
        && max > 0.
        && let Some(source) = sensor
    {
        g = g.child(gauge_arc(
            u,
            stroke,
            &1f32.into(),
            c.alpha(0.23),
            &thresholds::Bands::default(),
        ));
        let bands = thresholds::Bands::new(rules, slot, &source.key, 0., max);
        if let Some(v) = value
            .map(|v| {
                charts::motion::glide(
                    s,
                    ("dial", id, slot, sensor.map(|m| &m.key)),
                    (v / max).clamp(0., 1.),
                )
            })
            .filter(|v| v.going() || v.end() > 0.)
        {
            let empty = thresholds::Bands::default();
            let fill = if target == thresholds::Target::Number {
                &empty
            } else {
                &bands
            };
            g = g.child(gauge_arc(u, stroke, &v, c, fill));
            if studio::marker(s) {
                let radius = (stroke * 0.5 + 5.) * u;
                g = g.child(v.rect(el().radius(radius).fill(ink(1.)), move |v| {
                    let a = (135. + 270. * v[0]).to_radians();
                    [
                        (140. + 122. * a.cos()) * u - radius,
                        (140. + 122. * a.sin()) * u - radius,
                        radius * 2.,
                        radius * 2.,
                    ]
                }));
            }
        }
        if studio::show_guides(slot) {
            let mut ticks = Shape::new();
            for (limit, color) in bands.guides() {
                let angle = (135. + limit * 270.).to_radians();
                let point = |r: f32| [(140. + r * angle.cos()) * u, (140. + r * angle.sin()) * u];
                let half = stroke * 0.5 + 2.;
                for (width, fill) in [(9., Color::srgb(0x10131c)), (5., color)] {
                    ticks = ticks.stroke_with(
                        vec![point(122. - half), point(122. + half)],
                        false,
                        width * u,
                        LineCap::Round,
                        fill,
                    );
                }
            }
            g = g.child(canvas(ticks).size(280. * u, 280. * u).absolute(0., 0.));
        }
    }
    let unit = if value.is_some() { unit } else { "" };
    // Fit the digits and raised suffix together, reserving room for the sensor range.
    let sample = if max > 9999. || max == 0. {
        "88888"
    } else if max > 999. {
        "8888"
    } else {
        "888"
    };
    let [number, suffix, name] = studio::gauge_text();
    let number_size = number.scaled(64.);
    let unit_size = suffix.scaled(25.);
    let measure = |t: &str| rune_text::measure(t, &[], number.font(number_size), None);
    let (sample_w, number_h) = measure(sample);
    let (unit_w, unit_h) = if unit.is_empty() {
        (0., 0.)
    } else {
        rune_text::measure(unit, &[], suffix.font(unit_size), None)
    };
    let width = sample_w.max(measure(&digits).0) + unit_w + if unit.is_empty() { 0. } else { 3. };
    let scale = u
        * (198. / width.max(1.))
            .min(108. / number_h.max(unit_h).max(1.))
            .min(1.);
    let mut reading = row().center_y().gap(3. * scale).child(updates::value_in(
        s,
        id,
        slot,
        digits,
        number.font(number_size * scale),
        foreground,
    ));
    if !unit.is_empty() {
        let rise = (number_size - unit_size).max(0.) * 0.36 * scale;
        reading = reading.child(
            label(unit, unit_size * scale, ink(0.99))
                .font(suffix.font(unit_size * scale))
                .color(foreground)
                .offset(0., -rise),
        );
    }
    let title = devices::title(own, sensor);
    let title = thresholds::marked(title, alert, studio::show_arrows(slot));
    // A long name gets a little smaller before it fades out.
    let size = name.scaled(20.) * u;
    let wide = rune_text::measure(&title, &[], name.font(size), None).0 + 2.;
    let size = size * (186. * u / wide).clamp(0.72, 1.);
    g.child(
        col()
            .absolute(0., 0.)
            .size(280. * u, 280. * u)
            .center()
            .gap(6. * u)
            .child(reading)
            .child(
                label(title, size, ink(0.81))
                    .font(name.font(size))
                    .max_w(186. * u)
                    .truncate_fade(),
            ),
    )
}

pub fn face_at(
    s: &Deck,
    style: u8,
    w: f32,
    h: f32,
    compact: bool,
    now: chrono::NaiveDateTime,
) -> El {
    use chrono::Timelike;

    let c = tint(s);
    let seconds = s.options.seconds;
    let twelve = s.options.twelve;
    if style == 3 {
        let hour = now.format(if twelve { "%I" } else { "%H" }).to_string();
        let minutes = now.format("%M").to_string();
        let date = now.written(if s.options.numeric {
            t!("dates-numbers-tight")
        } else {
            t!("dates-short-month-first")
        });
        let detail = match (seconds, twelve) {
            (true, true) => now.format("%S s  %p").to_string(),
            (true, false) => now.format("%S s").to_string(),
            (false, true) => now.format("%p").to_string(),
            _ => String::new(),
        };
        let u = (w / 210.).min(h / if detail.is_empty() { 285. } else { 320. });
        let (width, height) = rune_text::measure("88", &[], studio::font(130., 310.), None);
        let size = 130. * u * (200. / width.max(1.)).min(139. / height.max(1.)).min(1.);
        let digits = |line: String| {
            el().size(210. * u, 119. * u)
                .center()
                .child(typeface(line, size, 310., ink(1.)))
        };
        let mut stack = col().center().child(digits(hour)).child(digits(minutes));
        if !detail.is_empty() {
            stack = stack.child(typeface(detail, 23. * u, 500., c))
        }
        return stack.child(typeface(date, 24. * u, 450., ink(0.90)));
    }
    if style == 1 {
        let wide = w / h > 1.8;
        let d = if wide { h.min(w / 2.5) } else { w.min(h) } * 0.88;
        let u = d / 240.;
        let radial = |turn: f32, r: f32| {
            let a = turn * std::f32::consts::TAU;
            [(120. + r * a.sin()) * u, (120. - r * a.cos()) * u]
        };
        let mut lines = Shape::new();
        for i in 0..60 {
            let major = i % 5 == 0;
            let t = i as f32 / 60.;
            lines = lines.stroke_with(
                vec![radial(t, if major { 93. } else { 103. }), radial(t, 109.)],
                false,
                if major { 4. } else { 1.5 } * u,
                LineCap::Round,
                if major { ink(0.98) } else { ink(0.55) },
            );
        }
        let m = (now.minute() as f32 + now.second() as f32 / 60.) / 60.;
        let hr = (now.hour12().1 as f32 + m) / 12.;
        for (t, length, weight) in [(hr, 58., 10.), (m, 87., 7.)] {
            lines = lines.stroke_with(
                vec![radial(t, -7.), radial(t, length)],
                false,
                weight * u,
                LineCap::Round,
                ink(1.),
            );
        }
        if seconds {
            let t = now.second() as f32 / 60.;
            lines = lines.stroke_with(
                vec![radial(t, -18.), radial(t, 97.)],
                false,
                2.4 * u,
                LineCap::Round,
                c,
            )
        }
        let dial = el()
            .size(d, d)
            .center()
            .radius(d / 2.)
            .fill(ink(0.23))
            .border(1.5 * u, ink(0.34))
            .child(canvas(lines).absolute(0., 0.).size(d, d))
            .child(el().size(13. * u, 13. * u).radius(7. * u).fill(c));
        if !wide {
            return dial;
        }
        return row().center().gap(36. * u).child(dial).child(
            col()
                .gap(5. * u)
                .child(typeface(now.written("%A"), 26. * u, 550., c))
                .child(typeface(
                    now.written(if s.options.numeric {
                        t!("dates-numbers")
                    } else {
                        t!("dates-two-digits-month")
                    }),
                    37. * u,
                    570.,
                    ink(0.98),
                ))
                .child(typeface(
                    now.format(if twelve { "%I:%M %p" } else { "%H:%M" })
                        .to_string(),
                    26. * u,
                    500.,
                    ink(0.76),
                )),
        );
    }
    if style == 2 {
        let mut blocks = row().gap(12.);
        let u = (w / (if seconds { 616. } else { 410. })).min(h / 236.);
        blocks = blocks.gap(10. * u);
        for code in [if twelve { "%I" } else { "%H" }, "%M", "%S"]
            .into_iter()
            .take(if seconds { 3 } else { 2 })
        {
            blocks = blocks.child(
                el().size(190. * u, 158. * u)
                    .center()
                    .radius(22. * u)
                    .gradient(ink(0.34), ink(0.26))
                    .child(typeface(
                        now.format(code).to_string(),
                        115. * u,
                        620.,
                        if code == "%S" { c } else { ink(0.99) },
                    ))
                    .child(
                        el().absolute(0., 79. * u)
                            .size(190. * u, 2. * u)
                            .fill(ink(0.16)),
                    ),
            )
        }
        let words = !s.options.numeric;
        let (half, date) = match (twelve, words) {
            (true, true) => ("%p   ·   ", t!("dates-short-comma")),
            (true, false) => ("%p · ", t!("dates-numbers-tight")),
            (false, true) => ("", t!("dates-short-comma")),
            (false, false) => ("", t!("dates-numbers")),
        };
        return col().center().gap(14. * u).child(blocks).child(typeface(
            now.written(&format!("{half}{date}")),
            31. * u,
            540.,
            c,
        ));
    }
    if compact && seconds && !twelve && !s.options.numeric {
        let u = (w / 350.).min(h / 180.);
        return col()
            .center()
            .gap(9. * u)
            .child(typeface(
                now.format("%H:%M:%S").to_string(),
                65. * u,
                490.,
                ink(1.),
            ))
            .child(typeface(
                now.written(t!("dates-short-comma")),
                23. * u,
                510.,
                c,
            ));
    }
    clock(s, (w / 750.).min(h / 285.))
}
