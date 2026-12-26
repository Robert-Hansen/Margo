//! A new look that spreads over the old one like ink, from the place where it was picked.
pub use margo_core::flair::wipe::*;

use super::*;

/// Somebody picks another look with the pointer. Only that spreads, nothing that Windows or
/// another profile changes.
pub fn spill(s: &Deck) {
    let place = if cfg!(any(test, feature = "testing")) {
        None
    } else {
        platform::pointer()
    };
    let display = s.displays.get(s.selected).zip(place).map(|(d, (at, _))| {
        // The nearest place on the display, so it comes from the side of the window.
        let near = |at: f32, start: i32, long: u32| (at - start as f32).clamp(0., long as f32);
        let k = 1. / d.scale as f32;
        [
            near(at[0], d.position.0, d.size.0) * k,
            near(at[1], d.position.1, d.size.1) * k,
        ]
    });
    *drop_at().lock().unwrap() = Some(Drop {
        at: Instant::now(),
        from: [display, place.map(|p| p.1)],
    })
}
