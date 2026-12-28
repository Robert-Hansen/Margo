//! Asks the address of a widget that somebody made. It reads one order, answers it and ends. Keys
//! are in the password store of the system, and only go to the place they were saved for.
mod keys;

use keys::{Keys, place};
use margo_player_engine::emit;
use reqwest::{
    Method, Url,
    blocking::{Client, ClientBuilder, Request, Response},
    header::{ACCEPT, AUTHORIZATION, HeaderName, HeaderValue},
    redirect::Policy,
};
use serde_json::{Value, json};
use std::{
    io::{self, BufRead, Read},
    net::IpAddr,
    time::Duration,
};

/// Larger than what any value to look at needs.
const MOST: u64 = 2 << 20;
/// A word that is not JSON may still be the value.
const WORDS: usize = 2000;
const PATIENCE: Duration = Duration::from_secs(15);
const STEPS: usize = 4;

type Fault = &'static str;

pub fn run() {
    let mut line = String::new();
    if io::stdin().lock().read_line(&mut line).is_err() {
        return;
    }
    let Ok(order) = serde_json::from_str::<Value>(&line) else {
        return;
    };
    let _ = emit(answer(&order, &Keys::SAVED));
}

fn answer(order: &Value, keys: &Keys) -> Value {
    let address = order["address"].as_str().unwrap_or_default();
    let mut known = false;
    match ask(order, address, keys, &mut known) {
        Ok(value) => json!({"value": value, "key": known}),
        Err(fault) => json!({"fault": fault, "key": known}),
    }
}

fn ask(order: &Value, address: &str, keys: &Keys, known: &mut bool) -> Result<Value, Fault> {
    let at = place(address).ok_or("address")?;
    if let Some(key) = order["key"].as_str() {
        keys.save(at, key).map_err(|()| "store")?
    }
    let key = keys.load(at).map_err(|()| "store")?;
    *known = key.is_some();
    let request = request(address, key.as_deref())?;
    let client = client(key.is_some()).build().map_err(|_| "reach")?;
    read(client.execute(request).map_err(|_| "reach")?)
}

fn client(key: bool) -> ClientBuilder {
    Client::builder()
        .user_agent("Margo")
        .timeout(PATIENCE)
        // The address may have something private in it, so the next place does not learn it.
        .referer(false)
        .redirect(steps(key))
}

/// Without encryption anybody on the way could read it, so only at home.
fn allowed(url: &Url) -> bool {
    let Some(host) = url.host_str() else {
        return false;
    };
    match url.scheme() {
        "https" => true,
        "http" => at_home(host),
        _ => false,
    }
}

fn at_home(host: &str) -> bool {
    match host.trim_matches(['[', ']']).parse() {
        Ok(IpAddr::V4(ip)) => ip.is_private() || ip.is_loopback() || ip.is_link_local(),
        Ok(IpAddr::V6(ip)) => {
            ip.is_loopback() || ip.is_unique_local() || ip.is_unicast_link_local()
        }
        Err(_) => {
            let ends = [".local", ".lan", ".home.arpa", ".internal", ".localhost"];
            !host.contains('.') || ends.iter().any(|end| host.ends_with(end))
        }
    }
}

/// A key must not follow to somebody else.
fn steps(key: bool) -> Policy {
    Policy::custom(move |step| {
        let from = step.previous().last();
        let same = from.is_some_and(|from| from.origin() == step.url().origin());
        // Nobody out there may send Margo to a device at home.
        let home = |url: &Url| url.host_str().is_some_and(at_home);
        let into = home(step.url()) && !from.is_some_and(home);
        let fine = step.previous().len() <= STEPS && allowed(step.url()) && !into;
        if fine && (same || !key) {
            step.follow()
        } else {
            step.stop()
        }
    })
}

fn request(address: &str, key: Option<&str>) -> Result<Request, Fault> {
    let (whole, used) = keys::fill(address, key);
    let url = Url::parse(&whole).map_err(|_| "address")?;
    if !url.username().is_empty() || url.password().is_some() {
        return Err("address");
    }
    if !allowed(&url) {
        return Err("plain");
    }
    let mut request = Request::new(Method::GET, url);
    let headers = request.headers_mut();
    headers.insert(ACCEPT, HeaderValue::from_static("application/json, */*"));
    if let Some(key) = key.filter(|_| !used) {
        let (name, value) = header(key).ok_or("key")?;
        headers.insert(name, value);
    }
    Ok(request)
}

/// `X-Api-Key: abc` is sent like that, and everything else as most services want it.
fn header(key: &str) -> Option<(HeaderName, HeaderValue)> {
    let named = key.split_once(": ");
    let (name, value) = match named {
        Some((name, value)) => (name.trim().parse().ok()?, value.trim().to_owned()),
        None => (AUTHORIZATION, format!("Bearer {key}")),
    };
    let mut value: HeaderValue = value.parse().ok()?;
    value.set_sensitive(true);
    Some((name, value))
}

