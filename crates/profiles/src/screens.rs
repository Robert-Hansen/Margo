//! The names of screens.

pub const MAX_NAME: usize = 32;

pub fn valid(name: &str) -> bool {
    name.chars().count() <= MAX_NAME && !name.chars().any(char::is_control)
}

pub fn read_titles(bytes: &[u8], count: usize) -> Vec<String> {
    // Keep the original NAME trailer readable by older versions.
    let load = || {
        let end = bytes.len().checked_sub(4 * count + 4)?;
        let data = bytes.get(..end)?.strip_suffix(b"TITL")?;
        let (json, len) = data.split_at_checked(data.len().checked_sub(4)?)?;
        let size = u32::from_le_bytes(len.try_into().ok()?) as usize;
        let titles: Vec<String> =
            serde_json::from_slice(json.get(json.len().checked_sub(size)?..)?).ok()?;
        (titles.len() == count && titles.iter().all(|v| valid(v))).then_some(titles)
    };
    load().unwrap_or_else(|| vec![String::new(); count])
}

pub fn write_titles(bytes: &mut Vec<u8>, titles: &[String]) {
    let start = bytes.len();
    serde_json::to_writer(&mut *bytes, titles).expect("strings serialize into a byte buffer");
    bytes.extend(((bytes.len() - start) as u32).to_le_bytes());
    bytes.extend(b"TITL");
}
