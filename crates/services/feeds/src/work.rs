use super::*;
use serde_json::Value;
use std::{
    collections::{BTreeSet, HashMap},
    sync::Mutex,
};

pub type Reading = (String, String, String);
pub type Config = HashMap<u64, (String, u8)>;
pub type ResultData = Result<Vec<Reading>, &'static str>;
pub const PATH: &str = "work-widgets.json";

#[derive(Default, Clone)]
pub struct Entry {
    pub source: String,
    pub checked: u8,
    pub readings: Vec<Reading>,
    pub index: usize,
    pub rotated: Option<Instant>,
    pub attempt: Option<Instant>,
    pub fetched: String,
    pub busy: bool,
    pub error: Option<&'static str>,
}

/// Widgets that show something from a web address or a line of text.
pub fn asks(kind: usize) -> bool {
    fetches(kind)
        || matches!(
            kind,
            kinds::CHECKLIST
                ..=kinds::DEADLINE
                    | kinds::TWITCH_CHAT
                    | kinds::TWITCH_CHANNEL
                    | kinds::UNIFI_PORTS
                    | kinds::UNIFI_CAMERAS
        )
}

pub fn fetches(kind: usize) -> bool {
    matches!(kind, kinds::STOCK..=kinds::NPM | calendar::KIND)
}

pub fn spec(kind: usize) -> (&'static str, &'static str, &'static str) {
    match kind {
        kinds::STOCK => (t!("widgets-stock"), t!("feeds-ask-symbol"), ""),
        kinds::CRYPTO => (t!("widgets-crypto"), t!("feeds-ask-pair"), "BTC-USD"),
        kinds::EXCHANGE => (
            t!("widgets-exchange"),
            t!("feeds-ask-currencies"),
            "USD/DKK",
        ),
        kinds::RSS => (
            t!("widgets-rss"),
            t!("feeds-ask-rss"),
            "https://github.blog/feed/",
        ),
        kinds::REPOSITORY => (
            t!("widgets-repository"),
            t!("feeds-ask-repository"),
            "rust-lang/rust",
        ),
        kinds::CI => (
            t!("widgets-ci"),
            t!("feeds-ask-repository"),
            "rust-lang/rust",
        ),
        kinds::RELEASES => (
            t!("widgets-releases"),
            t!("feeds-ask-repository"),
            "rust-lang/rust",
        ),
        kinds::PULLS => (
            t!("widgets-pulls"),
            t!("feeds-ask-repository"),
            "rust-lang/rust",
        ),
        kinds::NPM => (t!("widgets-npm"), t!("feeds-ask-package"), "typescript"),
        kinds::CHECKLIST => (
            t!("widgets-checklist"),
            t!("feeds-ask-tasks"),
            t!("feeds-first-tasks"),
        ),
        kinds::NOTE => (
            t!("widgets-note"),
            t!("feeds-ask-note"),
            t!("feeds-first-note"),
        ),
        calendar::KIND => (t!("widgets-calendar"), t!("feeds-ask-calendar"), ""),
        kinds::TWITCH_CHAT => (t!("widgets-twitch-chat"), t!("twitch-ask-channel"), ""),
        kinds::TWITCH_CHANNEL => (t!("widgets-twitch-channel"), t!("twitch-ask-channel"), ""),
        kinds::UNIFI_PORTS => (t!("widgets-unifi-ports"), t!("unifi-which-switch"), ""),
        kinds::UNIFI_CAMERAS => (t!("widgets-unifi-cameras"), t!("unifi-which-camera"), ""),
        _ => (t!("widgets-deadline"), t!("feeds-ask-date"), ""),
    }
}

pub fn cadence(kind: usize) -> [u64; 3] {
    match kind {
        kinds::STOCK => [300, 900, 3600],
        kinds::CRYPTO => [30, 60, 300],
        kinds::EXCHANGE => [3600, 14400, 43200],
        kinds::RSS => [900, 1800, 3600],
        kinds::NPM => [3600, 21600, 43200],
        calendar::KIND => [900, 1800, 3600],
        _ => [300, 900, 3600],
    }
}