fn read(response: Response) -> Result<Value, Fault> {
    match response.status().as_u16() {
        200..=299 => {}
        300..=399 => return Err("moved"),
        401 | 403 => return Err("refused"),
        404 | 410 => return Err("missing"),
        429 => return Err("often"),
        _ => return Err("broken"),
    }
    let mut body = Vec::new();
    let read = response.take(MOST + 1).read_to_end(&mut body);
    read.map_err(|_| "reach")?;
    if body.len() as u64 > MOST {
        return Err("large");
    }
    value(&body)
}

fn value(body: &[u8]) -> Result<Value, Fault> {
    let body = body.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(body);
    if let Ok(value) = serde_json::from_slice(body) {
        return Ok(value);
    }
    let words = std::str::from_utf8(body).map_err(|_| "page")?.trim();
    if words.is_empty() || words.len() > WORDS || words.starts_with(['<', '{', '[']) {
        return Err("page");
    }
    Ok(json!(words))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{BufReader, Write},
        net::TcpListener,
        thread::{self, JoinHandle},
    };

    /// Answers once for each of these, and tells what it was asked.
    fn server(answers: Vec<String>) -> (String, JoinHandle<Vec<String>>) {
        let door = TcpListener::bind("127.0.0.1:0").unwrap();
        let at = format!("http://{}", door.local_addr().unwrap());
        let asked = thread::spawn(move || {
            let one = |answer: String| {
                let (mut guest, _) = door.accept().unwrap();
                let lines = BufReader::new(guest.try_clone().unwrap()).lines();
                let lines = lines.map_while(Result::ok).take_while(|l| !l.is_empty());
                let said = lines.collect::<Vec<_>>().join("\n");
                guest.write_all(answer.as_bytes()).unwrap();
                // With some VPNs, hanging up first costs the end of the answer.
                let _ = guest.read_to_end(&mut Vec::new());
                said
            };
            answers.into_iter().map(one).collect()
        });
        (at, asked)
    }

    fn said(status: &str, more: &str, body: &str) -> String {
        let length = body.len();
        format!("HTTP/1.1 {status}\r\nContent-Length: {length}\r\n{more}\r\n{body}")
    }

    fn get(address: &str, key: Option<&str>) -> Result<Value, Fault> {
        let request = request(address, key)?;
        let client = client(key.is_some()).no_proxy();
        read(
            client
                .build()
                .unwrap()
                .execute(request)
                .map_err(|_| "reach")?,
        )
    }

    #[test]
    fn a_value_comes_back() {
        let (at, asked) = server(vec![said("200 OK", "", r#"{"wind":72}"#)]);
        assert_eq!(get(&format!("{at}/now"), None), Ok(json!({"wind":72})));
        let asked = asked.join().unwrap().remove(0).to_lowercase();
        assert!(asked.starts_with("get /now") && !asked.contains("authorization"));
    }

    #[test]
    fn a_key_goes_where_the_service_wants_it() {
        let ok = || said("200 OK", "", "1");
        let (at, asked) = server(vec![ok(), ok(), ok()]);
        get(&at, Some("abc")).unwrap();
        get(&at, Some("X-Api-Key: abc")).unwrap();
        get(&format!("{at}/?k={{key}}"), Some("a b&c")).unwrap();
        let asked = asked.join().unwrap();
        assert!(asked[0].contains("authorization: Bearer abc"));
        assert!(asked[1].contains("x-api-key: abc") && !asked[1].contains("authorization"));
        assert!(asked[2].contains("/?k=a%20b%26c") && !asked[2].contains("authorization"));
    }

    #[test]
    fn a_key_does_not_follow_to_somebody_else() {
        let (other, asked) = server(vec![said("200 OK", "", "1")]);
        let to = format!("Location: {other}/\r\n");
        let moved = said("302 Found", &to, "");
        let (at, _) = server(vec![moved.clone(), moved]);
        assert_eq!(get(&at, Some("abc")), Err("moved"));
        assert_eq!(get(&at, None), Ok(json!(1)));
        assert!(!asked.join().unwrap()[0].contains(&at));
    }

    #[test]
    fn what_went_wrong_has_a_name() {
        for (status, body, fault) in [
            ("401 Unauthorized", "", "refused"),
            ("404 Not Found", "", "missing"),
            ("429 Too Many Requests", "", "often"),
            ("500 Oh No", "", "broken"),
            ("200 OK", "<html>", "page"),
        ] {
            let (at, _) = server(vec![said(status, "", body)]);
            assert_eq!(get(&at, None), Err(fault));
        }
        assert_eq!(value(b"72\n"), Ok(json!(72)));
        assert_eq!(value(b" open \n"), Ok(json!("open")));
    }

    #[test]
    fn only_devices_at_home_may_talk_in_the_clear() {
        for (address, fine) in [
            ("https://a.com", true),
            ("http://a.com", false),
            ("http://8.8.8.8", false),
            ("http://192.168.1.5:80/x", true),
            ("http://[::1]/", true),
            ("http://printer/", true),
            ("http://printer.local/", true),
            ("http://local.evil.com/", false),
            ("file:///etc/passwd", false),
        ] {
            let url = Url::parse(address).unwrap();
            assert_eq!(allowed(&url), fine, "{address}");
        }
    }
}
