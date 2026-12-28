//! Finds a key in an address, so that it goes to the password store and not into a file.

/// Stands in an address where the key goes.
const HOLE: &str = "{key}";

/// What the names of keys end with, once they are written without gaps.
const PRIVATE: [&str; 8] = [
    "token",
    "secret",
    "password",
    "passwd",
    "pwd",
    "signature",
    "credential",
    "jwt",
];
const KEYS: [&str; 7] = [
    "apikey",
    "accesskey",
    "authkey",
    "privatekey",
    "secretkey",
    "subscriptionkey",
    "userkey",
];

/// How private a part of an address is by its name, where zero is the most.
fn rank(name: &str) -> Option<usize> {
    let mut name = plain(name).to_lowercase();
    name.retain(|c| !matches!(c, '_' | '-' | '.'));
    let ends = |all: &[&str]| all.iter().any(|end| name.ends_with(end));
    match name.as_str() {
        "auth" | "sig" | "pass" => Some(0),
        _ if ends(&PRIVATE) => Some(0),
        "key" => Some(1),
        _ if ends(&KEYS) => Some(1),
        // It only says who asks, but some services have nothing else.
        "appid" | "clientid" => Some(2),
        _ => None,
    }
}

/// The parts of an address behind the question mark, and what stands around them.
fn parts(address: &str) -> Option<(&str, Vec<&str>, &str)> {
    let (start, rest) = address.split_once('?')?;
    let (rest, end) = rest.split_at(rest.find('#').unwrap_or(rest.len()));
    Some((start, rest.split('&').collect(), end))
}

/// The name and value of a part, and how private it is, if it has a key.
fn secret(part: &str) -> Option<(&str, &str, usize)> {
    let (name, value) = part.split_once('=')?;
    let rank = rank(name)?;
    (!value.is_empty() && value != HOLE).then_some((name, value, rank))
}

/// The address without any key, for somebody else.
pub fn bare(address: &str) -> String {
    let Some((start, parts, end)) = parts(address) else {
        return address.into();
    };
    let empty = |part: &str| match secret(part) {
        Some((name, ..)) => format!("{name}="),
        None => part.into(),
    };
    let parts: Vec<_> = parts.into_iter().map(empty).collect();
    format!("{start}?{}{end}", parts.join("&"))
}

/// The address without its most private key, and that key.
pub fn split(address: &str) -> (String, Option<String>) {
    let whole = || (address.to_owned(), None);
    let Some((start, mut parts, end)) = parts(address) else {
        return whole();
    };
    let found = parts.iter().enumerate();
    let found = found.filter_map(|(i, part)| Some((i, secret(part)?)));
    let Some((at, (name, value, _))) = found.min_by_key(|(_, found)| found.2) else {
        return whole();
    };
    let open = format!("{name}={HOLE}");
    parts[at] = &open;
    let left = format!("{start}?{}{end}", parts.join("&"));
    (left, Some(plain(value)))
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
    fn the_most_private_key_is_taken_out() {
        let found = split("https://a.com/x?app_id=7&api_key=k&Refresh_Token=t&q=1");
        let left = "https://a.com/x?app_id=7&api_key=k&Refresh_Token={key}&q=1";
        assert_eq!(found, (left.into(), Some("t".into())));
        // Nobody else gets the others.
        let none = "https://a.com/x?app_id=&api_key=&Refresh_Token={key}&q=1";
        assert_eq!(bare(left), none);
        assert_eq!(bare("https://a.com/x"), "https://a.com/x");
    }

    #[test]
    fn keys_have_many_names() {
        for name in [
            "apiKey",
            "x-api-key",
            "subscription-key",
            "X-Amz-Signature",
            "clientSecret",
            "accessToken",
            "pwd",
            "api%5Fkey",
        ] {
            let address = format!("https://a.com/?{name}=1");
            assert!(split(&address).1.is_some(), "{name}");
        }
    }

    #[test]
    fn other_addresses_stay() {
        for same in [
            "https://a.com/key",
            "https://a.com/?keyboard=1",
            "https://a.com/?monkey=1&design=2",
            "https://a.com/?key=",
        ] {
            assert_eq!(split(same), (same.into(), None));
        }
        // Not a code, and a letter of two bytes behind the sign.
        assert_eq!(plain("50%"), "50%");
        assert_eq!(plain("%æ"), "%æ");
    }
}
