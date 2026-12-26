//! Lights over a night sky, seen through glass.
use margo_themes_base::prelude::*;
use rune::{ElementShader, ShaderSpec};

pub struct Aurora;

impl Design for Aurora {
    fn name(&self) -> &'static str {
        "Aurora"
    }

    fn sign(&self) -> u32 {
        0xB54BFF
    }

    fn colors(&self) -> [u32; 3] {
        [0x0E1330, 0xFFFFFF, 0x8FB4FF]
    }

    fn second(&self, _scene: Scene) -> Color {
        hex(0xFFA3C8)
    }

    fn fonts(&self) -> &'static [&'static str] {
        &["Segoe UI Variable Display"]
    }

    fn backdrop(&self, base: El, _: f32, _: f32, _: &[[f32; 4]]) -> El {
        thread_local! {static LIGHT: rune::Pixels = aurora(640, 180);}
        LIGHT.with(|p| lights(base.pixels_fit(p, rune::SurfaceFit::Fill)))
    }

    fn shade(&self, scene: Scene, l: f32) -> Color {
        if l < 0.2 {
            oklcha(l + 0.05, 0.05, 275., 1.)
        } else if l < 0.6 {
            scene.fore.alpha(((l - 0.12) * 0.75).min(0.4))
        } else {
            mix(hex(0xCDD4EC), scene.fore, ((l - 0.6) / 0.35).min(1.))
        }
    }

    fn card(&self, _: Scene, base: El, w: f32, h: f32, u: f32) -> El {
        pane_of_glass(base, w, h, u)
    }

    fn sensors(&self, v: Values, list: &[Reading], w: f32, h: f32, u: f32) -> El {
        columns(v, list, w, h, u)
    }
}

/// Four lights over a night sky. A little noise keeps the soft edges free of steps.
fn aurora(w: u32, h: u32) -> rune::Pixels {
    const LIGHTS: [([f32; 3], [f32; 4]); 4] = [
        ([31., 214., 166.], [180., 60., 420., 260.]),
        ([59., 123., 255.], [560., 330., 460., 260.]),
        ([181., 75., 255.], [900., 40., 430., 250.]),
        ([255., 95., 162.], [1230., 320., 360., 260.]),
    ];
    let mut data = Vec::with_capacity((w * h * 4) as usize);
    let mut seed = 9u32;
    for y in 0..h {
        for x in 0..w {
            let (px, py) = (
                (x as f32 + 0.5) * 1280. / w as f32,
                (y as f32 + 0.5) * 360. / h as f32,
            );
            let mut c = [10., 15., 42.];
            for (light, [cx, cy, rx, ry]) in LIGHTS {
                let d = ((px - cx) / rx).hypot((py - cy) / ry);
                let a = (1. - d).clamp(0., 1.);
                for (part, own) in c.iter_mut().zip(light) {
                    *part += (own - *part) * a;
                }
            }
            for part in c {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let noise = (seed >> 8) as f32 / (1u32 << 24) as f32;
                data.push((part + noise) as u8);
            }
            data.push(255);
        }
    }
    rune::Pixels::from_rgba(w, h, data)
}

/// Tall panes of glass that fill up.
fn columns(v: Values, list: &[Reading], w: f32, h: f32, u: f32) -> El {
    let n = list.len().max(1) as f32;
    let gap = 24. * u;
    let cw = (w - gap * (n - 1.)) / n;
    let mut line = row().size(w, h).gap(gap);
    for r in list {
        let size = (cw * 0.31).min(h * 0.24);
        let low = r.part.is_some() && h > cw;
        let mut pane = el().size(cw, h).clip_rounded(corner(cw, h, u));
        if let Some(part) = r.part {
            let c = r
                .graphic
                .or_else(studio::local_accent)
                .unwrap_or(hex(0xFFFFFF));
            let full = h * part;
            let edge = (6. * u * line_scale()).max(1.);
            // The line steps back where it would cross out the words.
            let words = if low {
                size * 0.7..size * 2.8
            } else {
                h / 2. - size..h / 2. + size
            };
            let strong = if words.contains(&full) { 0.3 } else { 1. };
            pane = pane
                .child(
                    el().absolute(0., h - full)
                        .size(cw, full)
                        .fill(c.alpha(0.2)),
                )
                .child(
                    el().absolute(0., (h - full).min(h - edge))
                        .size(cw, edge)
                        .fill(c.alpha(strong)),
                );
            for &(limit, c) in &r.guides {
                pane = pane.child(
                    el().absolute(0., (1. - limit) * h - edge / 2.)
                        .size(cw * 0.22, edge)
                        .fill(c),
                )
            }
        }
        let words = col()
            .absolute(0., 0.)
            .size(cw, h)
            .center()
            .gap(size * 0.05)
            .child(r.number(v, size, 600., cw * 0.86))
            .child(r.caption(size * 0.54, cw * 0.86));
        let words = if low {
            words.justify_end().pb(size * 0.8)
        } else {
            words
        };
        line = line.child(
            pane_of_glass(el().size(cw, h), cw, h, u)
                .child(pane)
                .child(words),
        )
    }
    line
}

fn pane_of_glass(base: El, w: f32, h: f32, u: f32) -> El {
    base.radius(corner(w, h, u))
        .fill(hex(0x070B1C).alpha(0.42))
        .border((3. * u).max(0.7), hex(0xFFFFFF).alpha(0.28))
}

/// The lights of Aurora drift over `still`, the picture of them at rest.
fn lights(still: El) -> El {
    thread_local! {static SPEC: ShaderSpec = ShaderSpec::new(include_str!("lights.wgsl"));}
    match motion::beat() {
        Some(beat) => still
            .shader(ElementShader::new(SPEC.with(ShaderSpec::clone)).live_f32(&beat.time))
            // Draws nothing, but keeps the time going.
            .child(motion::layer(1., 1., |_, shape| shape)),
        None => still,
    }
}
