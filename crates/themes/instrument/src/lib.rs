//! The dials of a cockpit, light by day and dark with orange light by night.
use margo_themes_base::prelude::*;

/// The colours that take the place of others at night.
const NIGHT: [(u32, u32); 8] = [
    (0xC3CBC6, 0x1A201D),
    (0xF6F7F4, 0x262E2A),
    (0xFBFCFA, 0x262E2A),
    (0x14201B, 0xF1F3EE),
    (0x98A49D, 0x0B0E0C),
    (0xDFE4E0, 0x39443E),
    (0x2A3A33, 0x39443E),
    (0xFFC400, 0xE8820C),
];

pub struct Instrument;

impl Design for Instrument {
    fn name(&self) -> &'static str {
        "Instrument"
    }

    fn old_names(&self) -> &'static [&'static str] {
        &["Instrument night"]
    }

    fn sign(&self) -> u32 {
        0xC3CBC6
    }

    fn colors(&self) -> [u32; 3] {
        [0xF6F7F4, 0x14201B, 0x1F5C45]
    }

    fn second(&self, scene: Scene) -> Color {
        hex(if scene.sky.sun() { 0xA87400 } else { 0x8FD0B0 })
    }

    /// It changes at once, because halfway the text would be as grey as the ground.
    fn under(&self, mut scene: Scene) -> Scene {
        if !scene.sky.sun() {
            [scene.ground, scene.fore, scene.accent] = [0x262E2A, 0xF1F3EE, 0xE8820C].map(hex)
        }
        scene
    }

    fn dye(&self, scene: Scene, rgb: u32) -> Color {
        let night = NIGHT.iter().find(|c| !scene.sky.sun() && c.0 == rgb);
        hex(night.map_or(rgb, |c| c.1))
    }

    fn fonts(&self) -> &'static [&'static str] {
        &["Bahnschrift"]
    }

    fn backdrop(&self, base: El, _: f32, _: f32, _: &[[f32; 4]]) -> El {
        base.fill(dye(0xC3CBC6))
    }

    fn gap(&self) -> f32 {
        0.09
    }

    fn card(&self, scene: Scene, base: El, _: f32, _: f32, u: f32) -> El {
        base.radius(20. * u).fill(scene.ground)
    }

    fn sensors(&self, v: Values, list: &[Reading], w: f32, h: f32, u: f32) -> El {
        let drawn = grid(list, w, h, 0.95, |i, r, w, h| dial(v, i, r, w, h));
        // The dials lie straight on the panel.
        if list.iter().all(|r| r.part.is_some()) {
            drawn
        } else {
            card(w, h, u, drawn)
        }
    }

    fn clock(&self, stamp: &Stamp, w: f32, h: f32) -> Option<El> {
        let Stamp { time, date, .. } = stamp;
        let accent = studio::local_accent();
        use chrono::Timelike;

        let t = clock();
        let d = w.min(h) * 0.96;
        let (c, k) = (d / 2., d / 320.);
        let white = dye(0xF6F7F4);
        let dark = dye(0x14201B);
        let mut face = Shape::new()
            .fill(disc(c, c + 2. * k, 158. * k), dye(0x98A49D))
            .fill(disc(c, c, 158. * k), dye(0x2A3A33))
            .fill(disc(c, c, 150. * k), dark);
        for j in 0..60 {
            let long = j % 5 == 0;
            let a = 6. * j as f32;
            face = face.stroke_with(
                vec![
                    polar(c, 141. * k, a),
                    polar(c, if long { 120. } else { 133. } * k, a),
                ],
                false,
                if long { 5. } else { 1.6 } * k,
                LineCap::Butt,
                white,
            );
        }
        let mark = accent.unwrap_or(dye(0xFFC400));
        // A sweeping hand for the seconds, as station clocks have it.
        let sweeps = motion::on();
        let seconds = sweeps || stamp.seconds;
        let hands = motion::layer(d, d, move |_, mut shape| {
            let t = clock();
            let part = if sweeps {
                t.nanosecond() as f32 / 1e9
            } else {
                0.
            };
            let second = t.second() as f32 + part.min(1.);
            let minute = t.minute() as f32 + second / 60.;
            let hour = (t.hour() % 12) as f32 + minute / 60.;
            let mut list = vec![
                (30. * hour, 78., 10., white),
                (6. * minute, 116., 7., white),
            ];
            if seconds {
                list.push((6. * second, 122., 3., mark))
            }
            for (a, long, bold, color) in list {
                shape = shape.stroke_with(
                    vec![polar(c, 20. * k, a + 180.), polar(c, long * k, a)],
                    false,
                    bold * k,
                    LineCap::Round,
                    color,
                );
            }
            shape.fill(disc(c, c, 9. * k), mark)
        });
        // Words in a color of their own have to be seen on the face.
        let words = studio::foreground(white);
        let words = if contrast(words, dark) > 2. {
            words
        } else {
            white
        };
        let short = if stamp.words {
            t.written(t!("dates-short-day"))
        } else {
            t.written(t!("dates-day-month-numbers"))
        };
        Some(
            el().size(w, h)
                .center()
                .label(format!("{time}, {date}"))
                .child(
                    el().size(d, d)
                        .child(canvas(face).absolute(0., 0.).size(d, d))
                        .child(
                            row()
                                .absolute(0., d * 0.66)
                                .size(d, d * 0.1)
                                .center()
                                .child(text(short).font(studio::font(d * 0.07, 600.)).color(words)),
                        )
                        .child(hands),
                ),
        )
    }

    fn slider(&self, rail: &Rail) -> Option<Shape> {
        let &Rail { bar, x, y, end, .. } = rail;
        let mut shape = Shape::new();
        for j in 0..=40 {
            let x = bar / 2. + (end - bar / 2.) * j as f32 / 40.;
            let long = j % 10 == 0;
            shape = shape.stroke_with(
                vec![
                    [x, y - bar * 0.34],
                    [x, y + bar * if long { 0.34 } else { 0. }],
                ],
                false,
                bar * if long { 0.06 } else { 0.03 },
                LineCap::Butt,
                dye(0x14201B),
            );
        }
        shape = shape
            .fill(
                quad(x - bar * 0.12, y - bar * 0.5, bar * 0.24, bar),
                dye(0x14201B),
            )
            .fill(
                quad(x - bar * 0.06, y - bar * 0.44, bar * 0.12, bar * 0.88),
                dye(0xFFC400),
            );

        Some(shape)
    }
}

