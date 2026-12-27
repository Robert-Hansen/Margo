pub use margo_ui_settings::window_memory::*;

use super::*;
use rune::WindowPlacement;

/// The smallest window, in points.
pub const LEAST: (f32, f32) = (640., 420.);
/// The smallest window that has room for everything at its normal size.
pub const ROOM: (f32, f32) = (1000., 660.);

/// How large the main window is drawn, for its size in points at the zoom `now`. A small or
/// strongly scaled screen gets the same window, only smaller.
pub fn zoom((w, h): (f32, f32), now: f32) -> f32 {
    let fit = (w * now / ROOM.0).min(h * now / ROOM.1).min(1.);
    // Whole steps, so that rounding does not change it back and forth.
    ((fit * 200. + 0.01).floor() / 200.).max(0.4)
}

/// `size` in points, or less where a screen with `area` pixels has no room for it.
pub fn fitted(size: (f32, f32), area: (u32, u32), scale: f64) -> (f32, f32) {
    let most = |v: u32| v as f32 / scale.max(0.25) as f32;
    (
        size.0.min(most(area.0)).max(LEAST.0),
        size.1.min(most(area.1)).max(LEAST.1),
    )
}

pub fn changed(s: &mut Deck, p: WindowPlacement, tx: &mut Tx) -> bool {
    let memory = &mut s.setup.startup.window;
    #[cfg(target_os = "linux")]
    {
        memory.positioned = true;
    }
    memory.update(p);
    memory.poll(tx);
    false
}

// Wayland only reports geometry. The compositor owns desktop placement.
#[cfg(target_os = "linux")]
pub fn geometry(s: &mut Deck, g: rune::WindowGeometry, tx: &mut Tx) -> bool {
    let memory = &mut s.setup.startup.window;
    if !memory.positioned && g.has_output {
        memory.update(WindowPlacement {
            position: memory.saved.map_or((0, 0), |v| v.position),
            content_size: g.physical_size,
            scale: g.scale_factor,
            maximized: g.maximized,
            full_screen: g.full_screen,
            ..Default::default()
        });
        memory.poll(tx);
    }
    false
}

pub fn finish(s: &mut Deck, _: &mut Tx) {
    game::stop();
    s.day.lock().unwrap().finish();
    s.links.lock().unwrap().leave();
    s.setup.startup.window.flush()
}
