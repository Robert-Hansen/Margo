//! A tape with warm stripes, and the deck that plays it.
use margo_themes_base::prelude::*;

/// The stripes of Cassette, from the inside out.
const TAPE: [u32; 5] = [0x7E2A1F, 0xC4432A, 0xE97F2B, 0xF2B441, 0x2F8580];

pub struct Cassette;

impl Design for Cassette {
    fn name(&self) -> &'static str {
        "Cassette"
    }

    fn sign(&self) -> u32 {
        TAPE[2]
    }

    fn colors(&self) -> [u32; 3] {
        [0x2E1A12, 0xF6E6C6, TAPE[2]]
    }

    fn second(&self, _scene: Scene) -> Color {
        hex(0x4FB0A8)
    }

    fn fonts(&self) -> &'static [&'static str] {
        &[
            "Berlin Sans FB",
            "Century Gothic",
            "Segoe UI Variable Display",
        ]
    }

    fn backdrop(&self, base: El, w: f32, h: f32, areas: &[[f32; 4]]) -> El {
        stripes(base, w, h, areas)
    }

    /// The bold of this font is far heavier than that of others.
    fn boldest(&self) -> f32 {
        500.
    }

    fn boxed(&self, _: Scene) -> bool {
        true
    }

    /// The stripes go on from one widget to the next.
    fn gap(&self) -> f32 {
        -0.17
    }

    fn card(&self, scene: Scene, base: El, _: f32, _: f32, _: f32) -> El {
        // The stripes pass behind it.
        base.fill(scene.ground)
    }

    fn sensors(&self, v: Values, list: &[Reading], w: f32, h: f32, u: f32) -> El {
        let drawn = grid(list, w, h, 0.86, |i, r, w, h| needle(v, i, r, w, h));
        card(w, h, u, drawn)
    }

    fn clock(&self, stamp: &Stamp, w: f32, h: f32) -> Option<El> {
        Some(tape_clock(&stamp.time, &stamp.date, w, h))
    }

    fn slider(&self, rail: &Rail) -> Option<Shape> {
        let &Rail {
            bar, x, y, end, c, ..
        } = rail;
        let mut shape = Shape::new();
        shape = rail.line(shape, end, bar * 0.26, hex(0x120906));
        for j in 0..=10 {
            let x = bar / 2. + (end - bar / 2.) * j as f32 / 10.;
            shape = shape.fill(
                quad(x - bar * 0.025, y + bar * 0.3, bar * 0.05, bar * 0.2),
                hex(0xA88466),
            );
        }
        let cap = plate(x - bar * 0.4, y - bar * 0.5, bar * 0.8, bar, bar * 0.14);
        shape = rail
            .line(shape, x, bar * 0.26, c)
            .fill(cap, hex(0xE9D6B2))
            .fill(
                quad(x - bar * 0.05, y - bar * 0.5, bar * 0.1, bar),
                hex(TAPE[1]),
            );

        Some(shape)
    }

    fn key(&self, d: f32, primary: bool) -> Option<(El, Color)> {
        let c = if primary { TAPE[2] } else { 0xE9D6B2 };
        let shape = Shape::new()
            .fill(plate(0., d * 0.08, d, d * 0.92, d * 0.12), hex(0x120906))
            .fill(plate(0., 0., d, d * 0.92, d * 0.12), hex(c));
        Some((cap(d, shape), hex(0x2E1A12)))
    }

    fn picture(&self, w: f32, h: f32, played: f32, plays: bool) -> Option<(El, f32, bool)> {
        let wide = (w * 0.42).min(h * 1.1);
        Some((tape(wide / 276., played, plays), wide, true))
    }
}

/// Five stripes that come in from the left and leave at the top. `right` and `low` are where
/// the outer one runs, `bold` is the width of a stripe.
#[derive(Clone, Copy)]
struct Bend {
    pub right: f32,
    pub low: f32,
    pub bold: f32,
}

impl Bend {
    pub fn reach(self) -> f32 {
        self.bold * 9.
    }

    pub fn arc(self) -> f32 {
        PI / 2. * (self.reach() - 2.5 * self.bold)
    }

    pub fn long(self) -> f32 {
        self.right + self.low - 2. * self.reach() + self.arc()
    }

