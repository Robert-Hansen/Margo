//! Finds a key in an address, so that it goes to the password store and not into a file.

/// Stands in an address where the key goes.
const HOLE: &str = "{key}";

/// What services call it.
const NAMES: [&str; 14] = [
    "key",
    "apikey",
    "api_key",
    "api-key",
    "appid",
    "app_id",
    "token",
    "access_token",
    "auth",
    "auth_token",
    "secret",
    "password",
    "sig",
    "subscription-key",
];

/// The address without its key, and the key.
pub fn split(address: &str) -> (String, Option<String>) {
    let whole = || (address.to_owned(), None);
    let Some((start, rest)) = address.split_once('?') else {
        return whole();
    };
    let (rest, end) = rest.split_at(rest.find('#').unwrap_or(rest.len()));
    let mut key = None;
    let parts = rest.split('&').map(|part| {
        let Some((name, value)) = part.split_once('=') else {
            return part.to_owned();
        };
        let secret = NAMES.contains(&name.to_lowercase().as_str());
        if !secret || value.is_empty() || value == HOLE || key.is_some() {
            return part.to_owned();
        }
        key = Some(plain(value));
        format!("{name}={HOLE}")
    });
    let parts: Vec<_> = parts.collect();
    match key {
        Some(key) => (format!("{start}?{}{end}", parts.join("&")), Some(key)),
        None => whole(),
    }
}

/// Without the `%2F` of addresses.
fn plain(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut all = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let code = bytes.get(i + 1..i + 3);
        let code = code.and_then(|c| std::str::from_utf8(c).ok());
        let code = code.and_then(|c| u8::from_str_radix(c, 16).ok());
        if let (b'%', Some(byte)) = (bytes[i], code) {
            all.push(byte);
            i += 3
        } else {
            all.push(bytes[i]);
            i += 1
        }
    }
    String::from_utf8(all).unwrap_or_else(|_| value.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_is_taken_out() {
        let found = split("https://a.com/x?q=Aarhus&APPID=a%2Fb&units=metric#top");
        let left = "https://a.com/x?q=Aarhus&APPID={key}&units=metric#top";
        assert_eq!(found, (left.into(), Some("a/b".into())));
        // Once it is out, there is nothing left to find.
        assert_eq!(split(left), (left.into(), None));
    }

    #[test]
    fn other_addresses_stay() {
        for same in [
            "https://a.com/key",
            "https://a.com/?keyboard=1",
            "https://a.com/?key=",
        ] {
            assert_eq!(split(same), (same.into(), None));
        }
        // Not a code, and a letter of two bytes behind the sign.
        assert_eq!(plain("50%"), "50%");
        assert_eq!(plain("%æ"), "%æ");
    }
}
