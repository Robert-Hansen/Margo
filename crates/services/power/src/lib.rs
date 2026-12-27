//! What electricity costs, hour by hour, and when to start something that needs a lot of it.
//! The place decides who publishes the prices, the currency and the clock. Where nobody does,
//! people type their own prices.
mod areas;
mod ask;
mod best;
mod kept;
mod money;
mod read;
mod state;
mod story;
mod time;

pub use areas::{AREAS, Area, Source, area};
pub use best::{Best, Slot, average, cheapest, lowest};
pub use kept::{Choice, Fees, Field, Form, JOBS, Job, Kept, Own, Reminder};
pub use money::{MONEY, Money, money};
pub use state::{Adds, Advice, Prices, Shared, State, Told, Why, watch};
pub use story::{Level, Story, story};
pub use time::{Day, Zone, clock, day, local};

/// Its name, latitude and longitude, as the weather widgets keep it.
pub type Place = (String, f64, f64);

const MINUTE: i64 = 60;
const HOUR: i64 = 3600;