/// A round gauge with a needle.
fn dial(v: Values, i: usize, r: &Reading, w: f32, h: f32) -> El {
    let Some(part) = &r.part else {
        let size = (h * 0.3).min(w * 0.3);
        return col()
            .center()
            .child(r.number(v, size, 620., w * 0.84))
            .child(r.caption(size * 0.5, w * 0.84));
    };
    let caption = (h * 0.12).min(w * 0.13);
    let d = (w * 0.9).min(h * 0.92 - caption * 1.5);
    let k = d / 160.;
    let c = d / 2.;
    let dark = dye(0x14201B);
    let bold = line_scale();
    let mut face = Shape::new()
        .fill(disc(c, c + 1.5 * k, 78.5 * k), dye(0x98A49D))
        .fill(disc(c, c, 78.5 * k), dye(0xDFE4E0))
        .fill(disc(c, c, 73. * k), dye(0xFBFCFA));
    let angle = |t: f32| -135. + 270. * t;
    let arc = |from: f32, to: f32, r: f32| -> Vec<[f32; 2]> {
        (0..=24)
            .map(|j| polar(c, r * k, angle(from + (to - from) * j as f32 / 24.)))
            .collect()
    };
    if r.guides.is_empty() {
        face = face.stroke_with(
            arc(0.8, 1., 62.),
            false,
            10. * k,
            LineCap::Butt,
            dye(0xFFC400),
        );
    }
    for (j, &(limit, color)) in r.guides.iter().enumerate() {
        let end = r.guides.get(j + 1).map_or(1., |g| g.0);
        face = face.stroke_with(
            arc(limit, end.max(limit), 62.),
            false,
            10. * k,
            LineCap::Butt,
            color,
        );
    }
    for j in 0..=40 {
        let long = j % 4 == 0;
        let a = angle(j as f32 / 40.);
        face = face.stroke_with(
            vec![
                polar(c, 67. * k, a),
                polar(c, if long { 55. } else { 61. } * k, a),
            ],
            false,
            if long { 2.4 } else { 1.2 } * k,
            LineCap::Butt,
            dark,
        );
    }
    let needle = own(r, i == 0, dark);
    let hand = part.layer(d, d, move |t, part, shape| {
        let a = -135. + 270. * tremble(part, t, i);
        shape
            .stroke_with(
                vec![polar(c, 14. * k, a + 180.), polar(c, 58. * k, a)],
                false,
                4.5 * k * bold,
                LineCap::Round,
                needle,
            )
            .fill(disc(c, c, 8. * k), needle)
    });
    col()
        .center()
        .gap(caption * 0.25)
        .child(
            el().size(d, d)
                .child(canvas(face).absolute(0., 0.).size(d, d))
                .child(hand)
                .child(
                    row()
                        .absolute(0., d * 0.7)
                        .size(d, d * 0.2)
                        .center()
                        .child(r.number(v, d * 0.15, 680., d * 0.46)),
                ),
        )
        .child(r.caption(caption, w * 0.94))
}
