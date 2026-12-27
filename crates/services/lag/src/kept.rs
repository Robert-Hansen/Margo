//! What people chose. It stays when Margo closes.
use margo_platform::profiles;
use serde::{Deserialize, Serialize};

const FILE: &str = "lag.json";

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Kept {
    /// The server, or nothing for the internet as a whole.
    pub server: String,
    /// From how many milliseconds on it is slow.
    pub slow: u32,
}

impl Default for Kept {
    fn default() -> Self {
        Self {
            server: String::new(),
            slow: 100,
        }
    }
}

impl Kept {
    pub fn load() -> Self {
        let stored = profiles::stored();
        let kept: Self = stored
            .then(|| profiles::json(0, FILE))
            .flatten()
            .unwrap_or_default();
        // A file that somebody changed by hand must not stop Margo.
        Self {
            server: host(&kept.server).unwrap_or_default(),
            slow: kept.slow.clamp(10, 2000),
        }
    }

    pub fn save(&self) {
        if !profiles::stored() {
            return;
        }
        let text = serde_json::to_vec(self).unwrap_or_default();
        if profiles::write(0, FILE, &text).is_err() {
            margo_log::warning("connections", "The server to measure could not be saved")
        }
    }

    /// Takes over a number that somebody typed. None when it makes no sense.
    pub fn limit(&mut self, text: &str) -> Option<()> {
        let slow: u32 = text.trim().parse().ok()?;
        self.slow = (10..=2000).contains(&slow).then_some(slow)?;
        Some(())
    }
}

/// The name in what somebody typed or copied, such as `https://example.com:25565/play`. Empty
/// stays empty. None when it is no name.
pub fn host(text: &str) -> Option<String> {
    let text = text.trim();
    let text = text.split_once("://").map_or(text, |(_, rest)| rest);
    let text = text.split(['/', '?', '#']).next()?;
    let text = text.rsplit_once('@').map_or(text, |(_, rest)| rest);
    // More than one colon is an address of the new kind, which cannot be asked.
    if text.matches(':').count() > 1 {
        return None;
    }
    let text = text.split(':').next()?.trim_end_matches('.');
    let part = |part: &str| {
        let fits = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
        !part.is_empty() && part.len() < 64 && !part.starts_with('-') && part.chars().all(fits)
    };
    let fine = text.is_empty() || text.len() < 254 && text.split('.').all(part);
    fine.then(|| text.to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_server_in_many_spellings() {
        for text in [
            "play.example.com",
            " Play.Example.com. ",
            "play.example.com:25565",
            "https://play.example.com/world?a=b",
            "steam://kim@play.example.com:27015",
        ] {
            assert_eq!(host(text).as_deref(), Some("play.example.com"), "{text}");
        }
        assert_eq!(host("203.0.113.7:27015").as_deref(), Some("203.0.113.7"));
        assert_eq!(host("  ").as_deref(), Some(""));
        for text in ["two words", "-n", "a..b", "ex;ample", "2001:db8::1"] {
            assert_eq!(host(text), None, "{text}");
        }
    }

    #[test]
    fn a_limit_makes_sense() {
        let mut kept = Kept::default();
        assert_eq!(kept.limit(" 60 "), Some(()));
        for text in ["", "9", "2001", "-60", "fast"] {
            assert_eq!(kept.limit(text), None, "{text}");
        }
        assert_eq!(kept.slow, 60);
    }
}
