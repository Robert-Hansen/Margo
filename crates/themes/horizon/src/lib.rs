//! The sun and the moon over the sea, at the time of day it is.
mod clouds;
mod comet;
mod moon;
mod sun;
use clouds::clouds;
use comet::comet;
use margo_themes_base::prelude::*;
use moon::moon;
use sun::{REACH, sun};

pub struct Horizon;

impl Design for Horizon {
    fn name(&self) -> &'static str {
        "Horizon"
    }

    fn sign(&self) -> u32 {
        0xF6BE8C
    }

    fn colors(&self) -> [u32; 3] {
        [0x10233A, 0xFFFFFF, 0xFFCF9A]
    }

    fn second(&self, scene: Scene) -> Color {
        scene.fore
    }

    fn fonts(&self) -> &'static [&'static str] {
        &["Segoe UI Variable Display"]
    }

    /// The line across the middle is part of the picture.
    fn sample(&self) -> [[i32; 4]; 4] {
        [[0, 0, 16, 6], [0, 6, 30, 6], [32, 0, 16, 6], [33, 6, 15, 6]]
    }

    fn old_names(&self) -> &'static [&'static str] {
        &["Midnight"]
    }

    fn backdrop(&self, base: El, w: f32, h: f32, areas: &[[f32; 4]]) -> El {
        horizon(base, w, h, areas)
    }

    fn under(&self, mut scene: Scene) -> Scene {
        scene.ground = scene.sky.dye(0x10233A);
        scene.accent = scene.sky.dye(0xFFCF9A);
        scene
    }

    fn dye(&self, scene: Scene, rgb: u32) -> Color {
        scene.sky.dye(rgb)
    }

    fn boxed(&self, scene: Scene) -> bool {
        scene.across
    }

    fn card(&self, scene: Scene, base: El, w: f32, h: f32, u: f32) -> El {
        grounded(scene, base, w, h, u)
    }

    fn sensors(&self, v: Values, list: &[Reading], w: f32, h: f32, u: f32) -> El {
        let c = now().map_or(ink(1.), |scene| scene.accent);
        let drawn = grid(list, w, h, 1.9, |i, r, w, h| meter(v, i, r, w, h, c));
        card(w, h, u, drawn)
    }
}

