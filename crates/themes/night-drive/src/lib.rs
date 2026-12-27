//! A road into the evening sun.
use margo_themes_base::prelude::*;

/// The sun of Night drive.
const SUN: u32 = 0xFFB13B;

pub struct NightDrive;

impl Design for NightDrive {
    fn name(&self) -> &'static str {
        "Night drive"
    }

    fn sign(&self) -> u32 {
        0xFF5E6C
    }

    fn colors(&self) -> [u32; 3] {
        [0x0B0716, 0xFFFFFF, SUN]
    }

    fn second(&self, _scene: Scene) -> Color {
        hex(0x38E1D0)
    }

    fn fonts(&self) -> &'static [&'static str] {
        &["Bahnschrift"]
    }

    /// Over the horizon, and below the edge of the dashboard.
    fn sample(&self) -> [[i32; 4]; 4] {
        [[0, 0, 16, 5], [0, 6, 30, 6], [32, 0, 16, 5], [33, 6, 15, 6]]
    }

    fn backdrop(&self, base: El, w: f32, h: f32, areas: &[[f32; 4]]) -> El {
        drive(base, w, h, areas)
    }

    fn at(&self, mut scene: Scene, _: usize, _: usize, [x, y, w, h]: [f32; 4]) -> Scene {
        // The sun and the road are as bright as the text.
        scene.across |= if scene.tall {
            y < 9.4 && (y >= 3. || y + h > 3.9) && x < 39. && x + w > 9.
        } else {
            y < 6. && x < 27.6 && x + w > 20.4
        };
        scene
    }

    fn slanted(&self) -> bool {
        true
    }

    fn boxed(&self, scene: Scene) -> bool {
        scene.across
    }

    fn card(&self, scene: Scene, base: El, w: f32, h: f32, u: f32) -> El {
        grounded(scene, base, w, h, u)
    }

    fn sensors(&self, v: Values, list: &[Reading], w: f32, h: f32, u: f32) -> El {
        let drawn = grid(list, w, h, 2.1, |i, r, w, h| revs(v, i, r, w, h));
        card(w, h, u, drawn)
    }

    fn slider(&self, rail: &Rail) -> Option<Shape> {
        let &Rail {
            w,
            bar,
            y,
            level,
            c,
            ..
        } = rail;
        let mut shape = Shape::new();
        let n = ((w / (bar * 0.62)).round() as usize).clamp(8, 40);
        let step = w / n as f32;
        let lit = (level * n as f32).round() as usize;
        for j in 0..n {
            let (left, wide, lean) = (j as f32 * step, step * 0.58, step * 0.36);
            let (top, low) = (y - bar * 0.4, y + bar * 0.4);
            let part = vec![
                [left + lean, top],
                [left + lean + wide, top],
                [left + wide, low],
                [left, low],
            ];
            shape = shape.fill(part, if j < lit { c } else { hex(0x33284F) });
        }

        Some(shape)
    }
}

