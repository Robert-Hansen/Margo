//! A planet whose rings fill up, under drifting stars.
use margo_themes_base::prelude::*;

pub struct Neptune;

impl Design for Neptune {
    fn name(&self) -> &'static str {
        "Neptune"
    }

    fn sign(&self) -> u32 {
        0x5B9BFF
    }

    fn colors(&self) -> [u32; 3] {
        [0x000000, 0xFFFFFF, 0x5B9BFF]
    }

    fn second(&self, _scene: Scene) -> Color {
        hex(0xFFC98A)
    }

    fn old_names(&self) -> &'static [&'static str] {
        &["Rings"]
    }

    fn backdrop(&self, base: El, w: f32, h: f32, areas: &[[f32; 4]]) -> El {
        base.fill(hex(0)).child(stars(w, h, h, areas))
    }

    fn shade(&self, _: Scene, l: f32) -> Color {
        if l < 0.6 {
            oklcha(l * 0.94, 0.05 * (l / 0.33).min(1.), 262., 1.)
        } else {
            oklcha(l, if l < 0.9 { 0.016 } else { 0. }, 262., 1.)
        }
    }

    fn sensors(&self, v: Values, list: &[Reading], w: f32, h: f32, _: f32) -> El {
        rings(v, list, w, h)
    }
}

/// A planet whose rings fill up, with the readings beside it, or below it in a tall widget.
fn rings(v: Values, list: &[Reading], w: f32, h: f32) -> El {
    let n = list.len().max(1) as f32;
    let beside = w > h * 1.45;
    let (pw, ph) = if beside { (w * 0.66, h) } else { (w, h * 0.62) };
    let k = (pw / 556.).min(ph / 262.);
    let palette = [0xFFFFFF, 0x5B9BFF, 0xFFC98A, 0x7FE0C8].map(hex);
    let color = |i: usize| {
        list[i].graphic.unwrap_or_else(|| {
            studio::local_accent()
                .filter(|_| i == 0)
                .unwrap_or(palette[i % 4])
        })
    };
    let (pw, ph) = (556. * k, 262. * k);
    let planet = planet(list, color, pw, ph, k);
    if beside {
        let room = w - pw - 14. * k;
        let row_h = h / n;
        let size = (row_h * 0.44).min(room * 0.3).min(h * 0.22);
        let names = even(list, size * 0.42, room - size * 0.8);
        let mut side = col().w(room).h(h).justify_center().gap(size * 0.42);
        for (i, r) in list.iter().enumerate() {
            let dot = size * 0.32;
            side = side.child(
                row()
                    .gap(size * 0.3)
                    .child(
                        el().size(dot, dot)
                            .radius(dot / 2.)
                            .fill(color(i))
                            .mt(size * 0.47),
                    )
                    .child(
                        col()
                            .child(r.number(v, size, 680., room - size * 0.8))
                            .child(r.caption(names, room - size * 0.8)),
                    ),
            )
        }
        return row()
            .size(w, h)
            .center()
            .gap(14. * k)
            .child(planet)
            .child(side);
    }
    let room = w / n * 0.9;
    let size = (h * 0.16).min(room * 0.34);
    let names = even(list, size * 0.42, room - size * 0.5);
    let mut below = row().w(w).justify_center();
    for (i, r) in list.iter().enumerate() {
        below = below.child(
            col()
                .w(w / n)
                .center()
                .child(r.number(v, size, 680., room))
                .child(
                    row()
                        .center_y()
                        .gap(size * 0.2)
                        .child(
                            el().size(size * 0.24, size * 0.24)
                                .radius(size * 0.12)
                                .fill(color(i)),
                        )
                        .child(r.caption(names, room - size * 0.5)),
                ),
        )
    }
    col()
        .size(w, h)
        .center()
        .gap(h * 0.03)
        .child(planet)
        .child(below)
}

