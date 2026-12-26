pub use margo_core::music::*;

use super::*;

// Travel at the same speed relative to the type size in both windows.
fn offset(seconds: f32, overflow: f32, size: f32) -> f32 {
    if overflow <= 0. {
        return 0.;
    }
    let hold = 1.6;
    let travel = (overflow / (size * 1.35)).max(0.65);
    let half = hold + travel;
    let phase = seconds % (half * 2.);
    let t = ((phase % half - hold) / travel).clamp(0., 1.);
    // Short acceleration ramps around the two rests, constant speed in between.
    let ramp = 0.15_f32.min(0.24 / travel);
    let ease = |v: f32| v * v / (2. * ramp * (1. - ramp));
    let p = if t < ramp {
        ease(t)
    } else if t > 1. - ramp {
        1. - ease(1. - t)
    } else {
        (t - ramp * 0.5) / (1. - ramp)
    };
    overflow * if phase < half { p } else { 1. - p }
}

/// Where the text is after some seconds, and how clear its start and its end are. An end is clear
/// while nothing is hidden there.
fn slide(seconds: f32, overflow: f32, size: f32) -> [f32; 3] {
    let x = offset(seconds, overflow, size);
    let clear = |hidden: f32| 1. - (hidden / (size * 0.5)).clamp(0., 1.);
    [-x, clear(x), clear(overflow - x)]
}

/// A line that slides to and fro when it is too long. It fades out where it goes on.
pub fn scrolling_label(value: &str, size: f32, width: f32, color: Color) -> El {
    let (natural, height) = rune_text::measure(value, &[], studio::font(size, 600.), None);
    if natural <= width || width <= 0. || size <= 0. {
        return label(value, size, color);
    }
    let high = height.ceil() + 2.;
    let overflow = natural - width + 2.;
    // Another text starts from the beginning.
    let key = {
        use std::hash::{DefaultHasher, Hash, Hasher};

        let mut hash = DefaultHasher::new();
        (value, width.to_bits(), size.to_bits()).hash(&mut hash);
        hash.finish()
    };
    let (moves, clock) = themes::motion::slide(key, move |t| slide(t, overflow, size));
    let line = |x: f32| {
        label(value, size, color)
            .w(natural.ceil() + 3.)
            .absolute(-x, 0.)
            .live_offset(&moves.place)
    };
    let soft = (size * 1.3).min(width * 0.2);
    // At rest nothing is hidden at that end, so a clear copy covers the soft edge there.
    let clear = |x: f32, when: &rune::Live<f32>| {
        el().absolute(x, 0.)
            .size(soft, high)
            .clip_rounded(0.)
            .child(line(x))
            .live_opacity(when)
            .inert()
    };
    el().size(width, high).child(
        el().key(format!("slide-{key}"))
            .absolute(0., 0.)
            .size(width, high)
            .child(
                el().absolute(0., 0.)
                    .size(width, high)
                    .clip_fade_x(soft)
                    .child(line(0.)),
            )
            .child(clear(0., &moves.start))
            .child(clear(width - soft, &moves.end))
            .child(clock),
    )
}

#[cfg(any(test, feature = "testing"))]
#[test]
fn scrolling_text_pauses_at_both_ends() {
    assert_eq!(offset(1., 135., 10.), 0.);
    assert_eq!(offset(6., 0., 10.), 0.);
    assert!((offset(6.6, 135., 10.) - 67.5).abs() < 0.01);
    assert_eq!(offset(12., 135., 10.), 135.);
    assert!(offset(17., 135., 10.) < 135.);
    assert_eq!(offset(24., 135., 10.), 0.);
}

#[cfg(any(test, feature = "testing"))]
#[test]
fn scrolling_text_is_soft_where_it_goes_on() {
    assert_eq!(slide(1., 135., 10.), [0., 1., 0.]);
    assert_eq!(slide(6.6, 135., 10.)[1..], [0., 0.]);
    assert_eq!(slide(12., 135., 10.), [-135., 0., 1.]);
    // It never jumps between two pictures.
    let steps = (0..60 * 30).map(|i| slide(i as f32 / 60., 135., 10.));
    let all: Vec<_> = steps.collect();
    for two in all.windows(2) {
        assert!((two[1][0] - two[0][0]).abs() < 0.3);
        assert!((two[1][1] - two[0][1]).abs() < 0.1 && (two[1][2] - two[0][2]).abs() < 0.1);
    }
}

pub fn scene(s: &mut Deck) {
    s.page = 0;
    s.panel = 2;
    s.layouts[0] = layout::preset(0, &DEFAULT, true);
    s.layouts[0].truncate(1);
    s.layouts[0][0].kind = 77;
    s.layouts[0][0].mode = 2;
    layout::select(s, 0)
}
