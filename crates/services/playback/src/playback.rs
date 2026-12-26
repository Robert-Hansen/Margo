use super::*;
use std::path::PathBuf;

#[derive(Clone, Copy)]
pub struct State {
    pub start: f64,
    pub end: Option<f64>,
    pub repeat: bool,
    pub offset: [f32; 2],
    pub ended: bool,
    pub controls: u8,
    pub revealed: Option<Instant>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            start: 0.,
            end: None,
            repeat: true,
            offset: [0.5; 2],
            ended: false,
            controls: 0,
            revealed: None,
        }
    }
}

impl State {
    pub fn range(&self, total: f64) -> (f64, f64) {
        let end = self.end.unwrap_or(total).min(total);
        if end <= self.start {
            (0., total)
        } else {
            (self.start, end)
        }
    }
}

/// When a window last showed a video, and whether it was paused because none did.
pub struct Seen {
    pub at: Instant,
    pub resting: bool,
}

/// Screens are built every second.
pub const UNSEEN: Duration = Duration::from_millis(2500);
pub type Saved = (PathBuf, f64, Option<f64>, bool, [f32; 2]);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn section_bounds() {
        let mut state = State::default();
        assert_eq!(state.range(8.), (0., 8.));
        state.start = 3.;
        state.end = Some(6.);
        assert_eq!(state.range(8.), (3., 6.));
        assert_eq!(state.range(2.), (0., 2.));
    }
}
