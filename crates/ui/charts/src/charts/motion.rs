pub use margo_ui_kit::charts::motion::*;

use super::Deck;
use std::{
    hash::{DefaultHasher, Hash, Hasher},
    time::Instant,
};

/// The preview shows each sample at once while the display is on. Gliding there would build the
/// whole main window again for every picture, for something that already glides on the display.
pub fn rests(s: &Deck) -> bool {
    s.active && s.controller.is_none()
}

// Store normalized geometry only. Labels, alerts and history use the raw measurement.
pub fn tween(s: &Deck, key: impl Hash, data: &mut [Option<f32>]) {
    for v in data.iter_mut() {
        *v = v.filter(|x| x.is_finite());
    }
    if s.chart_settings.speed == Speed::Off || rests(s) {
        return;
    }
    let mut hash = DefaultHasher::new();
    (s.controller.is_some(), s.profile, key).hash(&mut hash);
    s.activity.motion.0.lock().unwrap().render(
        hash.finish(),
        data,
        Instant::now(),
        s.chart_settings.speed,
    );
}

pub fn value(s: &Deck, key: impl Hash, v: f32) -> f32 {
    let mut a = [Some(v)];
    tween(s, key, &mut a);
    a[0].unwrap_or_default()
}

pub fn values(s: &Deck, key: impl Hash, data: &mut [f32]) {
    let mut a: Vec<_> = data.iter().copied().map(Some).collect();
    tween(s, key, &mut a);
    for (x, v) in data.iter_mut().zip(a) {
        *x = v.unwrap_or_default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_rests_while_the_display_is_on() {
        let mut s = crate::init();
        value(&s, "rest", 0.);
        assert_eq!(value(&s, "rest", 80.), 0.);
        s.active = true;
        assert_eq!(value(&s, "rest", 80.), 80.);
    }
}
