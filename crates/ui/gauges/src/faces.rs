pub use margo_ui_instruments::faces::names;
pub use margo_ui_instruments::faces::*;

use super::*;

pub fn duration(s: &Deck, face: u8, title: &str, parts: &[(u64, &str)], w: f32, h: f32) -> El {
    let n = parts.len() as f32;
    let u = (w / 340.).min(h / 240.);
    let mut body = if face == 1 {
        row().gap(9. * u)
    } else {
        col().gap(5. * u)
    };
    for &(number, unit) in parts {
        let value = format!("{number:02}");
        let cell = if face == 1 {
            let width = 310. * u / n;
            let size = (width / (0.68 * value.len() as f32)).min(54. * u);
            col()
                .size(width, 124. * u)
                .radius(15. * u)
                .fill(ink(0.24))
                .center()
                .gap(3. * u)
                .child(label(&value, size, ink(1.)))
                .child(label(unit, 18. * u, ink(0.8)))
        } else {
            row()
                .size(244. * u, 52. * u)
                .center_y()
                .justify_between()
                .child(label(unit, 22. * u, ink(0.8)))
                .child(label(&value, 38. * u, ink(1.)))
        };
        body = body.child(cell)
    }
    col()
        .center()
        .gap(12. * u)
        .child(label(title, 22. * u, tint(s)))
        .child(body)
}
