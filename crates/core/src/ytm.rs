pub mod discord;

pub use discord::APP_ID as DISCORD_APP;
pub use margo_music::ytm::appearance;
pub use margo_music::ytm::*;

#[cfg(any(test, feature = "testing"))]
use super::*;

#[cfg(any(test, feature = "testing"))]
pub fn queued(s: &Deck) -> Vec<String> {
    s.ytm.queue.iter().map(|t| t.id.clone()).collect()
}

#[cfg(any(test, feature = "testing"))]
pub fn playing(s: &Deck) -> usize {
    s.ytm.index
}
