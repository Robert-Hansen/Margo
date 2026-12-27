//! A map of the sky on old paper.
use margo_themes_base::prelude::*;

pub struct StarChart;

impl Design for StarChart {
    fn name(&self) -> &'static str {
        "Star chart"
    }

    fn sign(&self) -> u32 {
        0xEBC77F
    }

    fn colors(&self) -> [u32; 3] {
        [0x0B3140, 0xF3EAD6, 0xEBC77F]
    }

    fn second(&self, _scene: Scene) -> Color {
        hex(0x8FD0DA)
    }

    fn fonts(&self) -> &'static [&'static str] {
        &["Palatino Linotype", "Cambria"]
    }

    fn backdrop(&self, base: El, w: f32, h: f32, _: &[[f32; 4]]) -> El {
        atlas(base, w, h)
    }

    fn card(&self, scene: Scene, base: El, w: f32, h: f32, u: f32) -> El {
        base.child(
            el().absolute(14. * u, 14. * u)
                .size((w - 28. * u).max(0.), (h - 28. * u).max(0.))
                .fill(scene.ground.alpha(0.72)),
        )
    }

    fn sensors(&self, v: Values, list: &[Reading], w: f32, h: f32, u: f32) -> El {
        let drawn = grid(list, w, h, 1.5, |i, r, w, h| constellation(v, i, r, w, h));
        card(w, h, u, drawn)
    }

    fn slider(&self, rail: &Rail) -> Option<Shape> {
        let &Rail {
            bar, x, y, end, c, ..
        } = rail;
        let mut shape = Shape::new();
        shape = rail.line(shape, end, bar * 0.05, hex(0x6E909A));
        for j in 0..=10 {
            let x = bar / 2. + (end - bar / 2.) * j as f32 / 10.;
            shape = shape.stroke_with(
                vec![[x, y - bar * 0.16], [x, y + bar * 0.16]],
                false,
                bar * 0.04,
                LineCap::Butt,
                hex(0x9DB6BC),
            );
        }
        shape = rail
            .line(shape, x, bar * 0.1, c)
            .fill(star(x, y, bar * 0.48), c);

        Some(shape)
    }
}

/// The circles and hours of an old star atlas.
fn atlas(base: El, w: f32, h: f32) -> El {
    // On a display that stands upright the circles go past its sides, or it would be mostly empty.
    let tall = h > w;
    let k = (w / 1280.).max(if tall { h / 1400. } else { 0. });
    let (cx, cy) = (w / 2., h / 2.);
    let line = hex(0x3E6B78).alpha(0.8);
    let at = move |r: f32, a: f32| {
        let a = a.to_radians();
        [cx + r * k * a.sin(), cy - r * k * a.cos()]
    };
    let mut shape = Shape::new();
    for r in [90., 150., 210., 270., 330., 390., 510., 630.] {
        shape = shape.stroke_with(
            (0..120).map(|a| at(r, 3. * a as f32)).collect::<Vec<_>>(),
            true,
            (1.2 * k).max(0.5),
            LineCap::Butt,
            line,
        );
    }
    for a in 0..24 {
        let a = 15. * a as f32;
        shape = shape.stroke_with(
            vec![at(90., a), at(700., a)],
            false,
            (0.8 * k).max(0.4),
            LineCap::Butt,
            line,
        );
    }
    // The outer scale goes round once in twelve minutes.
    let scale = motion::layer(w, h, move |t, mut shape| {
        for a in 0..120 {
            let long = if a % 5 == 0 { 344. } else { 336. };
            let a = 3. * a as f32 + (t * 0.5).rem_euclid(360.) as f32;
            shape = shape.stroke_with(
                vec![at(330., a), at(long, a)],
                false,
                (1.2 * k).max(0.5),
                LineCap::Butt,
                hex(0xEBC77F).alpha(0.8),
            );
        }
        shape
    });
    let mut dice = Dice(7);
    let sky: Vec<[f32; 4]> = (0..150)
        .map(|_| [dice.next() * w, dice.next() * h, dice.next(), dice.next()])
        .collect();
    // They turn with the scale and shine by turns.
    let sky = motion::layer(w, h, move |t, mut shape| {
        let (sin, cos) = (t * 0.5).rem_euclid(360.).to_radians().sin_cos();
        let (sin, cos) = (sin as f32, cos as f32);
        for &[x, y, size, own] in &sky {
            let (dx, dy) = if tall {
                ((x - cx) * 3., y - cy)
            } else {
                (x - cx, (y - cy) * 3.)
            };
            let (x, y) = (cx + dx * cos - dy * sin, cy + dx * sin + dy * cos);
            if !(0. ..w).contains(&x) || !(0. ..h).contains(&y) {
                continue;
            }
            let light = 0.75 + 0.25 * motion::wave(t + 9. * own as f64, 3. + 4. * own as f64);
            let c = hex(0xF3EAD6).alpha(0.85 * light);
            shape = if size > 0.92 {
                shape.fill(star(x, y, 5. * k * light), c)
            } else {
                let r = [0.8, 1., 1.4][(size * 2.99) as usize] * k;
                shape.fill(quad(x - r, y - r, 2. * r, 2. * r), c)
            };
        }
        shape
    });
    base.fill(hex(0x0B3140))
        .child(layer(shape, w, h))
        .child(sky)
        .child(scale)
}

