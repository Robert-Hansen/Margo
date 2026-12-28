//! Made-up answers, for the library, pictures and tests.
use super::*;
use crate::{Link, ROUTER};

/// Since when the server is slow, in seconds.
const BAD: i64 = 23 * 60;

impl State {
    /// An evening on which the server of a game is slow and loses answers.
    pub fn sample(now: i64) -> Self {
        Self::made(now, "play.example.com", |i, ago| {
            let bad = ago < BAD;
            let server = if bad { 148. } else { 38. } + (i % 5) as f32;
            let lost = bad && i % 33 == 0;
            [Some(1.2), Some(9.), (!lost).then_some(server)]
        })
    }

    /// Nothing is wrong.
    pub fn fine(now: i64) -> Self {
        Self::made(now, "", |i, _| {
            [Some(1.2), Some(9.), Some(14. + (i % 3) as f32)]
        })
    }

    /// The hour that `took` tells, from the number of a round and how long ago it was.
    pub fn made(now: i64, server: &str, took: impl Fn(i64, i64) -> [Option<f32>; STOPS]) -> Self {
        let mut s = Self {
            loaded: true,
            posed: true,
            way: Way {
                link: Some(Link::Cable),
                vpn: false,
                asked: [true; STOPS],
            },
            ..Self::default()
        };
        s.kept.server = server.into();
        let count = HOUR / EVERY;
        s.rounds = (0..count)
            .map(|i| {
                let ago = (count - 1 - i) * EVERY;
                Round {
                    at: now - ago,
                    took: took(i, ago),
                }
            })
            .collect();
        s.judge(now);
        s.since = now - BAD;
        s
    }

    /// The same behind a WiFi, and behind a VPN or not.
    pub fn over(mut self, vpn: bool, now: i64) -> Self {
        self.way.link = Some(Link::Wifi);
        self.way.vpn = vpn;
        self.judge(now);
        self
    }

    /// A router that never answers.
    pub fn quiet(mut self, now: i64) -> Self {
        for r in &mut self.rounds {
            r.took[ROUTER] = None
        }
        self.judge(now);
        self
    }

    /// The computer has no network.
    pub fn offline(now: i64) -> Self {
        let mut s = Self::made(now, "", |_, _| [None; STOPS]);
        s.way = Way::default();
        s.rounds.clear();
        s.judge(now);
        s
    }

    /// The programs that measure are not installed.
    pub fn helpless(now: i64) -> Self {
        Self {
            verdict: Verdict::Helpless,
            ..Self::offline(now)
        }
    }

    /// The first answers are on their way.
    pub fn soon() -> Self {
        Self {
            loaded: true,
            posed: true,
            ..Self::default()
        }
    }
}