pub fn token(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 100
        && s != ".."
        && s != "."
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.^".contains(&b))
}

pub fn endpoint(kind: usize, s: &str) -> Result<String, &'static str> {
    let upper = s.to_ascii_uppercase();
    let repo = s.split_once('/').is_some_and(|(a, b)| token(a) && token(b));
    Ok(match kind {
        kinds::STOCK if token(s) => format!(
            "https://query1.finance.yahoo.com/v8/finance/chart/{upper}?interval=1d&range=5d"
        ),
        kinds::CRYPTO if token(s) && s.contains('-') => {
            format!("https://api.exchange.coinbase.com/products/{upper}/stats")
        }
        kinds::EXCHANGE if repo && s.len() == 7 => {
            format!("https://api.frankfurter.dev/v2/rate/{upper}")
        }
        kinds::RSS
            if s.starts_with("https://")
                && s.len() > 8
                && !s.contains(char::is_whitespace)
                && !s.contains('@') =>
        {
            s.into()
        }
        calendar::KIND => {
            let rest = s
                .strip_prefix("https://")
                .or_else(|| s.strip_prefix("webcal://"))
                .ok_or(t!("feeds-address-start"))?;
            let host = rest.split('/').next().unwrap_or_default();
            if host.is_empty() || host.contains('@') || s.contains(char::is_whitespace) {
                return Err(t!("feeds-check-calendar"));
            }
            format!("https://{rest}")
        }
        kinds::REPOSITORY..=kinds::PULLS if repo => format!(
            "https://api.github.com/repos/{s}{}",
            [
                "",
                "/actions/runs?per_page=6",
                "/releases?per_page=6",
                "/pulls?per_page=10"
            ][kind - kinds::REPOSITORY]
        ),
        kinds::NPM
            if token(s)
                || (s.starts_with('@')
                    && s[1..]
                        .split_once('/')
                        .is_some_and(|(a, b)| token(a) && token(b))) =>
        {
            format!(
                "https://api.npmjs.org/downloads/point/last-week/{}",
                s.replace('/', "%2F")
            )
        }
        _ => return Err(t!("feeds-check-format")),
    })
}

pub fn clean(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(240)
        .collect()
}

