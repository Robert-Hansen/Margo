//! The views of a chart, and how large each may be.
use super::*;

pub const VIEWS: [&str; 7] = [
    id!("charts-view-line"),
    id!("charts-view-bars"),
    id!("charts-view-heatmap"),
    id!("charts-view-range"),
    id!("charts-view-histogram"),
    id!("charts-view-scatter"),
    id!("sensors-value"),
];

// The upper nibble of GRID5's widget flags holds the chart view and the
// user's comparison choice. Zero is reserved for preset and legacy charts.
pub fn decode_face(face: u8) -> Option<(usize, bool)> {
    let code = face.checked_sub(1)? as usize;
    (code / 2 < VIEWS.len()).then_some((code / 2, code % 2 == 1))
}

pub fn limits(face: u8) -> Option<([i32; 4], i32, i32)> {
    let (view, two) = decode_face(face)?;
    // [minimum width, minimum height, maximum width, maximum height],
    // followed by the usable grid aspect ratio in hundredths.
    Some(match (view, two) {
        (0, false) => ([5, 3, 24, 8], 155, 380),
        (0, true) => ([7, 4, 24, 12], 110, 265),
        (1, false) => ([5, 3, 18, 8], 125, 285),
        (1, true) => ([6, 4, 20, 12], 95, 220),
        (2, false) => ([5, 2, 18, 5], 210, 400),
        (2, true) => ([6, 4, 20, 9], 130, 290),
        (3, false) => ([6, 2, 18, 5], 225, 400),
        (3, true) => ([7, 4, 20, 9], 145, 300),
        (4, false) => ([6, 3, 18, 8], 125, 260),
        (4, true) => ([7, 4, 20, 12], 100, 215),
        (5, _) => ([7, 4, 18, 12], 105, 205),
        (6, false) => ([3, 2, 10, 6], 110, 205),
        (6, true) => ([4, 3, 12, 10], 80, 155),
        _ => return None,
    })
}
