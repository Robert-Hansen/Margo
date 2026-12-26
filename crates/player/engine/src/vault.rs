use keyring::{Entry, Error};

// Leave room for the length prefix under the Windows credential blob limit.
// Write the first part last so a partial save cannot be restored.
const PART: usize = 2048;
const LIMIT: usize = 8;
pub const SERVICE: &str = "Edge Deck - YouTube Music";

pub struct Vault(pub &'static str);

impl Vault {
    fn entry(&self, n: usize) -> Result<Entry, ()> {
        Entry::new(self.0, &format!("session-{n}")).map_err(|_| ())
    }

    pub fn clear(&self) -> Result<(), ()> {
        let mut result = Ok(());
        for i in 0..LIMIT {
            match self.entry(i)?.delete_credential() {
                Ok(()) | Err(Error::NoEntry) => (),
                Err(_) => result = Err(()),
            }
        }
        result
    }

    pub fn save(&self, value: &str) -> Result<(), ()> {
        self.clear()?;
        let data = value.as_bytes();
        if data.is_empty() || data.len() > LIMIT * PART {
            return Err(());
        }
        let mut first = (data.len() as u32).to_le_bytes().to_vec();
        first.extend_from_slice(&data[..data.len().min(PART)]);
        for (i, chunk) in data.chunks(PART).enumerate().skip(1) {
            self.entry(i)?.set_secret(chunk).map_err(|_| ())?;
        }
        self.entry(0)?.set_secret(&first).map_err(|_| ())
    }

    pub fn load(&self) -> Result<Option<String>, ()> {
        let head = match self.entry(0)?.get_secret() {
            Ok(b) => b,
            Err(Error::NoEntry) => return Ok(None),
            Err(_) => return Err(()),
        };
        let size =
            u32::from_le_bytes(head.get(..4).ok_or(())?.try_into().map_err(|_| ())?) as usize;
        if !(1..=LIMIT * PART).contains(&size) {
            return Err(());
        }
        let mut value = head[4..].to_vec();
        for n in 1..size.div_ceil(PART) {
            value.extend(self.entry(n)?.get_secret().map_err(|_| ())?);
        }
        if value.len() != size {
            return Err(());
        }
        String::from_utf8(value).map(Some).map_err(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "uses isolated OS test credentials"]
    fn round_trip() {
        let store = Vault("Margo temporary vault integration test");
        assert!(store.load().unwrap().is_none());
        let sample = "x".repeat(PART * 2 + 30);
        store.save(&sample).unwrap();
        assert_eq!(store.load().unwrap(), Some(sample));
        store.save("replacement").unwrap();
        assert_eq!(store.load().unwrap().as_deref(), Some("replacement"));
        store.clear().unwrap();
        assert!(store.load().unwrap().is_none());
    }
}
