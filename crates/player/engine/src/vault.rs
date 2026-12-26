use keyring::{Entry, Error};

// Leave room for the length prefix under the Windows credential blob limit.
// Write the first part last so a partial save cannot be restored.
const PART: usize = 2048;
const LIMIT: usize = 8;
pub const SERVICE: &str = "Edge Deck - YouTube Music";

/// Where the parts lie. A new login is written to the second place first, and counts from the
/// moment it is whole there. So there is always the old one or the new one.
const PLACES: [&str; 2] = ["session", "next"];

pub struct Vault(pub &'static str);

/// The password store of the system. Tests have one in memory.
trait Store {
    fn get(&self, name: &str) -> Result<Option<Vec<u8>>, ()>;
    fn set(&self, name: &str, part: &[u8]) -> Result<(), ()>;
    fn delete(&self, name: &str) -> Result<(), ()>;
}

impl Vault {
    fn entry(&self, name: &str) -> Result<Entry, ()> {
        Entry::new(self.0, name).map_err(|_| ())
    }

    pub fn clear(&self) -> Result<(), ()> {
        clear(self)
    }

    /// If this fails, the old login is still there.
    pub fn save(&self, value: &str) -> Result<(), ()> {
        save(self, value)
    }

    pub fn load(&self) -> Result<Option<String>, ()> {
        load(self)
    }
}

impl Store for Vault {
    fn get(&self, name: &str) -> Result<Option<Vec<u8>>, ()> {
        match self.entry(name)?.get_secret() {
            Ok(part) => Ok(Some(part)),
            Err(Error::NoEntry) => Ok(None),
            Err(_) => Err(()),
        }
    }

    fn set(&self, name: &str, part: &[u8]) -> Result<(), ()> {
        self.entry(name)?.set_secret(part).map_err(|_| ())
    }

    fn delete(&self, name: &str) -> Result<(), ()> {
        match self.entry(name)?.delete_credential() {
            Ok(()) | Err(Error::NoEntry) => Ok(()),
            Err(_) => Err(()),
        }
    }
}

fn clear(store: &impl Store) -> Result<(), ()> {
    // Both, even if one of them fails.
    let [old, new] = PLACES.map(|place| empty(store, place));
    old.and(new)
}

/// The first part goes first, so that the rest does not count any more.
fn empty(store: &impl Store, place: &str) -> Result<(), ()> {
    let mut result = Ok(());
    for i in 0..LIMIT {
        result = result.and(store.delete(&format!("{place}-{i}")))
    }
    result
}

fn save(store: &impl Store, value: &str) -> Result<(), ()> {
    if value.is_empty() || value.len() > LIMIT * PART {
        return Err(());
    }
    let [place, next] = PLACES;
    // The last save stopped before this one could move.
    if let Ok(Some(left)) = read(store, next) {
        write(store, place, &left)?
    }
    write(store, next, value)?;
    // The new login counts now. What fails from here on is done again by the next save.
    if write(store, place, value).is_ok() {
        let _ = empty(store, next);
    }
    Ok(())
}

fn write(store: &impl Store, place: &str, value: &str) -> Result<(), ()> {
    empty(store, place)?;
    let data = value.as_bytes();
    let mut first = (data.len() as u32).to_le_bytes().to_vec();
    first.extend_from_slice(&data[..data.len().min(PART)]);
    for (i, chunk) in data.chunks(PART).enumerate().skip(1) {
        store.set(&format!("{place}-{i}"), chunk)?;
    }
    store.set(&format!("{place}-0"), &first)
}

fn load(store: &impl Store) -> Result<Option<String>, ()> {
    let [place, next] = PLACES;
    // A login is only left in the second place when it could not move to the first.
    match read(store, next) {
        Ok(Some(value)) => Ok(Some(value)),
        _ => read(store, place),
    }
}

fn read(store: &impl Store, place: &str) -> Result<Option<String>, ()> {
    let Some(head) = store.get(&format!("{place}-0"))? else {
        return Ok(None);
    };
    let size = u32::from_le_bytes(head.get(..4).ok_or(())?.try_into().map_err(|_| ())?) as usize;
    if !(1..=LIMIT * PART).contains(&size) {
        return Err(());
    }
    let mut value = head[4..].to_vec();
    for n in 1..size.div_ceil(PART) {
        value.extend(store.get(&format!("{place}-{n}"))?.ok_or(())?);
    }
    if value.len() != size {
        return Err(());
    }
    String::from_utf8(value).map(Some).map_err(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        cell::{Cell, RefCell},
        collections::HashMap,
    };

    /// Works until `left` changes were made.
    struct Memory {
        parts: RefCell<HashMap<String, Vec<u8>>>,
        left: Cell<usize>,
    }

    impl Memory {
        fn new() -> Self {
            Self {
                parts: RefCell::default(),
                left: Cell::new(usize::MAX),
            }
        }

        fn step(&self) -> Result<(), ()> {
            self.left.set(self.left.get().checked_sub(1).ok_or(())?);
            Ok(())
        }
    }

    impl Store for Memory {
        fn get(&self, name: &str) -> Result<Option<Vec<u8>>, ()> {
            Ok(self.parts.borrow().get(name).cloned())
        }

        fn set(&self, name: &str, part: &[u8]) -> Result<(), ()> {
            self.step()?;
            self.parts.borrow_mut().insert(name.into(), part.into());
            Ok(())
        }

        fn delete(&self, name: &str) -> Result<(), ()> {
            self.step()?;
            self.parts.borrow_mut().remove(name);
            Ok(())
        }
    }

    /// Saves until `steps` changes were made. Checks that one of both logins is whole.
    fn stop(store: &Memory, value: &str, steps: usize) -> bool {
        let before = load(store).unwrap().unwrap();
        store.left.set(steps);
        let saved = save(store, value).is_ok();
        let whole = store.left.replace(usize::MAX) > 0;
        let found = load(store).unwrap().unwrap();
        assert!(found == if saved { value } else { &*before }, "{steps}");
        whole
    }

    #[test]
    fn saves_that_stop_halfway_leave_a_whole_login() {
        let [old, new, last] = [("o", 3), ("n", 2), ("l", 4)].map(|(c, n)| c.repeat(PART * n + 9));
        for first in 0.. {
            let mut done = false;
            for second in 0.. {
                let store = Memory::new();
                save(&store, &old).unwrap();
                done = stop(&store, &new, first);
                if stop(&store, &last, second) {
                    break;
                }
            }
            if done {
                break;
            }
        }
    }

    #[test]
    fn a_login_that_is_too_long_keeps_the_old_one() {
        let store = Memory::new();
        save(&store, "old").unwrap();
        assert!(save(&store, &"x".repeat(LIMIT * PART + 1)).is_err());
        assert_eq!(load(&store).unwrap().as_deref(), Some("old"));
        clear(&store).unwrap();
        assert_eq!(load(&store), Ok(None));
    }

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