    /// The part of stripe `i`, from the outside, between two distances from the start.
    pub fn piece(self, i: usize, from: f32, to: f32) -> Vec<[f32; 2]> {
        let (reach, arc) = (self.reach(), self.arc());
        let (x, y) = (self.right - reach, self.low - reach);
        let (from, to) = (from.clamp(0., self.long()), to.clamp(0., self.long()));
        let mut stops = vec![from];
        stops.extend(
            (0..=40)
                .map(|k| x + arc * k as f32 / 40.)
                .filter(|d| *d > from && *d < to),
        );
        stops.push(to);
        let at = |d: f32, o: f32| {
            if d <= x {
                [d, self.low - o]
            } else if d < x + arc {
                let a = (d - x) / arc * PI / 2.;
                [x + (reach - o) * a.sin(), y + (reach - o) * a.cos()]
            } else {
                [self.right - o, y - (d - x - arc)]
            }
        };
        let o = i as f32 * self.bold;
        // A little wider than the step, so no seams show.
        let inner = o + self.bold * 1.02;
        let mut edge: Vec<_> = stops.iter().map(|d| at(*d, o)).collect();
        edge.extend(stops.iter().rev().map(|d| at(*d, inner)));
        edge
    }

    /// How much of the stripes no widget covers, from 0 to 1.
    pub fn seen(self, w: f32, h: f32, areas: &[[f32; 4]]) -> f32 {
        const STEPS: usize = 60;
        let free = (0..STEPS).filter(|k| {
            let at = self.long() * (*k as f32 + 0.5) / STEPS as f32;
            let [x, y] = self.piece(2, at, at)[0];
            let (x, y) = (x / w * 48., y / h * 12.);
            areas
                .iter()
                .all(|a| x < a[0] || x > a[0] + a[2] || y < a[1] || y > a[1] + a[3])
        });
        free.count() as f32 / STEPS as f32
    }

    /// The stripes, with a shine that runs along them now and then.
    pub fn draw(self, w: f32, h: f32) -> El {
        let mut shape = Shape::new();
        for (i, c) in TAPE.into_iter().rev().enumerate() {
            shape = shape.fill(self.piece(i, 0., self.long()), hex(c));
        }
        let all = el().absolute(0., 0.).size(w, h).child(layer(shape, w, h));
        if !motion::on() {
            return all;
        }
        all.child(motion::layer(w, h, move |t, mut shape| {
            let long = self.long();
            for i in 0..5 {
                let part = ((t - 0.16 * i as f64).rem_euclid(8.) / 3.2) as f32;
                let middle = (part * 1.3 - 0.15) * long;
                // Small steps on both sides, so that no edge shows.
                for k in 1..=8 {
                    let half = 0.14 * long * k as f32 / 8.;
                    if middle - half < long && middle + half > 0. {
                        let piece = self.piece(i, middle - half, middle + half);
                        shape = shape.fill(piece, hex(0xFFFFFF).alpha(0.03));
                    }
                }
            }
            shape
        }))
    }
}

fn stripes(base: El, w: f32, h: f32, areas: &[[f32; 4]]) -> El {
    let bend = if h > w {
        // They only turn where it can be seen.
        let turns = strips(areas)
            .iter()
            .any(|[top, _]| *top < 11. && areas.iter().all(|a| a[1] < *top));
        Bend {
            right: w * 0.72,
            low: h * if turns { 0.985 } else { 1.3 },
            bold: w * 0.045,
        }
    } else {
        Bend {
            right: w * 0.7,
            low: h * 0.68,
            bold: h * 0.05,
        }
    };
    let base = base.fill(hex(0x2E1A12));
    // A piece that shows in a small gap looks like a mistake.
    if bend.seen(w, h, areas) < 0.3 {
        return base;
    }
    base.child(bend.draw(w, h))
}

/// A digit of seven bars, with the dark ones faintly there.
fn seven(mut shape: Shape, x: f32, y: f32, w: f32, h: f32, digit: u32, c: Color) -> Shape {
    // From the top bar clockwise, the middle one last.
    const LIT: [&[usize]; 10] = [
        &[0, 1, 2, 3, 4, 5],
        &[1, 2],
        &[0, 1, 3, 4, 6],
        &[0, 1, 2, 3, 6],
        &[1, 2, 5, 6],
        &[0, 2, 3, 5, 6],
        &[0, 2, 3, 4, 5, 6],
        &[0, 1, 2],
        &[0, 1, 2, 3, 4, 5, 6],
        &[0, 1, 2, 3, 5, 6],
    ];
    let q = w * 0.085;
    let gap = w * 0.02;
    let (left, right, top, low, mid) = (x + q, x + w - q, y + q, y + h - q, y + h / 2.);
    let flat = |y: f32| {
        let (a, b) = (left + gap, right - gap);
        vec![
            [a, y],
            [a + q, y - q],
            [b - q, y - q],
            [b, y],
            [b - q, y + q],
            [a + q, y + q],
        ]
    };
    let tall = |x: f32, a: f32, b: f32| {
        let (a, b) = (a + gap, b - gap);
        vec![
            [x, a],
            [x + q, a + q],
            [x + q, b - q],
            [x, b],
            [x - q, b - q],
            [x - q, a + q],
        ]
    };
    let bars = [
        flat(top),
        tall(right, top, mid),
        tall(right, mid, low),
        flat(low),
        tall(left, mid, low),
        tall(left, top, mid),
        flat(mid),
    ];
    for (i, bar) in bars.into_iter().enumerate() {
        let on = LIT[digit as usize % 10].contains(&i);
        shape = shape.fill(bar, if on { c } else { hex(0x2C1A10) });
    }
    shape
}

