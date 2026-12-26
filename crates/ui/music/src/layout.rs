pub use margo_ui_kit::layout::*;

use super::*;

pub fn music_sample(x: i32, y: i32, w: i32, h: i32) -> Widget {
    Widget {
        id: fresh_id(),
        mode: 1,
        ..rect(ytm::KIND, x, y, w, h)
    }
}
