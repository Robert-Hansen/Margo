//! Fields of plain colour that touch each other.
use margo_themes_base::prelude::*;

const RED: u32 = 0xDC3B26;

const BLUE: u32 = 0x1D4E9E;

const YELLOW: u32 = 0xF5B81C;

const CREAM: u32 = 0xF2EADB;

const BLACK: u32 = 0x161616;

/// Ground, text and accent of a block.
pub const CYCLE: [[u32; 3]; 5] = [
    [BLUE, 0xFFFFFF, YELLOW],
    [YELLOW, BLACK, BLUE],
    [RED, 0xFFFFFF, CREAM],
    [BLACK, CREAM, RED],
    [CREAM, BLACK, RED],
];

pub struct Blocks;

impl Design for Blocks {
    fn name(&self) -> &'static str {
        "Blocks"
    }

    fn sign(&self) -> u32 {
        YELLOW
    }

    fn colors(&self) -> [u32; 3] {
        [CREAM, BLACK, RED]
    }

    fn second(&self, scene: Scene) -> Color {
        scene.fore
    }

    fn fonts(&self) -> &'static [&'static str] {
        &["Tw Cen MT", "Century Gothic", "Bahnschrift"]
    }

    fn backdrop(&self, base: El, w: f32, h: f32, areas: &[[f32; 4]]) -> El {
        let base = base.fill(hex(CREAM));
        if areas.is_empty() {
            return base;
        }
        base.child(layer(pattern(areas, w / 48., h / 12.), w, h))
    }

    fn at(&self, scene: Scene, kind: usize, i: usize, _: [f32; 4]) -> Scene {
        match kind {
            kinds::CLOCK | kinds::CLOCK_FACE => scene,
            kinds::NOW_PLAYING | kinds::MUSIC | kinds::LYRICS => block(scene, 3),
            _ => block(scene, i),
        }
    }

    fn shade(&self, scene: Scene, l: f32) -> Color {
        scene.grey(l, false)
    }

    fn boxed(&self, _: Scene) -> bool {
        true
    }

    fn square(&self) -> bool {
        true
    }

    /// The blocks touch, so a widget takes back the margin around it.
    fn gap(&self) -> f32 {
        -0.17
    }

    fn card(&self, scene: Scene, base: El, _: f32, _: f32, _: f32) -> El {
        base.fill(scene.ground)
    }

    fn sensors(&self, v: Values, list: &[Reading], w: f32, h: f32, _: f32) -> El {
        pies(v, list, w, h, now().map_or(0, |scene| scene.turn))
    }

    fn clock(&self, stamp: &Stamp, w: f32, h: f32) -> Option<El> {
        Some(poster(stamp, w, h))
    }
}

fn block(mut scene: Scene, n: usize) -> Scene {
    [scene.ground, scene.fore, scene.accent] = CYCLE[n % CYCLE.len()].map(hex);
    scene
}

/// Quarters of a circle where no widget is, so that a gap looks like a part of the poster.
/// A cell is `cw` by `ch`.
fn pattern(areas: &[[f32; 4]], cw: f32, ch: f32) -> Shape {
    const PAIRS: [[u32; 2]; 4] = [[BLACK, RED], [BLUE, YELLOW], [RED, CREAM], [YELLOW, BLACK]];
    let mut shape = Shape::new();
    let mut n = 0;
    for [x, y, w, h] in holes(areas) {
        let (x, y, w, h) = (x * cw, y * ch, w * cw, h * ch);
        if w.min(h) < 1.5 * ch {
            shape = shape.fill(quad(x, y, w + 0.5, h + 0.5), hex(BLACK));
            continue;
        }
        // As many as fit, and as close to a square as they can be.
        let side = w.min(h).clamp(1., 4. * ch);
        let [across, down] = [w, h].map(|long| (long / side).round().max(1.));
        let (tw, th) = (w / across, h / down);
        for i in 0..(across * down) as usize {
            let (col, row) = (i % across as usize, i / across as usize);
            let (left, top) = (x + col as f32 * tw, y + row as f32 * th);
            let [ground, own] = PAIRS[n % PAIRS.len()].map(hex);
            // The corner that the circle is around.
            let (a, b) = [(0., 0.), (1., 1.), (1., 0.), (0., 1.)][(n + row) % 4];
            let mut part = vec![[left + a * tw, top + b * th]];
            part.extend((0..=24).map(|k| {
                let (sin, cos) = (PI / 2. * k as f32 / 24.).sin_cos();
                let from = |corner: f32, far: f32| if corner > 0. { 1. - far } else { far };
                [left + from(a, cos) * tw, top + from(b, sin) * th]
            }));
            shape = shape
                .fill(quad(left, top, tw + 0.5, th + 0.5), ground)
                .fill(part, own);
            n += 1;
        }
    }
    shape
}