/// The road ahead at dusk, seen over the edge of the dashboard.
fn drive(base: El, w: f32, h: f32, areas: &[[f32; 4]]) -> El {
    let (kx, ky) = (w / 1280., h / 360.);
    // On a display that stands upright the road is longer and the dashboard lower. The sun is
    // round and the hills are gentle there too.
    let tall = h > w;
    // The sun goes down between two widgets if there is room.
    let free = if tall { strips(areas) } else { Vec::new() };
    let place = free
        .into_iter()
        .filter(|[_, low]| (3. ..=6.5).contains(low))
        .min_by(|a, b| (a[1] - 5.).abs().total_cmp(&(b[1] - 5.).abs()));
    let (horizon, round) = match place {
        _ if !tall => (0., 0.),
        Some([top, low]) => (low / 12., (w / 300.).min((low - top) / 12. * h / 116.)),
        None => (0.42, w / 300.),
    };
    let at = move |x: f32, y: f32| {
        let y = match y {
            _ if !tall => y * ky,
            ..=140. => y / 140. * horizon * h,
            _ => (horizon + (y - 140.) / 100. * (1. - horizon)).min(1.) * h,
        };
        [x * kx, y]
    };
    let sun = move |x: f32, y: f32| {
        if tall {
            let [cx, low] = at(640., 140.);
            [cx + (x - 640.) * round, low + (y - 140.) * round]
        } else {
            at(x, y)
        }
    };
    let hill = move |(x, y): &(f32, f32)| {
        let [x, low] = at(*x, 140.);
        let high = if tall { round * 0.5 } else { ky };
        [x, low + (y - 140.) * high]
    };
    // From one side to the other.
    let block = move |y: f32, high: f32| {
        let ([_, top], [_, low]) = (at(0., y), at(0., y + high));
        quad(0., top, w, low - top)
    };
    let rule = move |y: f32, bold: f32| {
        let bold = bold * if tall { round * 0.8 } else { ky };
        quad(0., at(0., y)[1], w, bold)
    };
    let mut sky = Shape::new();
    for (y, high, c) in [
        (0., 45., 0x150C30),
        (44., 37., 0x2A1245),
        (80., 27., 0x541A56),
        (106., 19., 0x93295A),
        (124., 18., 0xDE514A),
    ] {
        sky = sky.fill(block(y, high), hex(c));
    }
    // The part of the sun between two heights.
    let slice = move |from: f32, to: f32| {
        let steps = ((to - from) * 0.5) as usize + 3;
        let angle = move |y: f32| ((y - 122.) / 92.).clamp(-1., 1.).asin();
        let (a, b) = (angle(from), angle(to));
        let side = move |j: usize, way: f32| {
            let a = a + (b - a) * j as f32 / steps as f32;
            sun(640. + way * 92. * a.cos(), 122. + 92. * a.sin())
        };
        let left = (0..=steps).map(move |j| side(j, -1.));
        left.chain((0..=steps).rev().map(move |j| side(j, 1.)))
            .collect::<Vec<_>>()
    };
    sky = sky
        .fill(slice(30., 122.), hex(0xFFD25E))
        .fill(slice(121.5, 140.), hex(SUN));
    let mut dice = Dice(3);
    let stars: Vec<[f32; 4]> = (0..46)
        .map(|_| {
            let (x, y) = (dice.next() * 1280., 4. + dice.next() * 80.);
            [x, y, 0.9 + dice.next(), dice.next()]
        })
        // Not in front of the sun.
        .filter(|&[x, y, ..]| {
            let ([x, y], [cx, cy]) = (at(x, y), sun(640., 122.));
            let [side, _] = sun(738., 122.);
            if tall {
                (x - cx).hypot(y - cy) > side - cx
            } else {
                ((x - cx) / kx).hypot((y - cy) / ky) > 98.
            }
        })
        .collect();
    let lights = motion::layer(w, h, move |t, mut shape| {
        for &[x, y, r, own] in &stars {
            let pulse = motion::wave(t + 9. * own as f64, 3.5 + 3. * own as f64);
            let [x, y] = at(x, y);
            shape = shape.fill(
                star(x, y, r * 1.7 * kx.max(ky * 0.25)),
                hex(0xFFFFFF).alpha(0.62 + 0.38 * pulse),
            );
        }
        let slide = ((t / 3.).fract() * 17.) as f32;
        for j in -1..5 {
            let y = 70. + 17. * j as f32 + slide;
            let high = 4. + 1.4 * (j as f32 + slide / 17.);
            if y > 31. && y < 140. {
                shape = shape.fill(slice(y, (y + high).min(140.)), hex(0x54205A));
            }
        }
        shape
    });
    let hills = |points: &[(f32, f32)]| points.iter().map(hill).collect::<Vec<_>>();
    let west = [
        (0., 141.),
        (0., 88.),
        (70., 58.),
        (130., 84.),
        (210., 50.),
        (300., 92.),
        (372., 78.),
        (450., 118.),
        (520., 141.),
    ];
    let east = [
        (1280., 141.),
        (1280., 70.),
        (1210., 46.),
        (1120., 82.),
        (1040., 60.),
        (950., 96.),
        (880., 88.),
        (800., 124.),
        (760., 141.),
    ];
    let land = Shape::new()
        .fill(hills(&west), hex(0x1A0D2C))
        .fill(hills(&east), hex(0x1A0D2C))
        .fill(block(140., 100.), hex(0x0F0A1F));
    let grid = hex(0x5B2A78);
    let line = move |shape: Shape, from: (f32, f32), to: (f32, f32), bold: f32, c: Color| {
        let way = vec![at(from.0, from.1), at(to.0, to.1)];
        shape.stroke_with(way, false, bold * kx, LineCap::Butt, c)
    };
    // Everything on the ground comes closer, faster the nearer it is.
    let ground = motion::layer(w, h, move |t, mut shape| {
        for j in -14..=14 {
            let (top, low) = (640. + 22. * j as f32, 640. + 150. * j as f32);
            let part = if low < 0. {
                top / (top - low)
            } else if low > 1280. {
                (1280. - top) / (low - top)
            } else {
                1.
            };
            let end = (top + (low - top) * part, 140. + 100. * part);
            shape = line(shape, (top + (low - top) * 0.02, 142.), end, 1.6, grid);
        }
        shape = shape.fill(rule(140., 2.4), grid);
        let near = |j: usize| (((t / 3.) + j as f64 / 5.).fract() as f32).powf(2.6);
        for j in 0..5 {
            let p = near(j);
            shape = shape.fill(rule(140. + 98. * p, 0.6 + 2. * p), grid);
        }
        shape = shape.fill(
            vec![
                at(626., 140.),
                at(654., 140.),
                at(930., 240.),
                at(350., 240.),
            ],
            hex(0x0B0716),
        );
        let edge = hex(0xFF5E6C);
        shape = line(shape, (626., 140.), (350., 240.), 4., edge);
        shape = line(shape, (654., 140.), (930., 240.), 4., edge);
        for j in 0..5 {
            let p = near(j);
            let (from, to) = (100. * p, (132. * p).min(100.));
            let wide = |y: f32| 0.4 + 0.1 * y;
            shape = shape.fill(
                vec![
                    at(640. - wide(from), 140. + from),
                    at(640. + wide(from), 140. + from),
                    at(640. + wide(to), 140. + to),
                    at(640. - wide(to), 140. + to),
                ],
                hex(0xFFE3A1),
            );
        }
        shape
    });
    let edge: Vec<[f32; 2]> = (0..=64)
        .map(|j| {
            let p = j as f32 / 64.;
            let rise = 60. * p * (1. - p);
            if tall {
                [w * p, h * (0.79 - 0.0058 * rise)]
            } else {
                at(1280. * p, 204. - rise)
            }
        })
        .collect();
    let mut panel = edge.clone();
    panel.extend([at(1280., 360.), at(0., 360.)]);
    let dash = Shape::new().fill(panel, hex(0x07050F)).stroke_with(
        edge,
        false,
        4. * kx,
        LineCap::Butt,
        hex(0x2D2145),
    );
    base.fill(hex(0x07050F))
        .child(layer(sky, w, h))
        .child(lights)
        .child(layer(land, w, h))
        .child(ground)
        .child(layer(dash, w, h))
}

