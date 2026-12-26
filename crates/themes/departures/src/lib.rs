//! The board of a station, whose letters flip.
use margo_themes_base::prelude::*;

pub struct Departures;

impl Design for Departures {
    fn name(&self) -> &'static str {
        "Departures"
    }

    fn sign(&self) -> u32 {
        0xFFC933
    }

    fn colors(&self) -> [u32; 3] {
        [0x1B1D20, 0xF4F1E6, 0xFFC933]
    }

    fn second(&self, _scene: Scene) -> Color {
        hex(0xF4F1E6)
    }

    fn fonts(&self) -> &'static [&'static str] {
        &["Bahnschrift Condensed", "Bahnschrift"]
    }

    fn backdrop(&self, base: El, _: f32, _: f32, _: &[[f32; 4]]) -> El {
        base.fill(hex(0x0C0D0E))
    }

    fn square(&self) -> bool {
        true
    }

    fn gap(&self) -> f32 {
        0.05
    }

    fn card(&self, scene: Scene, base: El, w: f32, h: f32, u: f32) -> El {
        let r = 10. * u;
        base.radius(r)
            .fill(scene.ground)
            .child(
                el().absolute(0., 0.)
                    .size(w, h / 2.)
                    .radius(r)
                    .fill(hex(0x24262A)),
            )
            .child(
                el().absolute(0., h / 2.)
                    .size(w, (2. * u).max(0.5))
                    .fill(hex(0x0C0D0E)),
            )
    }

    fn sensors(&self, _: Values, list: &[Reading], w: f32, h: f32, u: f32) -> El {
        el().size(w, h).center().child(board(list, w, h, u))
    }

    fn clock(&self, stamp: &Stamp, w: f32, h: f32) -> Option<El> {
        let Stamp { time, date, .. } = stamp;
        let accent = studio::local_accent();
        let count = time.chars().filter(|c| *c != ':').count() as f32;
        let colons = time.matches(':').count() as f32;
        let lw = (w * 0.94 / (count + colons * 0.3)).min(h * 0.62 / 1.7);
        let high = lw * 1.75;
        let mut line = row().center_y().gap(lw * 0.08);
        for mark in time.chars() {
            line = line.child(if mark == ':' {
                let d = lw * 0.12;
                col()
                    .w(lw * 0.2)
                    .center()
                    .gap(high * 0.18)
                    .child(el().size(d, d * 1.3).fill(ink(0.98)))
                    .child(el().size(d, d * 1.3).fill(ink(0.98)))
            } else {
                flap(
                    lw * 0.92,
                    high,
                    mark.encode_utf8(&mut [0; 4]),
                    high * 0.84,
                    600.,
                    studio::foreground(ink(0.99)),
                )
            })
        }
        // The short date, as boards have it.
        let short = if stamp.words {
            clock().written(t!("dates-short")).to_uppercase()
        } else {
            date.replace(' ', "")
        };
        let n = short.chars().count();
        let small = (w * 0.94 / n as f32).min(h * 0.2 / 1.6);
        let yellow = accent.unwrap_or(hex(0xFFC933));
        Some(
            col()
                .size(w, h)
                .center()
                .gap(h * 0.05)
                .child(line)
                .child(flaps(&short, n, small, small * 1.6, |_| yellow)),
        )
    }
}

/// One leaf of a split-flap board.
fn flap(w: f32, h: f32, mark: &str, size: f32, weight: f32, c: Color) -> El {
    let r = (h * 0.09).min(w * 0.12);
    let seam = (h * 0.02).max(0.5);
    el().size(w, h)
        .center()
        .child(
            el().absolute(0., 0.)
                .size(w, h)
                .radius(r)
                .fill(hex(0x1D1F22)),
        )
        .child(
            el().absolute(0., 0.)
                .size(w, h / 2.)
                .radius(r)
                .fill(hex(0x292B30)),
        )
        .child(text(mark).font(studio::font(size, weight)).color(c))
        .child(
            el().absolute(0., (h - seam) / 2.)
                .size(w, seam)
                .fill(hex(0x0C0D0E).alpha(0.8)),
        )
}

