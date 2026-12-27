//! Asks the two services.
use super::{Place, Rain, Wide, read};
use chrono::DateTime;
use margo_platform::telemetry;

/// How long to leave MET Norway alone after a forecast, in seconds. It has a new one every five
/// minutes, and can ask for more time.
const LEAST: i64 = 300;
/// The same after it refused, and after there was no connection.
const REFUSED: i64 = 900;
pub const LOST: i64 = 90;

pub struct Ask {
    pub place: Place,
    /// Ask MET Norway. It gets the date of its last answer, so that it can say that nothing
    /// changed.
    pub met: Option<Option<String>>,
    /// Ask Open-Meteo.
    pub wide: bool,
}

#[derive(PartialEq, Debug)]
pub enum Said {
    Rain(Rain),
    /// The same as before.
    Same,
    /// It knows nothing about this place.
    Outside,
    Failed,
}

/// An answer of MET Norway: for how many seconds it counts, and its date.
pub struct Met {
    pub said: Said,
    pub wait: i64,
    pub changed: Option<String>,
}

impl Met {
    fn failed(wait: i64) -> Self {
        Self {
            said: Said::Failed,
            wait,
            changed: None,
        }
    }
}

pub struct Answer {
    pub place: Place,
    pub met: Option<Met>,
    pub wide: Option<Option<Wide>>,
}

/// MET Norway only knows the Nordics. It is not asked about places far away from them.
pub fn nordic((_, lat, lon): &Place) -> bool {
    (54.0..=72.0).contains(lat) && (4.0..=32.0).contains(lon)
}

/// MET Norway wants to know which program asks, and where its makers can be found.
fn agent() -> String {
    let home = margo_version::repository().unwrap_or_default();
    format!("Margo/{} {home}", margo_version::current())
}

fn curl(more: &[&str], url: &str) -> Option<String> {
    let agent = agent();
    let mut args = vec!["-q", "-sS", "--proto", "=https", "--max-time", "10"];
    args.extend(["--max-filesize", "1048576", "--globoff", "-A", &agent]);
    args.extend(more);
    args.extend(["--", url]);
    telemetry::run("curl.exe", &args)
}

/// The number, the headers and the body of a reply. A proxy can put another one before it.
fn parts(reply: &str) -> Option<(u32, &str, &str)> {
    let (head, body) = reply.split_once("\r\n\r\n")?;
    if body.starts_with("HTTP/") {
        return parts(body);
    }
    let status = head.split_whitespace().nth(1)?.parse().ok()?;
    Some((status, head, body))
}

fn header<'a>(head: &'a str, name: &str) -> Option<&'a str> {
    head.lines().find_map(|line| {
        let (key, value) = line.split_once(':')?;
        key.eq_ignore_ascii_case(name).then(|| value.trim())
    })
}

fn understand(reply: &str) -> Met {
    let Some((status, head, body)) = parts(reply) else {
        return Met::failed(LOST);
    };
    let date = |name| {
        let date = DateTime::parse_from_rfc2822(header(head, name)?).ok()?;
        Some(date.timestamp())
    };
    // The clock of this computer may be wrong, so only the time between the two counts.
    let left = date("expires").zip(date("date")).map_or(0, |(a, b)| a - b);
    let said = match status {
        200 => read::met(body).map_or(Said::Failed, Said::Rain),
        304 => Said::Same,
        422 => Said::Outside,
        _ => return Met::failed(REFUSED),
    };
    Met {
        said,
        wait: left.max(LEAST),
        changed: header(head, "last-modified").map(str::to_owned),
    }
}

fn met((_, lat, lon): &Place, changed: Option<&str>) -> Met {
    // It refuses places with more digits than this.
    let url =
        format!("https://api.met.no/weatherapi/nowcast/2.0/complete?lat={lat:.4}&lon={lon:.4}");
    let since = changed.map(|date| format!("If-Modified-Since: {date}"));
    let mut more = vec!["-D", "-"];
    if let Some(since) = &since {
        more.extend(["-H", since])
    }
    curl(&more, &url).map_or(Met::failed(LOST), |reply| understand(&reply))
}

