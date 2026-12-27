//! Made-up agents, for pictures and tests.
use super::*;

impl Agents {
    pub fn sample() -> Self {
        let session = |id: &str, tool, name: &str, state, ago: i64, steps| Session {
            id: id.into(),
            tool,
            name: name.into(),
            state,
            since: now() - ago,
            steps,
            seen: now(),
        };
        let step = |act, what: &str, ago: i64, took: Option<i64>| Step {
            act,
            what: what.into(),
            at: now() - ago,
            end: took.map(|took| (now() - ago + took, true)),
            call: String::new(),
        };
        let weather = vec![
            step(Act::Read, "forecast.ts", 95, Some(4)),
            step(Act::Write, "forecast.ts", 80, Some(9)),
            step(Act::Run, "Run the tests", 20, None),
        ];
        let website = vec![
            step(Act::Search, "contact form", 240, Some(6)),
            step(Act::Read, "contact.html", 220, Some(3)),
            step(Act::Write, "contact.html", 130, Some(41)),
            step(Act::Run, "Check the page on a phone", 30, None),
        ];
        let prices = vec![
            step(Act::Read, "total.py", 1_100, Some(12)),
            step(Act::Write, "total.py", 1_000, Some(60)),
            step(Act::Run, "Run all 24 tests", 760, Some(20)),
        ];
        let limit = |used, hours: i64| {
            let again = now() + hours * 60 * 60;
            Some(Limit { used, again })
        };
        Self {
            told: [true; 2],
            measured: true,
            loaded: true,
            seen: true,
            sessions: vec![
                session(
                    "weather",
                    Tool::Claude,
                    "weather-app",
                    State::Waiting,
                    20,
                    weather,
                ),
                session(
                    "website",
                    Tool::Claude,
                    "website",
                    State::Working,
                    250,
                    website,
                ),
                session(
                    "prices",
                    Tool::Codex,
                    "price-list",
                    State::Done,
                    720,
                    prices,
                ),
            ],
            asks: vec![Ask {
                id: 1,
                session: "weather".into(),
                act: Act::Run,
                what: "npm test -- forecast".into(),
                folder: "/home/maja/weather-app".into(),
                at: now() - 20,
                answer: mpsc::channel().0,
            }],
            limits: [limit(62., 2), limit(31., 72)],
            ..Default::default()
        }
    }
}
