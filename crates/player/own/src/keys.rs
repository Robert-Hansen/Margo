//! The keys of services, one for each place on the internet.
use margo_player_engine::vault::Vault;
use serde_json::{Map, Value, json};

/// Stands in an address where the key goes.
const HOLE: &str = "{key}";

pub struct Keys(Vault);

impl Keys {
    pub const SAVED: Self = Self(Vault("Margo - Own widgets"));

    fn all(&self) -> Result<Map<String, Value>, ()> {
        let saved = self.0.load()?.unwrap_or_default();
        Ok(serde_json::from_str(&saved).unwrap_or_default())
    }

    pub fn load(&self, place: &str) -> Result<Option<String>, ()> {
        let all = self.all()?;
        Ok(all.get(place).and_then(Value::as_str).map(String::from))
    }

    /// An empty one is taken out.
    pub fn save(&self, place: &str, key: &str) -> Result<(), ()> {
        let mut all = self.all()?;
        if key.is_empty() {
            all.shift_remove(place);
        } else {
            all.insert(place.into(), json!(key));
        }
        if all.is_empty() {
            self.0.clear()
        } else {
            self.0.save(&Value::Object(all).to_string())
        }
    }
}

/// The start of an address, up to the path.
pub fn place(address: &str) -> Option<&str> {
    let start = address.find("://")? + 3;
    let end = address[start..].find(['/', '?', '#']);
    Some(&address[..end.map_or(address.len(), |end| start + end)])
}

/// Puts the key where the address wants it. Says whether it did.
pub fn fill(address: &str, key: Option<&str>) -> (String, bool) {
    let start = place(address).map_or(0, str::len);
    let (host, rest) = address.split_at(start);
    match key {
        Some(key) if rest.contains(HOLE) => {
            (host.to_owned() + &rest.replace(HOLE, &safe(key)), true)
        }
        _ => (address.into(), false),
    }
}

/// As it can stand in an address.
fn safe(key: &str) -> String {
    let one = |b: u8| match b {
        b'0'..=b'9' | b'a'..=b'z' | b'A'..=b'Z' | b'-' | b'.' | b'_' | b'~' => {
            char::from(b).to_string()
        }
        _ => format!("%{b:02X}"),
    };
    key.bytes().map(one).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_only_goes_behind_the_host() {
        let filled = |address| fill(address, Some("k/1"));
        assert_eq!(
            filled("https://a.com/{key}/x?y={key}"),
            ("https://a.com/k%2F1/x?y=k%2F1".into(), true)
        );
        assert!(!filled("https://{key}.com/").1);
        assert!(!fill("https://a.com/{key}", None).1);
    }

    #[test]
    #[ignore = "uses the password store of this computer"]
    fn keys_are_kept_apart() {
        let keys = Keys(Vault("Margo test - Own widgets"));
        keys.save("https://a.com", "one").unwrap();
        keys.save("https://b.com", "two").unwrap();
        assert_eq!(keys.load("https://a.com"), Ok(Some("one".into())));
        keys.save("https://a.com", "").unwrap();
        assert_eq!(keys.load("https://a.com"), Ok(None));
        assert_eq!(keys.load("https://b.com"), Ok(Some("two".into())));
        keys.save("https://b.com", "").unwrap();
        assert_eq!(keys.load("https://b.com"), Ok(None))
    }
}
