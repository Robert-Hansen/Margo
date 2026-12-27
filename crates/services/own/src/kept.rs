//! What a widget is made of. It is kept with the widget, and can be saved to a file for others.
use super::secret;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// What the file says it is, and its version.
const PART: &str = "margo-widget";
const FORMAT: u64 = 1;
/// The longest time between two questions, in minutes.
const LONGEST: u32 = 24 * 60;
/// The longest address.
const LONG: usize = 1500;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Look {
    #[default]
    Number,
    Graph,
    Ring,
    Text,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Kept {
    pub address: String,
    /// An address from a file. Nobody is asked before the person here agrees.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub offered: String,
    /// Where the value is in the answer, as a JSON pointer. None before somebody chose.
    pub value: Option<String>,
    pub look: Look,
    pub name: String,
    /// What stands behind the value.
    pub unit: String,
    /// In minutes.
    pub every: u32,
    /// Where the ring is empty, and where it is full.
    pub low: f64,
    pub high: f64,
}

impl Default for Kept {
    fn default() -> Self {
        Self {
            address: String::new(),
            offered: String::new(),
            value: None,
            look: Look::Number,
            name: String::new(),
            unit: String::new(),
            every: 10,
            low: 0.,
            high: 100.,
        }
    }
}

/// The address as it is asked, if it can be. The player looks again before it asks.
pub fn address(typed: &str) -> Option<String> {
    let typed = typed.trim();
    let typed = if typed.contains("://") {
        typed.to_owned()
    } else {
        format!("https://{typed}")
    };
    let odd = |c: char| c.is_whitespace() || c.is_control() || c == '\\';
    if typed.len() > LONG || typed.contains(odd) {
        return None;
    }
    let (scheme, host) = place(&typed)?.split_once("://")?;
    let allowed = scheme == "https" || scheme == "http";
    (allowed && !host.is_empty() && !host.contains('@')).then_some(typed)
}

/// The start of an address, up to the path. A key belongs to it.
pub fn place(address: &str) -> Option<&str> {
    let start = address.find("://")? + 3;
    let end = address[start..].find(['/', '?', '#']);
    Some(&address[..end.map_or(address.len(), |end| start + end)])
}

fn short(text: &mut String, most: usize) {
    text.retain(|c| !c.is_control());
    if let Some((end, _)) = text.char_indices().nth(most) {
        text.truncate(end)
    }
}

impl Kept {
    pub const NAME: usize = 40;
    pub const UNIT: usize = 12;

    pub fn read(text: &str) -> Self {
        let mut kept: Self = serde_json::from_str(text).unwrap_or_default();
        kept.tidy();
        kept
    }

    pub fn write(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// Files come from anywhere.
    fn tidy(&mut self) {
        self.address = address(&self.address).unwrap_or_default();
        self.offered = address(&self.offered).unwrap_or_default();
        short(&mut self.name, Self::NAME);
        short(&mut self.unit, Self::UNIT);
        self.every = self.every.clamp(1, LONGEST);
        if !self.low.is_finite() || !self.high.is_finite() || self.low == self.high {
            (self.low, self.high) = (0., 100.)
        }
    }

    /// The same widget for somebody else, without keys.
    pub fn bare(&self) -> Self {
        Self {
            address: secret::bare(&self.address),
            offered: secret::bare(&self.offered),
            ..self.clone()
        }
    }

    /// Only shows where the address leads, as it came from a file.
    pub fn offer(&mut self) {
        if !self.address.is_empty() {
            self.offered = std::mem::take(&mut self.address)
        }
    }

    /// The file for others.
    pub fn file(&self) -> String {
        format!("{:#}", json!({PART: FORMAT, "widget": self.bare()}))
    }

    pub fn from_file(text: &str) -> Option<Self> {
        let mut file: Value = serde_json::from_str(text).ok()?;
        if file[PART].as_u64()? != FORMAT {
            return None;
        }
        let mut kept: Self = serde_json::from_value(file["widget"].take()).ok()?;
        kept.tidy();
        (!kept.address.is_empty()).then_some(kept)
    }

    /// Minutes that somebody typed, if they make sense.
    pub fn typed_every(text: &str) -> Option<u32> {
        let every = text.trim().parse().ok()?;
        (1..=LONGEST).contains(&every).then_some(every)
    }

    /// Both ends of the ring, if they make sense.
    pub fn typed_ends(low: &str, high: &str) -> Option<(f64, f64)> {
        let end = |text: &str| {
            let end: f64 = text.trim().replace(',', ".").parse().ok()?;
            end.is_finite().then_some(end)
        };
        let (low, high) = (end(low)?, end(high)?);
        (low != high).then_some((low, high))
    }

    /// How full the ring is.
    pub fn part(&self, number: f64) -> f32 {
        ((number - self.low) / (self.high - self.low)).clamp(0., 1.) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_that_can_be_asked() {
        let same = "https://a.com/x?y=1";
        assert_eq!(address(same).as_deref(), Some(same));
        assert_eq!(address(" a.com/x ").as_deref(), Some("https://a.com/x"));
        assert!(address("http://192.168.1.5:8080/state").is_some());
        for bad in [
            "",
            "https://",
            "file:///x",
            "https://me@a.com",
            "https://a.com/ b",
            "https://a.com\\@b.com/",
        ] {
            assert_eq!(address(bad), None, "{bad}");
        }
        assert_eq!(place(same), Some("https://a.com"));
        assert_eq!(place("https://a.com:8443"), Some("https://a.com:8443"));
        assert_eq!(place("https://a.com?x=/"), Some("https://a.com"));
    }

    #[test]
    fn a_file_brings_the_widget_back() {
        let kept = Kept {
            address: "https://a.com/x".into(),
            value: Some("/wind/speed".into()),
            look: Look::Ring,
            high: 30.,
            ..Kept::default()
        };
        assert_eq!(Kept::from_file(&kept.file()), Some(kept.clone()));
        assert_eq!(Kept::read(&kept.write()), kept);
        assert_eq!(Kept::from_file("{}"), None);
        assert_eq!(Kept::from_file(&kept.write()), None);
    }

    #[test]
    fn a_file_with_odd_values_does_no_harm() {
        let name = "x".repeat(900);
        let odd = json!({PART: 1, "widget": {
            "address": "https://a.com", "every": 0, "low": 5, "high": 5, "name": name,
        }});
        let kept = Kept::from_file(&odd.to_string()).unwrap();
        assert_eq!((kept.every, kept.low, kept.high), (1, 0., 100.));
        assert_eq!(kept.name.len(), Kept::NAME);
        let elsewhere = json!({PART: 1, "widget": {"address": "file:///etc/passwd"}});
        assert_eq!(Kept::from_file(&elsewhere.to_string()), None);
    }

    #[test]
    fn the_ring_goes_from_one_end_to_the_other() {
        let mut kept = Kept::default();
        (kept.low, kept.high) = Kept::typed_ends("-10", "30,0").unwrap();
        assert_eq!([-20., 10., 99.].map(|n| kept.part(n)), [0., 0.5, 1.]);
        assert_eq!(Kept::typed_ends("4", "4"), None);
    }
}
