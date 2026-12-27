//! What people chose. It stays when Margo closes.
use margo_platform::profiles;
use serde::{Deserialize, Serialize};

const FILE: &str = "race.json";

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Kept {
    /// Where the game sends to.
    pub port: u16,
    /// Whether the game runs on something else, such as a console.
    pub away: bool,
    /// From how many degrees Celsius on a tyre is too hot.
    pub hot: u8,
    pub miles: bool,
}

impl Default for Kept {
    fn default() -> Self {
        Self {
            // The one the game has at first.
            port: 20777,
            away: false,
            hot: 105,
            miles: false,
        }
    }
}

impl Kept {
    pub fn load() -> Self {
        let stored = profiles::stored();
        let kept: Option<Self> = stored.then(|| profiles::json(0, FILE)).flatten();
        // A file that somebody changed by hand must not stop Margo.
        let kept = kept.unwrap_or_default();
        Self {
            port: kept.port.max(1024),
            hot: kept.hot.clamp(50, 200),
            ..kept
        }
    }

    pub fn save(&self) {
        if !profiles::stored() {
            return;
        }
        let text = serde_json::to_vec(self).unwrap_or_default();
        if profiles::write(0, FILE, &text).is_err() {
            margo_log::warning("race", "The settings for races could not be saved")
        }
    }

    /// Takes over a port that somebody typed. None when it makes no sense.
    pub fn typed_port(&mut self, text: &str) -> Option<()> {
        let port: u16 = text.trim().parse().ok()?;
        self.port = Some(port).filter(|port| *port >= 1024)?;
        Some(())
    }

    /// The same for the heat.
    pub fn typed_hot(&mut self, text: &str) -> Option<()> {
        let hot: u8 = text.trim().parse().ok()?;
        self.hot = Some(hot).filter(|hot| (50..=200).contains(hot))?;
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_makes_sense_is_taken_over() {
        let mut kept = Kept::default();
        assert!(kept.typed_port(" 20778 ").is_some() && kept.typed_hot("98").is_some());
        for text in ["", "80", "70000", "-1", "F1"] {
            assert_eq!(kept.typed_port(text), None, "{text}");
        }
        for text in ["", "49", "201", "300", "hot"] {
            assert_eq!(kept.typed_hot(text), None, "{text}");
        }
        assert_eq!((kept.port, kept.hot), (20778, 98));
    }
}
