pub use margo_ui_kit::charts::motion::*;

use super::{Deck, themes::Glide};
use std::{
    hash::{DefaultHasher, Hash, Hasher},
    time::Instant,
};

/// The preview shows each sample at once while the display is on, which already glides. Nothing
/// moves behind the clock or the screensaver of a dimmed display either.
pub fn rests(s: &Deck) -> bool {
    s.active && s.controller.is_none() || s.strip.still()
}

/// The way of a chart to `data`. This is only for its geometry. Labels, alerts and history use
/// the raw measurement.
pub fn glides(s: &Deck, key: impl Hash, data: &[Option<f32>]) -> Glide {
    let data: Vec<_> = data.iter().map(|v| v.filter(|x| x.is_finite())).collect();
    if s.chart_settings.speed == Speed::Off || rests(s) {
        return Glide::rest(&data);
    }
    let mut hash = DefaultHasher::new();
    (s.controller.is_some(), s.profile, key).hash(&mut hash);
    s.activity.motion.0.lock().unwrap().glide(
        hash.finish(),
        &data,
        Instant::now(),
        s.chart_settings.speed,
    )
}

pub fn glide(s: &Deck, key: impl Hash, v: f32) -> Glide {
    glides(s, key, &[Some(v)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_rests_while_the_display_is_on() {
        let mut s = crate::init();
        glide(&s, "rest", 0.);
        assert!(glide(&s, "rest", 80.).going());
        s.active = true;
        assert!(!glide(&s, "rest", 80.).going());
    }
}
