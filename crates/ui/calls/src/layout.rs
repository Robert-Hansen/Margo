pub use margo_ui_kit::layout::*;

use super::*;

pub fn voice_sample(w: i32, h: i32) -> Widget {
    Widget {
        id: fresh_id(),
        ..rect(voice::KIND, 0, 0, w, h)
    }
}