pub fn parse(kind: usize, s: &str, body: &str) -> ResultData {
    if kind == calendar::KIND {
        return calendar::parse(body, Local::now().timestamp()).ok_or(t!("feeds-no-calendar"));
    }
    if kind == kinds::RSS {
        let doc = roxmltree::Document::parse(body).map_err(|_| t!("feeds-invalid-rss"))?;
        let title = |node: roxmltree::Node<'_, '_>| {
            node.children()
                .find(|c| c.tag_name().name() == "title")
                .and_then(|c| c.text())
                .map_or_default(clean)
        };
        let name = doc
            .descendants()
            .find(|c| matches!(c.tag_name().name(), "channel" | "feed"))
            .map_or_default(title);
        let rows: Vec<_> = doc
            .descendants()
            .filter(|n| matches!(n.tag_name().name(), "item" | "entry"))
            .map(title)
            .filter(|t| !t.is_empty())
            .take(20)
            .map(|t| (name.clone(), t, String::new()))
            .collect();
        return if rows.is_empty() {
            Err(t!("feeds-no-headlines"))
        } else {
            Ok(rows)
        };
    }
    let v: Value = serde_json::from_str(body).map_err(|_| t!("feeds-invalid-response"))?;
    let missing = t!("feeds-no-data");
    let num = |n: &Value| {
        n.as_f64()
            .or_else(|| n.as_str()?.parse().ok())
            .filter(|v| v.is_finite())
            .ok_or(missing)
    };
    let string = |v: &Value| v.as_str().map(clean).ok_or(missing);
    let upper = s.to_ascii_uppercase();
    let row = match kind {
        kinds::STOCK => {
            let r = &v["chart"]["result"][0];
            let m = &r["meta"];
            let price = num(&m["regularMarketPrice"])?;
            let previous = r["indicators"]["quote"][0]["close"]
                .as_array()
                .and_then(|v| v.iter().rev().filter_map(Value::as_f64).nth(1));
            let detail = previous
                .filter(|p| *p > 0.)
                .map_or(t!("feeds-delayed").into(), |p| {
                    let change = format!("{:+.2}", 100. * (price / p - 1.));
                    t!("feeds-change-delayed", change = language::point(change))
                });
            (
                format!("{upper}  ·  {}", string(&m["currency"])?),
                decimal(price, 2),
                detail,
            )
        }
        kinds::CRYPTO => {
            let last = num(&v["last"])?;
            let open = num(&v["open"])?;
            if open <= 0. {
                return Err(missing);
            }
            let change = language::point(format!("{:+.2}", 100. * (last / open - 1.)));
            (
                upper,
                if last < 1. {
                    decimal(last, 6)
                } else {
                    decimal(last, 2)
                },
                t!("feeds-change-day", change = change),
            )
        }
        kinds::EXCHANGE => (upper, decimal(num(&v["rate"])?, 4), string(&v["date"])?),
        kinds::REPOSITORY => (
            s.into(),
            t!("feeds-stars", count = num(&v["stargazers_count"])? as u64),
            t!("feeds-forks", count = num(&v["forks_count"])? as u64),
        ),
        kinds::CI..=kinds::PULLS => {
            let items = if kind == kinds::CI {
                &v["workflow_runs"]
            } else {
                &v
            };
            let mut rows = vec![];
            for r in items.as_array().ok_or(missing)? {
                rows.push(match kind {
                    kinds::CI => (
                        string(&r["name"])?,
                        string(&r["conclusion"]).or_else(|_| string(&r["status"]))?,
                        string(&r["head_branch"])?,
                    ),
                    kinds::RELEASES => (
                        s.into(),
                        string(&r["tag_name"])?,
                        string(&r["published_at"])?.chars().take(10).collect(),
                    ),
                    _ => (
                        format!(
                            "#{}  ·  {}",
                            num(&r["number"])?,
                            string(&r["user"]["login"])?
                        ),
                        string(&r["title"])?,
                        String::new(),
                    ),
                })
            }
            if rows.is_empty() {
                rows.push((
                    s.into(),
                    [
                        t!("feeds-no-runs"),
                        t!("feeds-no-releases"),
                        t!("feeds-no-pulls"),
                    ][kind - kinds::CI]
                        .into(),
                    String::new(),
                ))
            }
            return Ok(rows);
        }
        kinds::NPM => (
            s.into(),
            num(&v["downloads"])?.to_string(),
            t!("feeds-downloads-week").into(),
        ),
        _ => return Err(missing),
    };
    Ok(vec![row])
}

/// Logs once when a source stops giving data. It is asked again and again.
fn follow(kind: usize, s: &str, works: bool) {
    static FAILING: Mutex<BTreeSet<(usize, String)>> = Mutex::new(BTreeSet::new());
    let source = (kind, s.to_owned());
    let mut failing = FAILING.lock().unwrap();
    if works {
        failing.remove(&source);
    } else if failing.insert(source) {
        let name = language::source(spec(kind).0);
        let name = name.map_or_default(|name| format!(": {name}"));
        margo_log::warning("app", format!("A widget gets no data{name}"))
    }
}

pub fn fetch(kind: usize, s: &str) -> ResultData {
    let data = download(kind, s);
    follow(kind, s, data.is_ok());
    data
}

