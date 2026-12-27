//! Yellow plates with cut corners, and a signal that slips.
use margo_themes_base::prelude::*;

/// The yellow and the black of Night market.
const NEON: u32 = 0xF8E21A;

const TAR: u32 = 0x101014;

pub struct NightMarket;

impl Design for NightMarket {
    fn name(&self) -> &'static str {
        "Night market"
    }

    fn sign(&self) -> u32 {
        NEON
    }

    fn colors(&self) -> [u32; 3] {
        [NEON, TAR, TAR]
    }

    fn second(&self, scene: Scene) -> Color {
        hex(if scene.fore == hex(TAR) {
            0xC8102E
        } else {
            0x41E7F2
        })
    }

    fn fonts(&self) -> &'static [&'static str] {
        &["Agency FB", "Bahnschrift"]
    }

    fn backdrop(&self, base: El, w: f32, h: f32, _: &[[f32; 4]]) -> El {
        hazard(base, w, h)
    }

    fn at(&self, mut scene: Scene, kind: usize, _: usize, _: [f32; 4]) -> Scene {
        // Sensors and volumes lie on the yellow, everything else on a black plate.
        if !matches!(kind, kinds::SENSORS | kinds::SENSOR_VALUES | kinds::MIXER) {
            [scene.ground, scene.fore, scene.accent] = [TAR, 0xFFFFFF, 0xFF3B4E].map(hex);
        }
        scene
    }

    fn boxed(&self, scene: Scene) -> bool {
        scene.ground == hex(TAR)
    }

    fn square(&self) -> bool {
        true
    }

    fn gap(&self) -> f32 {
        0.09
    }

    fn card(&self, scene: Scene, base: El, w: f32, h: f32, u: f32) -> El {
        if scene.ground != hex(TAR) {
            return base;
        }
        let plate = cut(w, h, corner(w, h, u) * 0.8);
        base.child(
            canvas(Shape::new().fill(plate, scene.ground))
                .absolute(0., 0.)
                .size(w, h),
        )
    }

    fn sensors(&self, v: Values, list: &[Reading], w: f32, h: f32, u: f32) -> El {
        let drawn = grid(list, w, h, 3.2, |i, r, w, h| slashes(v, i, r, w, h));
        card(w, h, u, drawn)
    }

    fn clock(&self, stamp: &Stamp, w: f32, h: f32) -> Option<El> {
        Some(glitch(&stamp.time, &stamp.date, w, h))
    }

    fn slider(&self, rail: &Rail) -> Option<Shape> {
        let &Rail {
            w, bar, x, y, c, ..
        } = rail;
        let mut shape = Shape::new();
        let bold = bar * 0.86;
        let to = (x + bar / 2.).min(w);
        shape = shape
            .fill(slash(0., y - bold / 2., w, bold, true), dimmed(0.2))
            .fill(slash(0., y - bold / 2., to, bold, true), c);

        Some(shape)
    }

    fn key(&self, d: f32, primary: bool) -> Option<(El, Color)> {
        let c = if primary { hex(0xFF3B4E) } else { dimmed(0.16) };
        let mark = if primary { hex(TAR) } else { ink(0.99) };
        Some((cap(d, Shape::new().fill(cut(d, d, d * 0.22), c)), mark))
    }

    fn picture(&self, w: f32, h: f32, _: f32, _: bool) -> Option<(El, f32, bool)> {
        let wide = (w * 0.3).min(h * 0.9);
        Some((skyline(wide, h), wide, false))
    }
}

/// Yellow with a warning strip along the lower edge that moves on slowly.
fn hazard(base: El, w: f32, h: f32) -> El {
    let high = h * 0.032;
    let strip = motion::layer(w, h, move |t, mut shape| {
        let mut x = -2. * high + (t * (high * 0.45) as f64).rem_euclid(2. * high as f64) as f32;
        while x < w {
            let bar = [
                [x, h],
                [x + high, h - high],
                [x + 2. * high, h - high],
                [x + high, h],
            ];
            shape = shape.fill(bar.map(|[x, y]| [x.clamp(0., w), y]).to_vec(), hex(TAR));
            x += 2. * high;
        }
        shape
    });
    base.fill(hex(NEON)).child(strip)
}

/// A bar with a slanted end, or with two.
fn slash(x: f32, y: f32, w: f32, h: f32, straight: bool) -> Vec<[f32; 2]> {
    let lean = (h * 0.42).min(w);
    let start = if straight { 0. } else { lean };
    vec![
        [x + start, y],
        [x + w, y],
        [x + w - lean, y + h],
        [x, y + h],
    ]
}

/// The ground of the widget, `t` of the way to its text.
fn dimmed(t: f32) -> Color {
    now().map_or(ink(0.4), |scene| mix(scene.ground, scene.fore, t))
}