/// Ten stars that light up one after another.
fn constellation(v: Values, i: usize, r: &Reading, w: f32, h: f32) -> El {
    const SHAPES: [[[f32; 2]; 10]; 3] = [
        [
            [0., 58.],
            [34., 30.],
            [74., 40.],
            [104., 8.],
            [140., 26.],
            [166., 64.],
            [196., 46.],
            [222., 78.],
            [196., 104.],
            [150., 98.],
        ],
        [
            [0., 20.],
            [36., 46.],
            [66., 24.],
            [100., 52.],
            [132., 30.],
            [160., 64.],
            [140., 100.],
            [180., 112.],
            [214., 84.],
            [238., 108.],
        ],
        [
            [0., 84.],
            [30., 56.],
            [62., 74.],
            [88., 38.],
            [122., 48.],
            [148., 14.],
            [182., 30.],
            [204., 66.],
            [238., 58.],
            [228., 100.],
        ],
    ];
    let room = w * 0.84;
    let size = (h * 0.23).min(room * 0.3);
    let words = |size: f32| {
        col()
            .w(room)
            .center()
            .child(r.number(v, size, 560., room))
            .child(r.caption(size * 0.56, room))
    };
    let Some(part) = &r.part else {
        return words(size * 1.4);
    };
    let k = (room / 262.).min(h * 0.5 / 136.);
    let points = SHAPES[i % 3].map(|[x, y]| [(x + 12.) * k, (y + 12.) * k]);
    let lit = own(r, i == 0, hex(0xEBC77F));
    // As many stars as tens, and the one that is on its way up grows.
    let bold = line_scale();
    let guides = r.guides.clone();
    let picture = part.shape(262. * k, 136. * k, move |v, mut shape| {
        let full = v[0] * 10.;
        for j in 0..9 {
            let on = (j + 1) as f32 <= full - 0.5;
            shape = shape.stroke_with(
                points[j..j + 2].to_vec(),
                false,
                if on { 2.4 * bold } else { 1.1 } * k,
                LineCap::Butt,
                if on { lit } else { hex(0x6E909A) },
            );
        }
        for (j, [x, y]) in points.into_iter().enumerate() {
            let guide = guides
                .iter()
                .find(|(limit, _)| ((limit * 10.).ceil() as usize).clamp(1, 10) == j + 1);
            shape = shape.fill(disc(x, y, 9. * k), hex(0x0B3140));
            let on = (full - j as f32 + 0.5).floor().clamp(0., 1.);
            shape = if on > 0. {
                shape.fill(star(x, y, 12. * k), guide.map_or(lit, |g| g.1))
            } else {
                let ring = guide.map_or(hex(0x9DB6BC), |g| g.1);
                shape
                    .fill(disc(x, y, 4.8 * k), ring)
                    .fill(disc(x, y, 3.2 * k), hex(0x0B3140))
            }
        }
        shape
    });
    col()
        .center()
        .gap(h * 0.03)
        .child(picture)
        .child(words(size))
}