/// Glowing digits, with the stripes around them.
fn tape_clock(time: &str, date: &str, w: f32, h: f32) -> El {
    let bold = (w.min(h) * 0.045).min(w * 0.022);
    let pad = w.min(h) * 0.07;
    let band = bold * 5.;
    let (room, high) = (w - 2.4 * pad - band, h - 1.8 * pad - band);
    let digits = time.chars().filter(char::is_ascii_digit).count() as f32;
    let colons = time.matches(':').count() as f32;
    let units = digits + colons * 0.17 + (digits + colons - 1.) * 0.24;
    let small = fit(date, 500., room, high * 0.17);
    let dw = (room * 0.84 / units).min(high * 0.5 / 1.75);
    let dh = dw * 1.75;
    let ph = dh + dw * 0.8;
    let gap = high * 0.05;
    let words = small * 1.3;
    let top = pad + ((high - pad * 0.4 - ph - gap - words) / 2.).max(0.);
    let c = studio::foreground(hex(0xFFB02E));
    let edge = dw * 0.08;
    let bend = Bend {
        right: w - pad * 0.5,
        low: h - pad * 0.5,
        bold,
    };
    let mut shape = Shape::new()
        .fill(plate(pad, top, room, ph, dw * 0.24), hex(0x120906))
        .fill(
            plate(
                pad + edge,
                top + edge,
                room - 2. * edge,
                ph - 2. * edge,
                dw * 0.17,
            ),
            hex(0x1C0E09),
        );
    let mut x = pad + (room - units * dw) / 2.;
    let y = top + (ph - dh) / 2.;
    for mark in time.chars() {
        if let Some(digit) = mark.to_digit(10) {
            shape = seven(shape, x, y, dw, dh, digit, c);
            x += dw * 1.24
        } else {
            let d = dw * 0.17;
            shape = shape
                .fill(quad(x, y + dh * 0.27, d, d), c)
                .fill(quad(x, y + dh * 0.63, d, d), c);
            x += dw * 0.41
        }
    }
    el().size(w, h)
        .fill(hex(0x2E1A12))
        .child(bend.draw(w, h))
        .child(canvas(shape).absolute(0., 0.).size(w, h))
        .child(
            row()
                .absolute(pad, top + ph + gap)
                .size(room, words)
                .center_y()
                .child(
                    text(date.to_owned())
                        .font(studio::font(small, 500.))
                        .color(studio::foreground(ink(0.99))),
                ),
        )
        .a11y_label_only(format!("{time}, {date}"))
}

/// The meter of an old amplifier.
fn needle(v: Values, i: usize, r: &Reading, w: f32, h: f32) -> El {
    let room = w * 0.9;
    let Some(part) = &r.part else {
        let size = (h * 0.3).min(w * 0.3);
        return col()
            .center()
            .child(r.number(v, size, 500., room))
            .child(r.caption(size * 0.5, room));
    };
    let k = (w * 0.86 / 132.).min(h * 0.6 / 122.);
    let size = (h * 0.17).min(w * 0.24);
    let (cx, cy) = (66. * k, 112. * k);
    let at = move |t: f32, r: f32| {
        let a = (-43. + 86. * t).to_radians();
        [cx + r * k * a.sin(), cy - r * k * a.cos()]
    };
    let arc = |from: f32, to: f32, bold: f32| -> Vec<[f32; 2]> {
        let edge = |r: f32| (0..=20).map(move |j| (from + (to - from) * j as f32 / 20., r));
        let back = edge(74. - bold / 2.).rev();
        edge(74. + bold / 2.)
            .chain(back)
            .map(|(t, r)| at(t, r))
            .collect()
    };
    let (dark, paper) = (hex(0x2E1A12), hex(0xFFE6A8));
    let mut face = Shape::new()
        .fill(plate(0., 0., 132. * k, 122. * k, 10. * k), hex(0x120906))
        .fill(plate(6. * k, 6. * k, 120. * k, 94. * k, 6. * k), paper)
        .fill(arc(0., 1., 2.6), dark);
    if r.guides.is_empty() {
        face = face.fill(arc(0.75, 1., 8.), hex(TAPE[1]));
    }
    for (j, &(limit, c)) in r.guides.iter().enumerate() {
        let end = r.guides.get(j + 1).map_or(1., |g| g.0).max(limit);
        face = face.fill(arc(limit, end, 8.), c);
    }
    for j in 0..=10 {
        let t = j as f32 / 10.;
        let long = if j % 5 == 0 { 86. } else { 82. };
        face = face.stroke_with(
            vec![at(t, 74.), at(t, long)],
            false,
            1.8 * k,
            LineCap::Butt,
            dark,
        );
    }
    // A needle in a color of its own, as long as it can be seen on the scale.
    let c = own(r, i == 0, dark);
    let c = if contrast(c, paper) > 2. { c } else { dark };
    let bold = 3. * k * line_scale();
    let (fw, fh) = (132. * k, 122. * k);
    let hand = part.layer(fw, fh, move |t, part, shape| {
        let part = tremble(part, t, i);
        shape.stroke_with(
            vec![at(part, 12.), at(part, 79.)],
            false,
            bold,
            LineCap::Butt,
            c,
        )
    });
    let foot = Shape::new()
        .fill(plate(0., 98. * k, 132. * k, 24. * k, 9. * k), hex(0x120906))
        .fill(disc(cx, 108. * k, 5.5 * k), hex(0x5A3422));
    col()
        .center()
        .child(
            el().size(fw, fh)
                .mb(h * 0.02)
                .child(canvas(face).absolute(0., 0.).size(fw, fh))
                .child(hand)
                .child(canvas(foot).absolute(0., 0.).size(fw, fh)),
        )
        .child(r.number(v, size, 500., room))
        .child(r.caption(size * 0.6, room))
}

