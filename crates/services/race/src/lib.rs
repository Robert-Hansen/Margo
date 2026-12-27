//! Reads what a racing game sends about the race, and compares the lap with the best one.
//! F1 25 is the only game so far. It sends to a port of this computer when people turn that on.
mod f1;
mod kept;
mod state;
mod trace;

pub use f1::Lap;
pub use kept::Kept;
pub use state::{Mode, Race, Shared, State, watch};

/// How many a car has. They are always in this order: front left, front right, rear left, rear
/// right.
pub const WHEELS: usize = 4;