/// A number over the bars of a rev counter, which rise towards the red.
fn revs(v: Values, i: usize, r: &Reading, w: f32, h: f32) -> El {
    let room = w * 0.88;
    let Some(part) = &r.part else {
        let size = (h * 0.42).min(room * 0.26);
        return col()
            .w(room)
            .gap(size * 0.12)
            .child(r.number(v, size, 700., room))
            .child(r.caption(size * 0.48, room));
    };
    let size = (h * 0.33).min(room * 0.2);
    let high = (h * 0.4).min(room * 0.24);
    let n = 20;
    let step = room / n as f32;
    let lit = move |part: f32| (part * n as f32).round() as usize;
    let one = r
        .graphic
        .or_else(|| studio::local_accent().filter(|_| i == 0));
    let bar = move |j: usize| {
        let k = j as f32;
        let tall = high * (8. + 0.095 * k * k + 0.5 * k) / 52.;
        quad(k * step, high - tall, step * 0.72, tall)
    };
    let dark = hex(0x33284F);
    let guides = r.guides.clone();
    let steps = part.shape(room, high * 1.12, move |v, mut shape| {
        for j in 0..n {
            let c = one.unwrap_or(hex(match j {
                0..=10 => 0x38E1D0,
                11..=15 => SUN,
                _ => 0xFF4D55,
            }));
            shape = shape.fill(bar(j), if j < lit(v[0]) { c } else { dark });
            let guide = guides
                .iter()
                .find(|g| ((g.0 * n as f32) as usize).min(n - 1) == j);
            if let Some(&(_, c)) = guide {
                shape = shape.fill(
                    quad(j as f32 * step, high * 1.05, step * 0.72, high * 0.07),
                    c,
                )
            }
        }
        shape
    });
    let bars = el()
        .size(room, high * 1.12)
        .child(steps.absolute(0., 0.))
        // The needle never rests: the last bar flickers.
        .child(part.layer(
            room,
            high * 1.12,
            move |t, part, shape| match lit(part).checked_sub(1) {
                Some(last) if (t / 1.1).fract() >= 0.6 => shape.fill(bar(last), dark.alpha(0.6)),
                _ => shape,
            },
        ));
    col()
        .w(room)
        .gap(h * 0.04)
        .child(
            row()
                .w(room)
                .center_y()
                .gap(size * 0.35)
                .child(r.number(v, size, 700., room * 0.5))
                .child(r.caption(size * 0.52, room * 0.48)),
        )
        .child(bars)
}