/// A large number beside a row of slanted bars.
fn slashes(v: Values, i: usize, r: &Reading, w: f32, h: f32) -> El {
    let room = w * 0.9;
    let Some(part) = &r.part else {
        let size = (h * 0.5).min(room * 0.24);
        return row()
            .w(room)
            .center_y()
            .gap(size * 0.4)
            .child(r.number(v, size, 700., room * 0.5))
            .child(r.caption(size * 0.5, room * 0.45));
    };
    let size = (h * 0.62).min(room * 0.24);
    let side = room * 0.32;
    let long = room - side;
    let high = size * 0.36 * line_scale().min(1.4);
    let n = ((long / (high * 0.62)).round() as usize).clamp(8, 20);
    let step = long / n as f32;
    let (c, dark) = (own(r, i == 0, ink(0.99)), dimmed(0.2));
    let guides = r.guides.clone();
    let bars = part.shape(long, high * 1.35, move |v, mut shape| {
        let lit = (v[0] * n as f32).round() as usize;
        for j in 0..n {
            let left = j as f32 * step;
            shape = shape.fill(
                slash(left, 0., step * 1.02, high, false),
                if j < lit { c } else { dark },
            );
            let guide = guides
                .iter()
                .find(|g| ((g.0 * n as f32) as usize).min(n - 1) == j);
            if let Some(&(_, c)) = guide {
                shape = shape.fill(quad(left, high * 1.12, step * 0.7, high * 0.2), c)
            }
        }
        shape
    });
    row()
        .w(room)
        .center_y()
        .child(row().w(side).child(r.number(v, size, 700., side * 0.92)))
        .child(
            col()
                .w(long)
                .gap(size * 0.08)
                .child(r.caption(size * 0.42, long))
                .child(bars),
        )
}

/// The time as if the signal slips, over a red strip with the date.
fn glitch(time: &str, date: &str, w: f32, h: f32) -> El {
    let c = w.min(h) * 0.09;
    let low = h * 0.77;
    let step = h * 0.045;
    let gap = h * 0.025;
    let knee = w * 0.4;
    let (cyan, red) = (hex(0x41E7F2), hex(0xFF3B4E));
    let plates = Shape::new()
        .fill(
            vec![
                [0., 0.],
                [w - c, 0.],
                [w, c],
                [w, low - step],
                [knee + step, low - step],
                [knee, low],
                [0., low],
            ],
            hex(TAR),
        )
        .fill(
            vec![
                [0., low + gap],
                [knee + gap * 0.42, low + gap],
                [knee + step + gap * 0.42, low - step + gap],
                [w, low - step + gap],
                [w, h - c],
                [w - c, h],
                [0., h],
            ],
            red,
        );
    let high = low - step;
    let size = fit(time, 700., w * 0.84, high * 0.92);
    let slip = size * 0.035;
    let words = |dx: f32, c: Color| {
        row().absolute(dx, 0.).size(w, high).center().child(
            text(time.to_owned())
                .font(studio::font(size, 700.))
                .color(c),
        )
    };
    // The same words twice, cut in two, with the lower part a little to the side.
    let split = high * 0.55;
    let half = |top: f32, tall: f32, dx: f32| {
        el().absolute(0., top).size(w, tall).clip_rounded(0.).child(
            el().absolute(dx, -top)
                .size(w, high)
                .child(words(-slip, red))
                .child(words(slip, cyan))
                .child(words(0., studio::foreground(hex(NEON)))),
        )
    };
    let strip = h - low - gap;
    let small = fit(date, 700., w * 0.83, strip * 0.74);
    // Every few seconds the signal breaks up for a moment.
    let noise = motion::layer(w, high, move |t, mut shape| {
        let turn = t / 5.5;
        let moment = turn.fract() * 5.5;
        if !(4.9..5.3).contains(&moment) {
            return shape;
        }
        let step = turn as u32 * 97 + (moment * 14.) as u32 * 7;
        for (i, c) in [hex(TAR), red, hex(TAR), cyan, hex(NEON)]
            .into_iter()
            .enumerate()
        {
            let n = step + 13 * i as u32;
            let (x, y) = (
                w * (0.08 + 0.5 * motion::chance(n)),
                high * (0.2 + 0.58 * motion::chance(n + 1)),
            );
            let wide = w * (0.12 + 0.28 * motion::chance(n + 2));
            let tall = size * (0.02 + 0.05 * motion::chance(n + 3));
            shape = shape.fill(quad(x, y, wide.min(w * 0.94 - x), tall), c);
        }
        shape
    });
    el().size(w, h)
        .child(canvas(plates).absolute(0., 0.).size(w, h))
        .child(half(0., split, 0.))
        .child(half(split, high - split, slip * 1.5))
        .child(noise)
        .child(
            row()
                .absolute(w * 0.055, low + gap)
                .size(w * 0.9, strip)
                .center_y()
                .child(
                    text(date.to_owned())
                        .font(studio::font(small, 700.))
                        .color(hex(TAR)),
                ),
        )
        .a11y_label_only(format!("{time}, {date}"))
}

/// Towers with a few lit windows. They stand on the lower edge of the plate.
fn skyline(w: f32, h: f32) -> El {
    let k = w / 172.;
    let towers = [
        (0., 22., 62.),
        (25., 30., 92.),
        (58., 20., 50.),
        (81., 34., 116.),
        (118., 22., 72.),
        (143., 29., 44.),
    ];
    let picture = motion::layer(w, h, move |t, mut shape| {
        for (n, (x, wide, high)) in towers.into_iter().enumerate() {
            let top = h - high * k;
            shape = shape.fill(quad(x * k, top, wide * k, high * k), hex(0x2A2D42));
            for j in 0..(high / 11.) as usize {
                let c = [0x41E7F2, 0xFF3B4E, 0x7A5CFF][(j + n) % 3];
                let across = if (j + n) % 2 == 0 { 4. } else { wide - 9. };
                let y = top + (7. + 11. * j as f32) * k;
                // Lights go out and on again.
                let n = (n * 16 + j) as u32;
                let hour = (t / 3. + 0.29 * n as f64) as u32;
                if t == 0. || motion::chance(hour * 53 + n) < 0.72 {
                    shape = shape.fill(quad((x + across) * k, y, 5. * k, 4. * k), hex(c));
                }
            }
        }
        shape
    });
    // The plate reaches a little further down than the player.
    el().size(w, h).offset(0., h * 0.074).child(picture)
}
