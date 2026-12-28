//! Requests to a console at home.
use margo_player_trust::Trust;
use reqwest::blocking::{Client, RequestBuilder, Response};
use serde_json::{Value, json};
use std::{
    net::{IpAddr, Ipv4Addr, ToSocketAddrs, UdpSocket},
    time::Duration,
};

const NETWORK: &str = "/proxy/network/integration/v1";
/// What the pages of UniFi themselves use. It is not published, so it may go away.
const INNER: &str = "/proxy/network/api/s";
const PROTECT: &str = "/proxy/protect/integration/v1";
/// The most entries that the console puts on one page.
const PAGE: usize = 200;
/// Enough for a large home, and an end if a console never stops.
const PAGES: usize = 10;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Why {
    /// Nothing answers there.
    Lost,
    /// The key does not count.
    Refused,
    /// Somebody else answers there, or the console has a new certificate.
    Changed,
    /// The console does not know this, or did not do it.
    Not,
}

pub fn now() -> i64 {
    chrono::Utc::now().timestamp()
}

/// Seconds since 1970, from a written time or from milliseconds. The two parts of UniFi differ.
pub fn time(v: &Value) -> Option<i64> {
    if let Some(ms) = v.as_f64() {
        return (ms > 0.).then_some((ms / 1000.) as i64);
    }
    let at = chrono::DateTime::parse_from_rfc3339(v.as_str()?).ok()?;
    Some(at.timestamp())
}

fn at_home(ip: Ipv4Addr) -> bool {
    ip.is_private() || ip.is_loopback() || ip.is_link_local()
}

/// The console, from what somebody typed or pasted. The key only ever goes to an address at home,
/// and a name is looked up once and not again.
pub fn address(text: &str) -> Option<String> {
    let text = text.trim();
    let rest = text.strip_prefix("https://").unwrap_or(text);
    let host = rest.split('/').next().filter(|h| !h.is_empty())?;
    let (name, port) = match host.split_once(':') {
        Some((name, port)) => (name, port.parse::<u16>().ok()?),
        None => (host, 443),
    };
    if name.contains(['@', ' ', '?', '#']) {
        return None;
    }
    let mut all = (name, port).to_socket_addrs().ok()?;
    let ip = all.find_map(|a| match a.ip() {
        IpAddr::V4(ip) if at_home(ip) => Some(ip),
        _ => None,
    })?;
    Some(if port == 443 {
        format!("https://{ip}")
    } else {
        format!("https://{ip}:{port}")
    })
}

#[derive(Clone)]
pub struct Api {
    pub base: String,
    pub key: String,
    /// The first site of the console, once it is known.
    pub site: String,
    /// What the inner interface calls it.
    pub inner: String,
    pub trust: Trust,
    client: Client,
}

impl Api {
    pub fn new(base: String, key: String, trust: Trust) -> Self {
        let mut client = Client::builder()
            .timeout(Duration::from_secs(8))
            .redirect(reqwest::redirect::Policy::none())
            .no_proxy();
        if let Some(config) = trust.config() {
            client = client.tls_backend_preconfigured(config)
        }
        Self {
            base,
            key,
            site: String::new(),
            inner: "default".into(),
            trust,
            client: client.build().unwrap_or_default(),
        }
    }

    fn send(&self, request: RequestBuilder) -> Result<Response, Why> {
        let reply = request.header("X-API-KEY", &self.key).send();
        let reply = reply.map_err(|_| {
            if self.trust.broken() {
                Why::Changed
            } else {
                Why::Lost
            }
        })?;
        match reply.status().as_u16() {
            200..300 => Ok(reply),
            401 | 403 => Err(Why::Refused),
            // The console starts, or one of its parts does.
            502..=504 => Err(Why::Lost),
            _ => Err(Why::Not),
        }
    }

    fn get(&self, part: &str, path: &str) -> Result<Value, Why> {
        let request = self.client.get(format!("{}{part}{path}", self.base));
        self.send(request)?.json().map_err(|_| Why::Not)
    }

    pub fn network(&self, path: &str) -> Result<Value, Why> {
        self.get(NETWORK, path)
    }

    pub fn protect(&self, path: &str) -> Result<Value, Why> {
        self.get(PROTECT, path)
    }

    pub fn site(&self, path: &str) -> Result<Value, Why> {
        self.network(&format!("/sites/{}{path}", self.site))
    }

