use super::*;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Somebody touched something that then moves for a while.
#[derive(Clone, Copy)]
struct Touch {
    start: Instant,
    secs: f32,
    by: f32,
}

/// The touches of dice, coins and glasses that still move, by the id of their widget.
#[derive(Clone, Default)]
pub struct Rolls(Arc<Mutex<HashMap<u64, Vec<Touch>>>>);

impl Rolls {
    /// Lets a widget move for `secs`, here and on the display. `by` is how much it changed.
    pub fn start(s: &Deck, id: u64, secs: f32, by: f32) {
        if s.chart_settings.still {
            return;
        }
        let start = Instant::now();
        let touch = Touch { start, secs, by };
        s.rolls.0.lock().unwrap().entry(id).or_default().push(touch);
        if let Some(app) = &s.controller {
            app.update(|_, tx| tx.wake_after(Duration::ZERO))
        }
    }

    pub fn active(&self) -> bool {
        let mut rolls = self.0.lock().unwrap();
        rolls.retain(|_, touches| {
            // A little longer, so that the last picture shows it at rest.
            touches.retain(|t| t.start.elapsed().as_secs_f32() < t.secs + 0.07);
            !touches.is_empty()
        });
        !rolls.is_empty()
    }

    /// How far the last touch has come, from 0 to 1.
    pub fn progress(&self, id: u64) -> f32 {
        let rolls = self.0.lock().unwrap();
        rolls
            .get(&id)
            .and_then(|v| v.last())
            .map_or(1., |t| (t.start.elapsed().as_secs_f32() / t.secs).min(1.))
    }

    /// Seconds since each touch, and how much it changed.
    pub fn touches(&self, id: u64) -> Vec<[f32; 2]> {
        let rolls = self.0.lock().unwrap();
        let touches = rolls.get(&id).into_iter().flatten();
        touches
            .map(|t| [t.start.elapsed().as_secs_f32(), t.by])
            .collect()
    }
}
