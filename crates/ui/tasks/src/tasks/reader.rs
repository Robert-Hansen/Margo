//! Which apps are open, how they are doing and what they use. It looks every two seconds, and
//! only while a widget on the open screen shows it.
pub use margo_ui_kit::tasks::reader::App;
pub use margo_ui_kit::tasks::reader::*;
pub use system::close;
pub use system::front;
pub use system::fronts;
pub use system::gentle;
pub use system::gentles;
pub use system::graphics;
pub use system::hangs;
pub use system::installed;

use super::*;
#[cfg(not(windows))]
use posix as system;
use std::sync::atomic::Ordering;
#[cfg(windows)]
use win as system;

/// Runs once a second on the controller.
pub fn watch(s: &Deck) {
    let shown = s
        .layouts
        .get(s.page)
        .is_some_and(|list| layout::seen(list).any(|r| shows(r.kind)));
    if cfg!(any(test, feature = "testing")) || !shown || !(s.active || platform::in_front()) {
        return;
    }
    WANTED.store(clock(), Ordering::Relaxed);
    let mut busy = BUSY.lock().unwrap();
    if !*busy {
        *busy = true;
        let _ = std::thread::Builder::new().name("tasks".into()).spawn(run);
    }
}