fn wide((_, lat, lon): &Place) -> Option<Wide> {
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={lat}&longitude={lon}&timeformat=unixtime&timezone=GMT&minutely_15=precipitation,weather_code&forecast_minutely_15=12&hourly=temperature_2m,precipitation,weather_code,is_day&forecast_hours=12"
    );
    read::open_meteo(&curl(&["-f"], &url)?)
}

/// Takes seconds, so it runs beside the windows.
pub fn ask(ask: Ask) -> Answer {
    Answer {
        met: ask.met.map(|since| met(&ask.place, since.as_deref())),
        wide: ask.wide.then(|| wide(&ask.place)),
        place: ask.place,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reply(status: &str, body: &str) -> String {
        let head = "Date: Sun, 27 Dec 2026 17:43:43 GMT\r\n\
                    expires: Sun, 27 Dec 2026 17:53:43 GMT\r\n\
                    Last-Modified: Sun, 27 Dec 2026 17:43:40 GMT";
        format!("HTTP/1.1 {status}\r\n{head}\r\n\r\n{body}")
    }

    #[test]
    fn met_norway_says_when_to_ask_again() {
        let body = include_str!("../fixtures/met.json");
        let first = understand(&reply("200 OK", body));
        assert!(matches!(first.said, Said::Rain(_)));
        assert_eq!(first.wait, 600);
        assert_eq!(first.changed.unwrap(), "Sun, 27 Dec 2026 17:43:40 GMT");
        let same = understand(&reply("304 Not Modified", ""));
        assert_eq!((same.said, same.wait), (Said::Same, 600));
        // It may say three minutes, but there is nothing new so soon.
        let soon = reply("304 Not Modified", "").replace("17:53", "17:46");
        assert_eq!(understand(&soon).wait, LEAST);
    }

    #[test]
    fn what_can_go_wrong() {
        let said = |reply: &str| understand(reply).said;
        assert_eq!(said(&reply("422 No", "far away")), Said::Outside);
        assert_eq!(said(""), Said::Failed);
        let blind = include_str!("../fixtures/met-no-radar.json");
        assert_eq!(said(&reply("200 OK", blind)), Said::Failed);
        let refused = understand(&reply("403 Forbidden", ""));
        assert_eq!((refused.said, refused.wait), (Said::Failed, REFUSED));
        // A proxy answers first.
        let proxy = "HTTP/1.1 200 Connection established\r\n\r\n";
        let both = format!("{proxy}{}", reply("422 No", ""));
        assert_eq!(said(&both), Said::Outside);
    }

    #[test]
    fn only_the_nordics_are_asked_about() {
        let place = |lat, lon| nordic(&(String::new(), lat, lon));
        assert!(place(55.7, 12.6) && place(69.6, 18.9) && place(60.2, 24.9));
        assert!(!place(51.5, -0.1) && !place(41.9, 12.5) && !place(-55.7, 12.6));
    }

    #[test]
    fn the_program_says_who_it_is_and_nothing_about_the_person() {
        let agent = agent();
        assert!(agent.starts_with("Margo/") && agent.contains(" https://github.com/"));
        assert!(!agent.contains('@'));
    }

    #[test]
    #[ignore = "Asks the public weather services"]
    fn both_services_answer() {
        for (name, lat, lon, inside) in [
            ("Copenhagen", 55.6759, 12.5655, true),
            ("London", 51.5085, -0.1257, false),
        ] {
            let place = (name.to_owned(), lat, lon);
            let first = met(&place, None);
            println!("{name} {} {:?}", first.wait, first.said);
            assert_eq!(matches!(first.said, Said::Rain(_)), inside);
            assert!(inside || first.said == Said::Outside);
            let wide = wide(&place).unwrap();
            assert!(wide.rain.steps.len() == 12 && wide.hours.len() >= 8);
        }
    }
}