/// Blocks of colour with a pie each.
fn pies(v: Values, list: &[Reading], w: f32, h: f32, turn: usize) -> El {
    let n = list.len().max(1) as f32;
    let cw = w / n;
    let mut line = row().size(w, h);
    for (j, r) in list.iter().enumerate() {
        let scene = block(
            Scene::new(Theme(&Blocks)),
            if j == 3 { 3 } else { (turn + j) % 3 },
        );
        line = line.child(within(Some(scene), || {
            let tall = h > cw * 1.15;
            let pad = cw.min(h) * 0.1;
            let words = |size: f32, room: f32| {
                col()
                    .child(r.number(v, size, 700., room))
                    .child(r.caption(size * 0.46, room))
            };
            let pane = el().size(cw, h).fill(scene.ground);
            let Some(part) = &r.part else {
                let size = (cw * 0.36).min(h * 0.34);
                return pane.center().child(words(size, cw - 2. * pad));
            };
            let d = if tall {
                (cw * 0.8).min(h * 0.44)
            } else {
                (h - 2. * pad).min(cw * 0.42)
            };
            let c =
                r.graphic
                    .or_else(studio::local_accent)
                    .unwrap_or(if scene.fore == hex(BLACK) {
                        scene.fore
                    } else {
                        hex(CREAM)
                    });
            let rest = if scene.ground == hex(BLACK) {
                ink(0.36)
            } else {
                mix(scene.ground, hex(0), 0.3)
            };
            let guides = r.guides.clone();
            let pie = part.shape(d, d, move |v, pie| {
                let part = v[0];
                let mut pie = pie.fill(disc(d / 2., d / 2., d / 2.), rest);
                if part > 0.002 {
                    let steps = (part * 72.).ceil().max(2.) as usize;
                    let edge = (0..=steps).map(|k| {
                        let a = TAU * part.min(0.9999) * k as f32 / steps as f32;
                        [d / 2. * (1. + a.sin()), d / 2. * (1. - a.cos())]
                    });
                    pie = pie.fill(
                        std::iter::once([d / 2., d / 2.])
                            .chain(edge)
                            .collect::<Vec<_>>(),
                        c,
                    )
                }
                for &(limit, c) in &guides {
                    let a = TAU * limit;
                    let at = |r: f32| [d / 2. + r * a.sin(), d / 2. - r * a.cos()];
                    pie = pie.stroke_with(
                        vec![at(d * 0.36), at(d * 0.5)],
                        false,
                        d * 0.035,
                        LineCap::Butt,
                        c,
                    )
                }
                pie
            });
            if tall {
                let size = (cw * 0.34).min(h * 0.19);
                pane.child(
                    col()
                        .absolute(0., 0.)
                        .size(cw, h)
                        .px(pad)
                        .justify_center()
                        .gap(h * 0.05)
                        .child(row().w_full().justify_center().child(pie))
                        .child(words(size, cw - 2. * pad)),
                )
            } else {
                let room = cw - d - 3. * pad;
                pane.child(
                    row()
                        .absolute(0., 0.)
                        .size(cw, h)
                        .px(pad)
                        .center_y()
                        .gap(pad)
                        .child(pie)
                        .child(words((room * 0.42).min(h * 0.34), room)),
                )
            }
        }))
    }
    line
}

/// The time as large as it fits, over a band with the date.
fn poster(stamp: &Stamp, w: f32, h: f32) -> El {
    let Stamp { time, date, .. } = stamp;
    let band = h / 3.;
    let top = h - band;
    let fit = |t: &str, weight: f32, room: f32, high: f32| {
        let (tw, th) = rune_text::measure(t, &[], studio::font(100., weight), None);
        100. * (room / tw.max(1.)).min(high / th.max(1.))
    };
    // The same width for every time, so the digits stay put.
    let sample: String = time
        .chars()
        .map(|c| if c.is_ascii_digit() { '0' } else { c })
        .collect();
    let size = fit(&sample, 640., w * 0.9, top * 1.12);
    let room = w - band * 1.25 - h * 0.09;
    let small = fit(date, 540., room, band * 0.36);
    let c = studio::local_accent().unwrap_or(hex(RED));
    let mut quarter = vec![[band, band]];
    quarter.extend((0..=24).map(|k| {
        let a = PI / 2. * k as f32 / 24.;
        [band * (1. - a.cos()), band * (1. - a.sin())]
    }));
    col()
        .size(w, h)
        .fill(hex(CREAM))
        .child(
            el().size(w, top).center().child(
                text(time)
                    .font(studio::font(size, 640.))
                    .color(studio::foreground(hex(BLACK))),
            ),
        )
        .child(
            row()
                .size(w, band)
                .center_y()
                .pl(h * 0.09)
                .fill(hex(BLACK))
                .child(text(date).font(studio::font(small, 540.)).color(hex(CREAM)))
                .child(
                    el().absolute(w - band, 0.)
                        .size(band, band)
                        .clip_rounded(0.)
                        .child(motion::layer(band, band, move |t, shape| {
                            // From one corner to the next, with a rest in between.
                            let step = t / 9.;
                            let part = ((step.fract() as f32 - 0.86) / 0.14).max(0.);
                            let ease = part * part * (3. - 2. * part);
                            let turn = (step.floor().rem_euclid(4.) as f32 + ease) * PI / 2.;
                            let (sin, cos) = turn.sin_cos();
                            let m = band / 2.;
                            let turned = quarter.iter().map(|[x, y]| {
                                let (x, y) = (x - m, y - m);
                                [m + x * cos - y * sin, m + x * sin + y * cos]
                            });
                            shape.fill(turned.collect::<Vec<_>>(), c)
                        })),
                ),
        )
}