fn download(kind: usize, s: &str) -> ResultData {
    let url = endpoint(kind, s)?;
    // Years of appointments take more room than a stock price.
    let (time, size) = if kind == calendar::KIND {
        ("30", "16777216")
    } else {
        ("10", "2097152")
    };
    let data = telemetry::run(
        "curl.exe",
        &[
            "-q",
            "-fsSL",
            "--proto",
            "=https",
            "--max-redirs",
            "3",
            "--max-time",
            time,
            "--max-filesize",
            size,
            "--globoff",
            "-A",
            "Margo/1.0",
            "--",
            &url,
        ],
    )
    .ok_or(t!("feeds-unavailable"))?;
    parse(kind, s, &data)
}

pub fn valid_symbol(s: &str) -> bool {
    token(s) && s.len() <= 24
}

pub const ROTATE: [u64; 4] = [0, 5, 15, 60];

impl Entry {
    pub fn rotate(&mut self, now: Instant) {
        let period = ROTATE[self.checked.min(3) as usize];
        if period == 0 || self.readings.len() < 2 {
            return;
        }
        if now.duration_since(*self.rotated.get_or_insert(now)) >= Duration::from_secs(period) {
            self.index = (self.index + 1) % self.readings.len();
            self.rotated = Some(now)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calendar_addresses() {
        let good = endpoint(calendar::KIND, "webcal://a.com/x@y/basic.ics");
        assert_eq!(good.unwrap(), "https://a.com/x@y/basic.ics");
        for bad in [
            "http://a.com/x",
            "https://me@a.com/x",
            "https://",
            "file:///x",
        ] {
            assert!(endpoint(calendar::KIND, bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_widget_without_data_is_logged_once() {
        let count = || {
            let lines = margo_log::lines().into_iter();
            lines
                .filter(|l| l.text == "A widget gets no data: Stock")
                .map(|l| l.times)
                .sum::<u32>()
        };
        for (works, lines) in [(false, 1), (false, 1), (true, 1), (false, 2)] {
            follow(48, "MSFT", works);
            assert_eq!(count(), lines);
        }
        // Another one that works does not make this one new.
        follow(48, "AAPL", true);
        follow(48, "MSFT", false);
        assert_eq!(count(), 2);
    }

    #[test]
    fn headlines_and_sources() {
        for xml in [
            "<rss><channel><item><title>A &amp; B</title></item></channel></rss>",
            "<feed xmlns='http://www.w3.org/2005/Atom'><entry><title><![CDATA[A & B]]></title></entry></feed>",
        ] {
            assert_eq!(parse(51, "", xml).unwrap()[0].1, "A & B");
        }
        assert!(endpoint(51, "file:///C:/test").is_err());
        assert!(endpoint(52, "bad").is_err());
        assert_eq!(
            parse(49, "BTC-USD", r#"{"open":"100","last":"105"}"#).unwrap()[0].2,
            "+5.00%  ·  24h"
        );
    }

    #[test]
    #[ignore = "Downloads a public holiday calendar"]
    fn check_public_calendar() {
        let url = "https://calendar.google.com/calendar/ical/en.usa%23holiday%40group.v.calendar.google.com/public/basic.ics";
        let rows = fetch(calendar::KIND, url).unwrap();
        for r in &rows {
            println!("{r:?}")
        }
        assert_ne!(
            rows,
            [] as [(
                std::string::String,
                std::string::String,
                std::string::String
            ); 0]
        );
    }

    #[test]
    #[ignore = "Uses public data sources"]
    fn check_public_sources() {
        let handles: Vec<_> = (48..=56)
            .map(|k| {
                std::thread::spawn(move || (k, fetch(k, if k == 48 { "MSFT" } else { spec(k).2 })))
            })
            .collect();
        let mut failures = vec![];
        for h in handles {
            let (k, data) = h.join().unwrap();
            println!("{k} {:?}", data.as_ref().map(|r| &r[0]));
            if data.is_err() {
                failures.push(k)
            }
        }
        assert!(failures.is_empty(), "{failures:?}")
    }
}