fn planet(list: &[Reading], color: impl Fn(usize) -> Color, w: f32, h: f32, k: f32) -> El {
    const R: f32 = 112.;
    let (sin, cos) = (-13f32).to_radians().sin_cos();
    // Everything is drawn level around the middle, then tilted.
    let at = move |[x, y]: [f32; 2]| {
        [
            w / 2. + (x * cos - y * sin) * k,
            h / 2. + (x * sin + y * cos) * k,
        ]
    };
    let ranged: Vec<usize> = (0..list.len())
        .filter(|&i| list[i].part.is_some())
        .collect();
    let step = if ranged.len() > 3 { 37. } else { 46. };
    let radius = move |ring: usize| 262. - step * ring as f32;
    let point = move |ring: usize, t: f32| {
        // From the left end along the near side to the right end.
        let a = PI * (1. - t);
        [radius(ring) * a.cos(), radius(ring) * 0.3 * a.sin()]
    };
    let arc = move |ring: usize, from: f32, to: f32| -> Vec<[f32; 2]> {
        (0..=60)
            .map(|j| at(point(ring, from + (to - from) * j as f32 / 60.)))
            .collect()
    };
    let bold = 7. * line_scale();
    let track = hex(0x3F4C66);
    let count = ranged.len().max(1);
    let mut far = Shape::new();
    for ring in 0..count {
        far = far.stroke_with(arc(ring, 2., 1.), false, bold * k, LineCap::Round, track);
    }
    // The bands of the planet, each a slice of the disc.
    let mut top = -R;
    let slice = |a: f32, b: f32| -> Vec<[f32; 2]> {
        // Even steps along the edge, so the poles are as round as the sides.
        let (from, to) = ((a / R).clamp(-1., 1.).asin(), (b / R).clamp(-1., 1.).asin());
        let steps = (0..=32).map(|j| from + (to - from) * j as f32 / 32.);
        let right = steps.clone().map(|t| at([R * t.cos(), R * t.sin()]));
        let left = steps.rev().map(|t| at([-R * t.cos(), R * t.sin()]));
        right.chain(left).collect()
    };
    let mut body = Shape::new().fill(slice(-R, R), hex(0x16306F));
    for (height, c) in [
        (22., 0xCFE6FF),
        (21., 0x9CC8FF),
        (40., 0x5B9BFF),
        (14., 0x82B6FF),
        (38., 0x3672E0),
        (12., 0x4C86EC),
        (32., 0x2450AE),
    ] {
        body = body.fill(slice(top, (top + height + 0.6).min(R)), hex(c));
        top += height
    }
    // The storm goes round with the planet and is thinner near the edge.
    let light = hex(0xCFE6FF);
    let storm = motion::layer(w, h, move |t, shape| {
        const EDGE: f32 = 109.;
        let start = (38f32 / EDGE).asin();
        let turn =
            (start as f64 + t / 45. * std::f64::consts::TAU).rem_euclid(std::f64::consts::TAU);
        let (across, near) = (turn as f32).sin_cos();
        if near < 0.05 {
            return shape;
        }
        let spot = (0..32).map(|j| {
            let a = TAU * j as f32 / 32.;
            at([
                across * (EDGE - 4.) + 25. * near * a.cos(),
                -22. + 9. * a.sin(),
            ])
        });
        shape.fill(spot.collect::<Vec<_>>(), light)
    });
    // The night side is what a bigger disc to the left leaves over.
    let mut night: Vec<[f32; 2]> = Vec::new();
    for j in 0..=40 {
        let a = -PI / 2. + PI * j as f32 / 40.;
        night.push([w / 2. + R * a.cos() * k, h / 2. + R * a.sin() * k]);
    }
    for j in (0..=40).rev() {
        let a = -PI / 2. + PI * j as f32 / 40.;
        night.push([w / 2. + R * 0.72 * a.cos() * k, h / 2. + R * a.sin() * k]);
    }
    let night = Shape::new().fill(night, hex(0).alpha(0.32));
    let mut near = Shape::new();
    for ring in 0..count {
        near = near
            .stroke_with(
                arc(ring, 0., 1.),
                false,
                (bold + 6.) * k,
                LineCap::Round,
                hex(0),
            )
            .stroke_with(arc(ring, 0., 1.), false, bold * k, LineCap::Round, track);
    }
    let mut moons = Vec::new();
    for (ring, &i) in ranged.iter().enumerate() {
        let r = &list[i];
        let Some(part) = &r.part else { continue };
        let (c, guides) = (color(i), r.guides.clone());
        let moon = part.shape(w, h, move |v, mut near| {
            let part = v[0];
            if part > 0. {
                near = near.stroke_with(arc(ring, 0., part), false, bold * k, LineCap::Round, c)
            }
            for &(limit, c) in &guides {
                let [x, y] = at(point(ring, limit));
                near = near
                    .fill(disc(x, y, 7.5 * k), hex(0))
                    .fill(disc(x, y, 5. * k), c)
            }
            let [x, y] = at(point(ring, part));
            near.fill(disc(x, y, 15. * k), hex(0))
                .fill(disc(x, y, 11. * k), c)
        });
        moons.push(moon.absolute(0., 0.))
    }
    let layer = |shape: Shape| canvas(shape).absolute(0., 0.).size(w, h);
    el().size(w, h)
        .child(layer(far))
        .child(layer(body))
        .child(storm)
        .child(layer(night))
        .child(layer(near))
        .children(moons)
}