    /// Everything of a list that comes in pages.
    pub fn all(&self, path: &str) -> Result<Vec<Value>, Why> {
        let mut all = Vec::new();
        for _ in 0..PAGES {
            let mut v = self.site(&format!("{path}?limit={PAGE}&offset={}", all.len()))?;
            let Some(Value::Array(page)) = v.get_mut("data").map(Value::take) else {
                return Err(Why::Not);
            };
            let last = page.is_empty();
            all.extend(page);
            if last || all.len() as u64 >= v["totalCount"].as_u64().unwrap_or(0) {
                break;
            }
        }
        Ok(all)
    }

    pub fn post(&self, path: &str, body: &Value) -> Result<Value, Why> {
        let url = format!("{}{NETWORK}/sites/{}{path}", self.base, self.site);
        let reply = self.send(self.client.post(url).json(body))?;
        // An action is answered with nothing.
        Ok(reply.json().unwrap_or(Value::Null))
    }

    /// A list of the inner interface. A key that may not read it still counts for the rest.
    pub fn inside(&self, path: &str) -> Result<Vec<Value>, Why> {
        let v = self.get(INNER, &format!("/{}{path}", self.inner));
        let mut v = v.map_err(|why| match why {
            Why::Refused => Why::Not,
            why => why,
        })?;
        match v.get_mut("data").map(Value::take) {
            Some(Value::Array(all)) => Ok(all),
            _ => Err(Why::Not),
        }
    }

    /// Does something with one device.
    pub fn steer(&self, cmd: &str, mac: &str) -> Result<(), Why> {
        let url = format!("{}{INNER}/{}/cmd/stamgr", self.base, self.inner);
        let order = json!({"cmd":cmd,"mac":mac});
        let v: Value = self
            .send(self.client.post(url).json(&order))?
            .json()
            .unwrap_or_default();
        if v["meta"]["rc"] == "ok" {
            Ok(())
        } else {
            Err(Why::Not)
        }
    }

    /// The address that this computer has in the network of the console.
    pub fn own(&self) -> Option<IpAddr> {
        let host = self.base.split("://").nth(1)?;
        let host = if host.contains(':') {
            host.to_owned()
        } else {
            format!("{host}:443")
        };
        let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
        // This sends nothing, it only finds the way.
        socket.connect(host).ok()?;
        Some(socket.local_addr().ok()?.ip())
    }

    pub fn light(&self, id: &str, on: bool) -> Result<(), Why> {
        let url = format!("{}{PROTECT}/lights/{id}", self.base);
        let change = json!({"isLightForceEnabled":on});
        self.send(self.client.patch(url).json(&change)).map(|_| ())
    }

    /// What a camera sees now.
    pub fn snapshot(&self, camera: &str) -> Result<Vec<u8>, Why> {
        let url = format!("{}{PROTECT}/cameras/{camera}/snapshot", self.base);
        let reply = self.send(self.client.get(url))?;
        Ok(reply.bytes().map_err(|_| Why::Lost)?.to_vec())
    }

    /// Where the console tells what happens.
    pub fn events(&self) -> String {
        let place = self.base.trim_start_matches("http");
        format!("ws{place}{PROTECT}/subscribe/events")
    }
}

/// Whether something can be part of an address. The app sends ids that the console gave.
pub fn is_id(id: &str) -> bool {
    !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

pub fn is_mac(text: &str) -> bool {
    let parts: Vec<_> = text.split(':').collect();
    let pair = |p: &&str| p.len() == 2 && p.bytes().all(|b| b.is_ascii_hexdigit());
    parts.len() == 6 && parts.iter().all(pair)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_key_stays_at_home() {
        for (typed, base) in [
            (" 192.168.1.1 ", Some("https://192.168.1.1")),
            ("https://10.0.0.1/network/default", Some("https://10.0.0.1")),
            ("192.168.1.1:8443", Some("https://192.168.1.1:8443")),
            ("8.8.8.8", None),
            ("http://192.168.1.1", None),
            ("me@192.168.1.1", None),
            ("", None),
        ] {
            assert_eq!(address(typed).as_deref(), base, "{typed}");
        }
    }

    #[test]
    fn both_kinds_of_time() {
        assert_eq!(time(&json!("1970-01-02T00:00:05Z")), Some(86_405));
        assert_eq!(time(&json!(86_405_000)), Some(86_405));
        assert_eq!(time(&Value::Null), None);
    }

    #[test]
    fn ids_cannot_leave_their_place() {
        assert!(is_id("66d0-ab12"));
        assert!(!is_id("../sites") && !is_id("") && !is_id("a?b"));
        assert!(is_mac("02:ab:00:11:22:33"));
        assert!(!is_mac("02:ab:00:11:22") && !is_mac("02:ab:00:11:22:3g"));
    }
}
