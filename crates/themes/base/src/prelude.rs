//! Everything a theme needs: `use margo_themes_base::prelude::*;`
pub use crate::studio;
pub use crate::themes::{draw::*, motion, painted::*, sensors::*, *};
pub use crate::{ink, label};
pub use margo_platform::{Written, kinds, t};
pub use rune::{Color, El, LineCap, Shape, canvas, col, el, oklcha, row, text};
pub use std::f32::consts::{PI, TAU};
