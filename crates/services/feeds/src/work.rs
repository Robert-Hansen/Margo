use super::*;
use serde_json::Value;
use std::{
    collections::{BTreeSet, HashMap},
    sync::Mutex,
};

pub type Reading = (String, String, String);
pub type Config = HashMap<u64, (String, u8)>;
pub type ResultData<E = &'static str> = Result<Vec<Reading>, E>;
pub const PATH: &str = "work-widgets.json";

/// After something went wrong it asks again after so many seconds, then after twice as many, up
/// to the second number.
const SOON: [u64; 2] = [60, 600];
/// The same for a service that wants to be left alone.
const LATER: [u64; 2] = [900, 3600];
/// Somebody who keeps touching a widget does not ask more often than this, in seconds.
const CALM: i64 = 5;
/// Between the words below a value and the page about it.
const PAGE: char = '\n';

/// Why nothing came.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Fault {
    pub text: &'static str,
    /// It was asked too often.
    often: bool,
}

impl From<&'static str> for Fault {
    fn from(text: &'static str) -> Self {
        Self { text, often: false }
    }
}

impl Fault {
    /// From the code of a service, or 0 when it did not answer.
    fn of(kind: usize, code: u16) -> Self {
        // GitHub also says 403 to somebody who asks too often.
        let github = matches!(kind, kinds::REPOSITORY..=kinds::PULLS);
        match code {
            0 => t!("feeds-no-answer").into(),
            403 | 429 if github || code == 429 => Self {
                text: t!("feeds-too-often"),
                often: true,
            },
            400..=499 => t!("feeds-not-found").into(),
            _ => t!("feeds-broken").into(),
        }
    }
}

#[derive(Default, Clone)]
pub struct Entry {
    pub source: String,
    pub checked: u8,
    pub readings: Vec<Reading>,
    pub index: usize,
    pub rotated: Option<Instant>,
    /// When it was asked last, and when the readings came, in seconds since 1970. This clock
    /// goes on while the computer sleeps.
    pub asked: i64,
    pub got: i64,
    pub busy: bool,
    pub error: Option<&'static str>,
    /// How long to wait after something went wrong, in seconds.
    pub pause: u64,
    /// Somebody touched it to ask again.
    pub touched: bool,
    /// The appointment that somebody opened.
    pub open: Option<Reading>,
}

impl Entry {
    /// Whether to ask now. `every` is the usual time between two answers.
    pub fn due(&self, every: u64, now: i64) -> bool {
        let wait = if self.pause > 0 { self.pause } else { every } as i64;
        // A clock that was set back must not stop it for hours.
        !self.busy && (now < self.asked || now - self.asked >= wait)
    }

    pub fn receive(&mut self, result: ResultData<Fault>, now: i64) {
        self.busy = false;
        self.touched = false;
        match result {
            Ok(rows) => {
                self.index %= rows.len().max(1);
                self.readings = rows;
                self.error = None;
                self.pause = 0;
                self.got = now
            }
            Err(fault) => {
                let [first, longest] = if fault.often { LATER } else { SOON };
                self.pause = (self.pause * 2).clamp(first, longest);
                self.error = Some(fault.text)
            }
        }
    }

    /// Somebody touched it, so it asks again now.
    pub fn again(&mut self, now: i64) {
        if !self.busy && (now - self.asked).abs() >= CALM {
            self.asked = 0;
            self.touched = true
        }
    }
}

/// The words below a value, and the page that a touch opens.
pub fn page(detail: &str) -> (&str, Option<&str>) {
    match detail.split_once(PAGE) {
        Some((words, page)) => (words, Some(page)),
        None => (detail, None),
    }
}

/// Puts a page behind the words, if it can be opened.
fn with_page(words: &str, page: &str) -> String {
    let page = page.trim();
    let odd = |c: char| c.is_whitespace() || c.is_control();
    if page.starts_with("https://") && !page.contains(odd) {
        format!("{words}{PAGE}{page}")
    } else {
        words.into()
    }
}

/// A large number with a space between the thousands, which every language understands.
fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut all = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            all.push('\u{a0}')
        }
        all.push(c)
    }
    all
}

