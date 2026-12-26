//! Shared controller styling. Builders keep Rune Kit's native keyboard,
//! accessibility and popup behavior available at each call site.
use super::*;

/// The mark of what is selected, and the fill of the main button.
pub fn mark() -> Color {
    if LIGHT.get() { ink(0.24) } else { ink(0.985) }
}

// A modal commit can settle implicit transforms. Sample each visible turn
// from the controller clock so closing mid-turn reverses from the same angle.
#[derive(Default)]
pub struct Arrows {
    pub turns: std::collections::HashMap<String, Turn>,
}

pub struct Turn {
    pub position: f32,
    pub open: bool,
    pub last: Option<f64>,
}

impl Arrows {
    pub fn target(&mut self, key: &str, open: bool, tx: &mut Tx) {
        let t = self.turns.entry(key.into()).or_insert(Turn {
            position: 0.,
            open,
            last: None,
        });
        t.open = open;
        t.last = None;
        tx.wake_after(Duration::ZERO);
    }

    pub fn tick(&mut self, clock: f64, tx: &mut Tx) -> bool {
        let mut changed = false;
        self.turns.retain(|_, t| {
            if t.open && t.position >= 1. {
                return true;
            }
            let delta = (clock - t.last.replace(clock).unwrap_or(clock)).clamp(0., 0.05) as f32;
            t.position =
                (t.position + if t.open { delta / 0.32 } else { -delta / 0.26 }).clamp(0., 1.);
            changed |= delta > 0.;
            if t.position != if t.open { 1. } else { 0. } {
                tx.wake_after(Duration::from_millis(12));
            }
            t.open || t.position > 0.
        });
        changed
    }
}
