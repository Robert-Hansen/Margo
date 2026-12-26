pub use margo_ui_unpack::output::*;

use super::*;

pub fn requested(s: &Deck) -> bool {
    s.active || s.setup.pending_output.as_ref().is_some_and(|p| p.enabled)
}

/// Wayland ends a program whose window draws before the desktop gave it a size. A display that
/// is there from the first moment can do that, so it waits until the app runs.
#[cfg(target_os = "linux")]
pub fn restore_soon(s: &mut Deck, app: rune::AppHandle<Deck>) {
    if !platform::wayland() {
        return restore(s);
    }
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(500));
        app.update(|s, _| restore(s))
    });
}
