//! Widgets that people make themselves: where the value comes from, which one it is, and how it
//! looks.
mod kept;
mod secret;
mod state;
mod values;

pub use kept::{Kept, Look, address};
pub use secret::split;
pub use state::{Fault, Point, Shared, State, watch};
pub use values::{Row, number, plain, rows, text, written};
