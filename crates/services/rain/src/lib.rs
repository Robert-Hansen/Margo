//! Rain in the next two hours. MET Norway has it for the Nordics, every five minutes, and
//! Open-Meteo for everywhere else, every quarter of an hour. Open-Meteo also has the hours after.
mod ask;
mod read;
mod remind;
mod state;
mod story;

pub use read::{Hour, Rain, Source, Wide, snows};
pub use remind::{Reminder, Told};
pub use state::{Shared, State, watch};
pub use story::{Story, clock, story};

/// Its name, latitude and longitude, as the other weather widgets keep it.
pub type Place = (String, f64, f64);

/// Less than this, in millimetres an hour, is dry.
pub const DRY: f32 = 0.1;
/// How far the widget looks, in seconds.
pub const AHEAD: i64 = 2 * 3600;
const MINUTE: i64 = 60;
