//! Made-up messages, for pictures and tests.
use super::*;

fn made(id: u32, from: &str, app: &str, minutes: i64, text: &str) -> Message {
    Message {
        id,
        from: from.into(),
        app: app.into(),
        text: text.into(),
        at: now() - minutes * 60,
        opens: "example".into(),
        fresh: true,
        hushed: false,
    }
}

impl Messages {
    pub fn sample() -> Self {
        let food = "Are you home at six? I can pick up food on the way, just say what you want.";
        let game = "One more round tonight? We start at nine.";
        let parcel = "Your parcel is ready. Pick it up before Friday.";
        let all = vec![
            made(3, "Ida", "Messenger", 2, food),
            made(2, "Sam", "Discord", 9, game),
            made(1, "Parcel", "Mail", 64, parcel),
        ];
        Self {
            reach: Reach::Allowed,
            known: all.iter().map(|m| m.id).collect(),
            all,
            begun: true,
            ..Self::default()
        }
    }

    /// None of them, because of this.
    pub fn without(reach: Reach) -> Self {
        Self {
            reach,
            ..Self::default()
        }
    }

    /// Nobody could read them so far, after so many tries.
    pub fn failed(fails: u32) -> Self {
        Self {
            fails,
            ..Self::default()
        }
    }

    /// One more message comes, as if the system had it.
    pub fn arrive(&mut self, from: &str, app: &str, text: &str) {
        let id = self.known.iter().max().map_or(1, |id| id + 1);
        let mut now = self.known.clone();
        now.insert(id);
        self.take(now, vec![made(id, from, app, 0, text)])
    }

    /// All of them go away.
    pub fn clear(&mut self) {
        self.take(HashSet::new(), Vec::new())
    }
}
