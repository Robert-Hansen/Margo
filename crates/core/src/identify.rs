pub use margo_look::identify::*;

use super::*;

#[derive(Default)]
pub struct Identify {
    pub app: Option<rune::AppHandle<Deck>>,
    pub badges: Vec<rune::OverlayHandle<usize>>,
    pub until: Option<Instant>,
    pub style_at: Option<Instant>,
}

impl Identify {
    pub fn poll(&mut self, tx: &mut Tx) {
        let Some(until) = self.until else { return };
        // AppHandle queues window creation for the next event-loop turn.
        if let Some(at) = self.style_at {
            if let Some(wait) = at.checked_duration_since(Instant::now()) {
                tx.wake_after(wait);
            } else {
                platform::utility_window();
                self.style_at = None;
            }
        }
        if let Some(wait) = until.checked_duration_since(Instant::now()) {
            tx.wake_after(wait)
        } else {
            for h in self.badges.drain(..) {
                h.close()
            }
            self.until = None;
        }
    }
}