/// A town by the sea. The sky, the sun and the moon follow the time of day.
fn horizon(base: El, w: f32, h: f32, areas: &[[f32; 4]]) -> El {
    let sky = now().map_or(Sky::DUSK, |scene| scene.sky);
    let [bright, dark] = sky.light();
    let tall = h > w;
    let free = if tall { strips(areas) } else { Vec::new() };
    // On a display that stands upright the town is between two widgets.
    let shore = free
        .iter()
        .map(|strip| strip[1])
        .filter(|low| (3. ..=9.).contains(low))
        .min_by(|a, b| (a - 6.3).abs().total_cmp(&(b - 6.3).abs()));
    let sea = shore.map_or(0.522, |low| low / 12.) * h;
    // How much of the usual height the sky has.
    let part = sea / (0.522 * h);
    // What has a form of its own is no larger than the display is wide.
    let size = h.min(w * 1.4);
    let mut shape = Shape::new();
    for (from, to, c) in [
        (0., 0.23, 0x27466F),
        (0.23, 0.36, 0x345580),
        (0.36, 0.435, 0x4C6089),
        (0.435, 0.468, 0x8A6E8C),
        (0.468, 0.5, 0xC58A80),
        (0.5, 0.53, 0xF0B486),
    ] {
        shape = shape.fill(
            quad(0., from * part * h, w, (to - from) * part * h + 1.),
            dye(c),
        );
    }
    let mut all = base.fill(dye(0x10233A)).child(layer(shape, w, h));
    let (day, along) = (sky.sun(), sky.along());
    let place = match spot(areas, 0.08 + 0.84 * along) {
        // It stands half in the water.
        _ if tall => shore.map(|low| (0.12 + 0.76 * along, low / 12. - 0.012, 0.075)),
        Some(Spot::Free(x)) => Some((x, 0.42 - 0.28 * (PI * along).sin(), 0.068)),
        Some(Spot::Seam(x)) => Some((x, 0.48, 0.042)),
        None => None,
    };
    if dark > 0. {
        // No large star shines through the moon.
        let mut full = areas.to_vec();
        if let Some((x, y, r)) = place {
            let (wide, high) = (r * size / w * 48. + 1.4, r * size / h * 12. + 1.4);
            full.push([x * 48. - wide, y * 12. - high, 2. * wide, 2. * high])
        }
        let widgets = areas.to_vec();
        let comets = motion::layer(w, h, move |t, shape| {
            comet(shape, [w, h], sea, size, &widgets, t)
        });
        all = all
            .child(stars(w, h, h * 0.47 * part, &full).opacity(dark))
            .child(comets.opacity(dark))
    }
    let (glint, water) = (dye(0xFFCF9A), dye(0x10233A));
    if dark < 1. {
        let white = hex(0xFFFFFF).alpha((0.1 + 0.12 * bright) * (1. - dark));
        // Thin clouds that take minutes to cross the sky.
        let mut clouds = vec![
            (0.12, 0.1, 0.2),
            (0.46, 0.2, 0.15),
            (0.71, 0.065, 0.24),
            (0.93, 0.27, 0.13),
        ];
        if tall {
            // Not behind text.
            let over = free.iter().filter(|[_, low]| low / 12. * h < sea);
            clouds = over
                .zip(clouds)
                .map(|([top, low], (x, _, long))| (x, (top + low) / 24., 1.6 * long))
                .collect()
        }
        all = all.child(motion::layer(w, h, move |t, mut shape| {
            for &(x, y, long) in &clouds {
                let span = w as f64 * 1.3;
                let x =
                    ((x * w) as f64 + t * (w * 0.0022) as f64).rem_euclid(span) as f32 - w * 0.15;
                for (dx, dy, k) in [(0., 0., 1.), (0.24, 0.022, 0.6)] {
                    let a = (x + dx * long * w).clamp(0., w);
                    let b = (x + (dx + k) * long * w).clamp(0., w);
                    if b > a {
                        let y = (y + dy) * h;
                        shape =
                            shape.segment([a, y], [b, y], h.min(w) * 0.012, LineCap::Round, white);
                    }
                }
            }
            shape
        }))
    }
    if let Some((x, y, r)) = place {
        let globe = [x * w, y * h, r * size];
        let light = if day {
            sun(globe, 1. - (PI * along).sin())
        } else {
            let phase = sky::moon(clock());
            // A sky that stands still is a clear one.
            let passing = motion::on().then(|| clouds(globe, moon::lit(phase)));
            el().absolute(0., 0.)
                .size(w, h)
                .child(moon(globe, phase))
                .children(passing)
        };
        // The sea hides what is below the sky, also the glow.
        let cover = Shape::new().fill(quad(0., sea, w, REACH * r * size), water);
        all = all.child(light).child(layer(cover, w, h));
        // The light on the water comes and goes with the waves.
        all = all.child(motion::layer(w, h, move |t, mut shape| {
            // On a tall display the values start right below the sea.
            let waves = if h < 0.4 * w { 3 } else { 0 };
            for k in 0..waves {
                let sway = 1.
                    + 0.24 * motion::wave(t + 0.7 * k as f64 * (t.min(1.)), 3.1 + 0.8 * k as f64);
                let wide = [54., 38., 24.][k] * w / 1280. * sway;
                let down = sea + (0.014 + 0.018 * k as f32) * h;
                let thick = h.min(w) * 0.007;
                let (from, to) = (x * w - wide / 2., x * w + wide / 2.);
                shape = shape.segment([from, down], [to, down], thick, LineCap::Round, glint);
            }
            shape
        }));
    }
    let mut shape = Shape::new();
    let k = w / if h > w { 900. } else { 1280. };
    let town = dye(0x2A3D5C);
    for (x, wide, high) in [
        (0., 26., 10.),
        (26., 22., 15.),
        (48., 30., 9.),
        (78., 24., 14.),
        (140., 28., 12.),
        (168., 22., 16.),
        (190., 30., 10.),
        (262., 26., 14.),
        (288., 30., 9.),
        (318., 22., 15.),
        (340., 28., 8.),
    ] {
        shape = shape.fill(
            vec![
                [x * k, sea],
                [x * k, sea - high * k],
                [(x + wide / 2.) * k, sea - (high + wide * 0.4) * k],
                [(x + wide) * k, sea - high * k],
                [(x + wide) * k, sea],
            ],
            town,
        );
    }
    for (x, high) in [(118., 38.), (238., 32.)] {
        shape = shape.fill(
            vec![
                [(x - 9.) * k, sea],
                [(x - 9.) * k, sea - high * 0.42 * k],
                [(x - 4.) * k, sea - high * 0.5 * k],
                [x * k, sea - high * k],
                [(x + 4.) * k, sea - high * 0.5 * k],
                [(x + 9.) * k, sea - high * 0.42 * k],
                [(x + 9.) * k, sea],
            ],
            town,
        );
    }
    for i in 0..5 {
        let (x, y) = ((560. + 72. * i as f32) * k, sea - 28. * k);
        shape = shape.segment([x, sea], [x, y], 2.2 * k, LineCap::Butt, town);
    }
    let blades = motion::layer(w, h, move |t, mut shape| {
        for i in 0..5 {
            let (x, y) = ((560. + 72. * i as f32) * k, sea - 28. * k);
            let turn = (t * (34. + 5. * i as f64)).rem_euclid(360.) as f32;
            for blade in 0..3 {
                let a = (10. + 120. * blade as f32 + 23. * i as f32 + turn).to_radians();
                shape = shape.segment(
                    [x, y],
                    [x + 13. * k * a.sin(), y - 13. * k * a.cos()],
                    1.9 * k,
                    LineCap::Butt,
                    town,
                );
            }
        }
        shape
    });
    all = all.child(layer(shape, w, h)).child(blades);
    if dark > 0. {
        let lamp = hex(0xF5C76B).alpha(dark);
        // Someone is always awake.
        all = all.child(motion::layer(w, h, move |t, mut shape| {
            for (i, x) in [
                11., 35., 60., 88., 116., 151., 177., 203., 236., 272., 301., 328., 352.,
            ]
            .into_iter()
            .enumerate()
            {
                let hour = (t / 7. + 0.37 * i as f64) as u32;
                if motion::chance(hour * 31 + i as u32) < 0.6 {
                    shape = shape.fill(quad(x * k, sea - 6. * k, 3. * k, 3. * k), lamp);
                }
            }
            shape
        }))
    }
    all
}