fn flaps(text: &str, count: usize, w: f32, h: f32, c: impl Fn(usize) -> Color) -> El {
    let mut line = row().gap(w * 0.1);
    let mut marks = text.chars();
    for i in 0..count {
        let mark = marks.next().filter(|m| *m != ' ').map(String::from);
        line = line.child(flap(
            w * 0.9,
            h,
            mark.as_deref().unwrap_or(""),
            h * 0.68,
            600.,
            c(i),
        ))
    }
    if !motion::on() {
        return line;
    }
    // Now and then the leaves of a row turn over, one after another.
    let own = text.bytes().map(f64::from).sum::<f64>() * 1.7;
    let wide = w * (count as f32 - 0.1);
    el().size(wide, h)
        .child(line)
        .child(motion::layer(wide, h, move |t, mut shape| {
            let moment = (t + own).rem_euclid(16.);
            for i in 0..count {
                let part = ((moment - 0.05 * i as f64) / 0.26) as f32;
                if !(0. ..1.).contains(&part) {
                    continue;
                }
                let (x, half) = (i as f32 * w, h / 2.);
                shape = if part < 0.5 {
                    let high = half * (1. - 2. * part);
                    shape.fill(quad(x, half - high, w * 0.9, high), hex(0x3A3D44))
                } else {
                    let high = half * (2. * part - 1.);
                    shape.fill(quad(x, half, w * 0.9, high), hex(0x26282D))
                }
            }
            shape
        }))
}

/// One row of leaves for every sensor, with a line below it that fills up.
fn board(list: &[Reading], w: f32, h: f32, u: f32) -> El {
    let n = list.len().max(1) as f32;
    let values: Vec<String> = list
        .iter()
        .map(|r| format!("{}{}", r.digits, r.unit).to_uppercase())
        .collect();
    let widest = values.iter().map(|v| v.chars().count()).max().unwrap_or(1);
    // Two rows each where the name and the number do not fit beside each other.
    let single = (h / n * 0.7).min(104. * u);
    let room = w * 0.95;
    let stacked = room / (single * 0.66) < (widest + 6) as f32 * 0.8;
    let rows = if stacked { 2. } else { 1. };
    let leaf = (h / n * 0.82 / rows).min(if stacked { 150. } else { 104. } * u);
    let wish = (room / (leaf * 0.66)).floor() as usize;
    // Smaller leaves rather than half a name.
    let longest = list
        .iter()
        .map(|r| r.name.chars().count())
        .max()
        .unwrap_or(0);
    let need = if stacked {
        longest.max(widest).min(12)
    } else {
        longest.min(14) + 1 + widest
    };
    let count = wish.max(need);
    let lw = room / count as f32;
    let leaf = leaf.min(lw * 1.9);
    let mut all = col().size(w, h).center().gap(leaf * 0.16);
    for (r, value) in list.iter().zip(values) {
        let c = r.number.or(r.graphic);
        let yellow = c.or_else(studio::local_accent).unwrap_or(hex(0xFFC933));
        let plain = studio::foreground(ink(0.99));
        let len = value.chars().count();
        let name: String = r
            .name
            .to_uppercase()
            .chars()
            .take(if stacked { count } else { count - len - 1 })
            .collect();
        let right = format!("{value:>count$}");
        let mut part = col().gap(leaf * 0.08);
        if stacked {
            part = part
                .child(flaps(&name, count, lw, leaf, |_| plain))
                .child(flaps(&right, count, lw, leaf, |_| yellow))
        } else {
            let start = count - len;
            let line = format!("{name:<start$}{value}");
            part = part.child(flaps(&line, count, lw, leaf, |i| {
                if i >= start { yellow } else { plain }
            }))
        }
        if let Some(level) = r.part {
            let thin = (leaf * 0.06 * line_scale()).max(0.8);
            let long = room - lw * 0.1;
            let mut track = el().size(long, thin).fill(ink(0.4)).child(
                el().absolute(0., 0.).size(long * level, thin).fill(
                    r.graphic
                        .or_else(studio::local_accent)
                        .unwrap_or(hex(0xFFC933)),
                ),
            );
            for &(limit, c) in &r.guides {
                track = track.child(
                    el().absolute(long * limit - thin, -thin * 0.5)
                        .size(thin * 2., thin * 2.)
                        .fill(c),
                )
            }
            part = part.child(track)
        }
        let label = format!("{} {}", r.name, value);
        all = all.child(part.a11y_label_only(label))
    }
    all
}