/// A cassette whose tape runs from the left reel to the right one.
fn tape(k: f32, played: f32, plays: bool) -> El {
    let (w, h) = (276. * k, 178. * k);
    let round = |x: f32, y: f32, w: f32, h: f32, r: f32| plate(x * k, y * k, w * k, h * k, r * k);
    let (dark, cream) = (hex(0x150B07), hex(0xF6E6C6));
    let mut shape = Shape::new()
        .fill(round(0., 0., 276., 178., 12.), dark)
        .fill(round(16., 14., 244., 112., 7.), cream);
    for (i, c) in TAPE.into_iter().skip(1).enumerate() {
        let y = (94. + 7. * i as f32) * k;
        shape = shape.fill(quad(16. * k, y, 244. * k, 7.3 * k), hex(c));
    }
    for y in [30., 42.] {
        shape = shape.fill(quad(32. * k, y * k, 212. * k, 1.6 * k), hex(0xA88466));
    }
    shape = shape.fill(round(66., 56., 144., 54., 27.), dark);
    // What one reel loses, the other gains.
    let reel = |share: f32| (14f32.powi(2) + (25f32.powi(2) - 14f32.powi(2)) * share).sqrt();
    let played = played.clamp(0., 1.);
    for (x, share) in [(93., 1. - played), (183., played)] {
        let (x, y) = (x * k, 83. * k);
        shape = shape
            .fill(disc(x, y, reel(share) * k), hex(0x5A3422))
            .fill(disc(x, y, 12. * k), cream);
        shape = shape.fill(disc(x, y, 5.5 * k), dark);
    }
    let spokes = move |t: f64, mut shape: Shape| {
        // A full reel turns slower than an empty one.
        for (x, share) in [(93., 1. - played), (183., played)] {
            let turn = (t * 1.6 / (0.6 + share as f64)).rem_euclid(std::f64::consts::TAU);
            for a in 0..6 {
                let a = (60. * a as f32).to_radians() - turn as f32;
                let at = |r: f32| [(x + r * a.sin()) * k, (83. - r * a.cos()) * k];
                shape =
                    shape.stroke_with(vec![at(5.), at(11.)], false, 3. * k, LineCap::Butt, dark);
            }
        }
        shape
    };
    let spokes = if plays {
        motion::layer(w, h, spokes)
    } else {
        canvas(spokes(0., Shape::new())).absolute(0., 0.).size(w, h)
    };
    let foot = [[60., 178.], [74., 142.], [202., 142.], [216., 178.]];
    shape = shape
        .fill(foot.map(|[x, y]| [x * k, y * k]).to_vec(), hex(0x2A1710))
        .fill(disc(98. * k, 162. * k, 5. * k), cream)
        .fill(disc(178. * k, 162. * k, 5. * k), cream);
    el().size(w, h)
        .child(canvas(shape).absolute(0., 0.).size(w, h))
        .child(spokes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stripes_count_only_where_they_show() {
        let bend = Bend {
            right: 896.,
            low: 272.,
            bold: 20.,
        };
        let seen = |areas: &[[f32; 4]]| bend.seen(1280., 400., areas);
        assert_eq!(seen(&[]), 1.);
        assert_eq!(seen(&[[0., 0., 48., 12.]]), 0.);
        // One small gap shows a corner and no more.
        let gap = [[0., 0., 30., 6.], [0., 6., 30., 6.], [33., 0., 15., 12.]];
        assert!(seen(&gap) < 0.3);
    }
}
