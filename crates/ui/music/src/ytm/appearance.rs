pub use margo_ui_kit::ytm::appearance::*;

use super::*;

pub fn background(m: &State, w: f32, h: f32) -> El {
    let l = &m.prefs.appearance;
    let bg = el().size(w, h).clip_rounded(0.);
    if l.flat {
        return bg;
    }
    let t = m.time_ms() as f32 * 0.00014 * l.speed.clamp(25, 200) as f32 / 100.;
    let drift = if l.drift { t.sin() } else { 0. };
    let bass = if l.pulse {
        m.bands[..5].iter().sum::<f32>() / 5.
    } else {
        0.
    };
    let zoom = 1.14 + bass * 0.08;
    let light = l.brightness.clamp(25, 150) as f32 / 100.;
    let colors = |hue: Option<Color>, art: Option<&rune::Pixels>| {
        let mut side = el().absolute(0., 0.).size(w, h).child(
            el().absolute(0., 0.)
                .size(w, h)
                .gradient(hue.unwrap_or(ink(0.26)), ink(0.14))
                .opacity(light.min(1.)),
        );
        if let Some(art) = art {
            let alpha = if l.dim && m.bright { 0.085 } else { 0.17 };
            side = side.child(
                el().absolute(
                    w * ((1. - zoom) / 2. + drift * 0.055),
                    h * ((1. - zoom) / 2. - drift * 0.04),
                )
                .size(w * zoom, h * zoom)
                .pixels_fit(art, rune::SurfaceFit::Fill)
                .opacity(alpha * light * (1. + bass * 0.3)),
            );
        }
        side
    };
    // The colours of the last song stay until those of this one are there, and go over in them.
    let shown = match (&m.cover, m.lit) {
        _ if !themes::motion::lively() || m.past.is_none() => 1.,
        (Some(_), Some(at)) => eased(at.elapsed().as_secs_f32() / 0.6),
        (Some(_), None) => 1.,
        (None, _) => 0.,
    };
    let mut bg = bg;
    if shown < 1.
        && let Some((art, hue)) = &m.past
    {
        bg = bg.child(colors(*hue, Some(art)))
    }
    if shown > 0. {
        bg = bg.child(colors(m.hue, m.cover.as_ref()).opacity(shown))
    }
    bg.inert()
}

fn step(
    name: &'static str,
    value: u16,
    min: u16,
    max: u16,
    w: f32,
    u: f32,
    field: fn(&mut Look) -> &mut u16,
) -> El {
    let value = value.clamp(min, max);
    let button = |up: bool| {
        let next = if up {
            (value + 25).min(max)
        } else {
            value.saturating_sub(25).max(min)
        };
        let b = key(
            if up { "+" } else { "−" },
            84. * u,
            TOUCH * u,
            false,
            move |m| {
                *field(&mut m.prefs.appearance) = next;
                m.save()
            },
        )
        .label(format!(
            "{} {name}",
            if up {
                t!("music-increase")
            } else {
                t!("music-decrease")
            }
        ));
        if next == value {
            b.inert().opacity(0.35)
        } else {
            b
        }
    };
    row()
        .size(w, 74. * u)
        .center_y()
        .radius(15. * u)
        .fill(ink(0.19))
        .child(el().w(20. * u))
        .child(label(name, 24. * u, ink(0.95)))
        .child(el().grow(1.))
        .child(button(false))
        .child(el().size(112. * u, TOUCH * u).center().child(label(
            format!("{value}%"),
            23. * u,
            ink(1.),
        )))
        .child(button(true))
        .child(el().w(20. * u))
}

pub fn panel(m: &State, p: El, available: f32, u: f32) -> El {
    let wide = available >= 1560. * u;
    let w = if wide {
        ((available - 54. * u) / 2.).min(1090. * u)
    } else {
        (available - 20. * u).min(1190. * u)
    };
    let column = || col().w(w).gap(6. * u);
    let combine = |a: El, b: El| {
        if wide {
            p.child(row().gap(28. * u).child(a).child(b))
        } else {
            p.child(a).child(b)
        }
    };
    let heading = |text: &str| {
        row()
            .size(w, 38. * u)
            .center_y()
            .child(label(text, 22. * u, ink(0.76)))
    };
    macro_rules! toggle {
        ($group:ident,$field:ident,$name:expr) => {
            music_switch($name, m.prefs.$group.$field, w, u, |m| {
                m.prefs.$group.$field ^= true
            })
            .h(68. * u)
        };
    }
    if m.category == Category::Content {
        let first = column()
            .child(heading(t!("music-song-lists")))
            .child(toggle!(content, clean, t!("music-hide-explicit")))
            .child(toggle!(content, badges, t!("music-show-ratings")))
            .child(toggle!(content, dim, t!("music-dim-disliked")));
        let second = column()
            .child(heading(t!("music-player")))
            .child(toggle!(content, dislike, t!("music-show-dislike")))
            .child(toggle!(content, skip, t!("music-skip-disliked")))
            .child(toggle!(content, notify, t!("music-show-confirmations")))
            .child(toggle!(content, protect, t!("music-tap-twice")))
            .child(label(t!("music-ratings-help"), 20. * u, ink(0.74)));
        return combine(first, second);
    }
    let l = &m.prefs.appearance;
    let mut first = column()
        .child(heading(t!("music-player")))
        .child(toggle!(appearance, centered, t!("music-center-search")))
        .child(toggle!(appearance, knob, t!("music-show-knob")))
        .child(step(
            t!("music-animation-speed"),
            l.motion,
            0,
            200,
            w,
            u,
            |l| &mut l.motion,
        ))
        .child(toggle!(appearance, bars, t!("music-visualizer")))
        .child(toggle!(appearance, calm, t!("music-calm")));
    let mut p = column()
        .child(heading(t!("music-background")))
        .child(toggle!(appearance, flat, t!("music-flat-background")));
    if !l.flat {
        first = first.child(toggle!(appearance, pulse, t!("music-pulse")));
        p = p
            .child(toggle!(appearance, dim, t!("music-dim-covers")))
            .child(step(
                t!("music-brightness"),
                l.brightness,
                25,
                150,
                w,
                u,
                |l| &mut l.brightness,
            ))
            .child(toggle!(appearance, drift, t!("music-animate-covers")));
        if l.drift {
            p = p.child(step(
                t!("music-background-speed"),
                l.speed,
                25,
                200,
                w,
                u,
                |l| &mut l.speed,
            ))
        }
    }
    combine(first, p)
}