/// The result of a run on GitHub. One that Margo does not know stays as it is.
fn outcome(name: String) -> String {
    match name.as_str() {
        "success" => t!("feeds-run-success"),
        "failure" | "startup_failure" => t!("feeds-run-failure"),
        "cancelled" => t!("feeds-run-cancelled"),
        "skipped" => t!("feeds-run-skipped"),
        "timed_out" => t!("feeds-run-timed-out"),
        "action_required" => t!("feeds-run-approval"),
        "neutral" | "completed" => t!("feeds-run-done"),
        "stale" => t!("feeds-run-stale"),
        "in_progress" => t!("feeds-run-going"),
        "queued" | "requested" | "waiting" | "pending" => t!("common-waiting"),
        _ => return name,
    }
    .into()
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
        // RSS writes the address between the tags, Atom inside of one, maybe among others.
        let link = |node: roxmltree::Node<'_, '_>| {
            let mut all = node.children().filter(|c| c.tag_name().name() == "link");
            let page = all.find_map(|c| match c.attribute("href") {
                Some(href) => {
                    let page = matches!(c.attribute("rel"), None | Some("alternate"));
                    page.then(|| href.to_owned())
                }
                None => c.text().map(String::from),
            });
            page.unwrap_or_default()
        };
        let name = doc
            .descendants()
            .find(|c| matches!(c.tag_name().name(), "channel" | "feed"))
            .map_or_default(title);
        let rows: Vec<_> = doc
            .descendants()
            .filter(|n| matches!(n.tag_name().name(), "item" | "entry"))
            .map(|n| (title(n), with_page("", &link(n))))
            .filter(|(t, _)| !t.is_empty())
            .take(20)
            .map(|(t, page)| (name.clone(), t, page))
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
            with_page(
                &t!("feeds-forks", count = num(&v["forks_count"])? as u64),
                &format!("https://github.com/{s}"),
            ),
        ),
        kinds::CI..=kinds::PULLS => {
            let items = if kind == kinds::CI {
                &v["workflow_runs"]
            } else {
                &v
            };
            let mut rows = vec![];
            for r in items.as_array().ok_or(missing)? {
                let on_page =
                    |words: &str| with_page(words, r["html_url"].as_str().unwrap_or_default());
                rows.push(match kind {
                    // Some runs have no name or no branch.
                    kinds::CI => (
                        string(&r["name"]).unwrap_or_else(|_| s.into()),
                        outcome(string(&r["conclusion"]).or_else(|_| string(&r["status"]))?),
                        on_page(&string(&r["head_branch"]).unwrap_or_default()),
                    ),
                    kinds::RELEASES => (
                        s.into(),
                        string(&r["tag_name"])?,
                        on_page(string(&r["published_at"])?.get(..10).unwrap_or_default()),
                    ),
                    _ => (
                        format!(
                            "#{}  ·  {}",
                            num(&r["number"])?,
                            string(&r["user"]["login"])?
                        ),
                        string(&r["title"])?,
                        on_page(""),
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
            grouped(num(&v["downloads"])? as u64),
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
    ask_for(kind, s).map_err(|fault| fault.text)
}

pub fn ask_for(kind: usize, s: &str) -> ResultData<Fault> {
    let data = download(kind, s);
    follow(kind, s, data.is_ok());
    data
}

fn download(kind: usize, s: &str) -> ResultData<Fault> {
    let url = endpoint(kind, s)?;
    // Years of appointments take more room than a stock price.
    let (time, size) = if kind == calendar::KIND {
        ("30", "16777216")
    } else {
        ("10", "2097152")
    };
    let data = telemetry::answer(&[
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
    ])
    .map_err(|code| Fault::of(kind, code))?;
    Ok(parse(kind, s, &data)?)
}

/// The prices of a whole list. A company whose price does not come keeps its `old` one.
pub fn prices(source: &str, old: &[Reading]) -> ResultData<Fault> {
    let all = source.split(',').filter(|v| valid_symbol(v)).take(8);
    let all = all.map(|sym| (sym, ask_for(kinds::STOCK, sym))).collect();
    together(all, old)
}

fn together(all: Vec<(&str, ResultData<Fault>)>, old: &[Reading]) -> ResultData<Fault> {
    let mut rows = Vec::new();
    let mut good = false;
    let mut fault = Fault::from(t!("feeds-choose-symbol"));
    for (i, (sym, result)) in all.into_iter().enumerate() {
        match result {
            Ok(mut new) => {
                good = true;
                rows.append(&mut new)
            }
            Err(why) => {
                fault = why;
                rows.push(match old.get(i).filter(|row| row.1 != "—") {
                    Some((name, price, _)) => {
                        (name.clone(), price.clone(), t!("feeds-stale").into())
                    }
                    None => (sym.to_owned(), "—".into(), why.text.into()),
                })
            }
        }
    }
    // When none came, the old ones stay with their time.
    if good { Ok(rows) } else { Err(fault) }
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
    fn it_asks_again_soon_and_then_less_often() {
        const NOW: i64 = 1_000_000;
        let mut e = Entry {
            asked: NOW,
            ..Entry::default()
        };
        let every = 3600;
        let lost = Fault::from("lost");
        let often = Fault::of(kinds::CI, 403);
        for (pause, fault) in [
            (60, lost),
            (120, lost),
            (240, lost),
            (480, lost),
            (600, lost),
            (1200, often),
            (2400, often),
            (3600, often),
            (3600, often),
        ] {
            e.receive(Err(fault), NOW);
            assert!(!e.due(every, NOW + pause - 1) && e.due(every, NOW + pause));
        }
        // Somebody who touches it does not wait.
        e.again(NOW + 2);
        assert!(!e.due(every, NOW + 2));
        e.again(NOW + 10);
        assert!(e.due(every, NOW + 10) && e.touched);
        e.asked = NOW;
        e.receive(Ok(vec![Reading::default()]), NOW);
        assert!(e.error.is_none() && !e.due(every, NOW + 3599) && e.due(every, NOW + 3600));
        // The clock was set back.
        assert!(e.due(every, 10));
        let mut e = Entry::default();
        e.receive(Err(often), 0);
        assert_eq!(e.pause, LATER[0]);
    }

    #[test]
    fn a_fault_says_what_helps() {
        let text = |kind, code| Fault::of(kind, code).text;
        let all = [0, 404, 429, 500].map(|code| text(kinds::RSS, code));
        assert_eq!(all.iter().collect::<BTreeSet<_>>().len(), 4);
        assert_eq!(text(kinds::PULLS, 403), all[2]);
        assert_eq!(text(calendar::KIND, 403), all[1]);
    }

    #[test]
    fn prices_are_only_new_when_one_came() {
        let row = |a: &str, b: &str| (a.to_owned(), b.to_owned(), String::new());
        let old = [row("A", "1.00"), row("B", "—")];
        let lost = || Err(Fault::from("lost"));
        let none = together(vec![("A", lost()), ("B", lost())], &old);
        assert_eq!(none.unwrap_err().text, "lost");
        let some = together(vec![("A", lost()), ("B", Ok(vec![row("B", "2.00")]))], &old);
        let prices: Vec<_> = some.unwrap().into_iter().map(|r| r.1).collect();
        assert_eq!(prices, ["1.00", "2.00"]);
        assert!(together(Vec::new(), &old).is_err());
    }

    #[test]
    fn pages_of_news_and_projects() {
        let rss = "<rss><channel><item><title>A</title><link>https://a.com/1</link></item>\
            <item><title>B</title><link>http://a.com/2</link></item></channel></rss>";
        let atom = "<feed><entry><title>A</title><link rel='self' href='https://a.com/x'/>\
            <link rel='alternate' href='https://a.com/1'/></entry></feed>";
        let rows = parse(kinds::RSS, "", rss).unwrap();
        assert_eq!(page(&rows[0].2), ("", Some("https://a.com/1")));
        assert_eq!(page(&rows[1].2), ("", None));
        let rows = parse(kinds::RSS, "", atom).unwrap();
        assert_eq!(page(&rows[0].2).1, Some("https://a.com/1"));
        // A run without a name or a branch.
        let runs = r#"{"workflow_runs":[{"name":null,"head_branch":null,"conclusion":null,
            "status":"in_progress","html_url":"https://github.com/a/b/actions/runs/1"},
            {"name":"Test","head_branch":"main","conclusion":"new_word","status":"completed"}]}"#;
        let rows = parse(kinds::CI, "a/b", runs).unwrap();
        assert_eq!((&*rows[0].0, &*rows[0].1), ("a/b", "Running"));
        assert!(page(&rows[0].2).1.is_some());
        assert_eq!((&*rows[1].1, &*rows[1].2), ("new_word", "main"));
    }

    #[test]
    fn thousands_stand_apart() {
        for (n, text) in [
            (7, "7"),
            (999, "999"),
            (1000, "1 000"),
            (12_345_678, "12 345 678"),
        ] {
            assert_eq!(grouped(n).replace('\u{a0}', " "), text);
        }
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
