//! Messages that wait until they are shown, and the pile that they lie on.
use super::*;

#[derive(PartialEq, Eq, Clone, Copy, Debug, Default)]
pub enum Level {
    Info,
    Success,
    Warning,
    #[default]
    Error,
    Critical,
}

impl Level {
    pub fn color(self) -> Color {
        oklcha(
            if LIGHT.get() { 0.52 } else { 0.78 },
            0.16,
            match self {
                Self::Info => 250.,
                Self::Success => 150.,
                Self::Warning => 78.,
                _ => 24.,
            },
            1.,
        )
    }

    pub fn icon(self) -> El {
        let glyph = match self {
            Self::Info => "i",
            Self::Success => "✓",
            Self::Warning => "!",
            Self::Error => "×",
            Self::Critical => "!",
        };
        el().size(20., 20.)
            .center()
            .radius(10.)
            .fill(self.color())
            .child(label(glyph, 14., ui(0.13)))
    }
}

/// A message that waits until it is shown. A plain text tells about an error.
#[derive(Default)]
pub struct Status {
    pub text: String,
    pub level: Level,
}

impl Status {
    pub fn clear(&mut self) {
        self.text.clear()
    }
}

impl std::ops::Deref for Status {
    type Target = str;

    fn deref(&self) -> &str {
        &self.text
    }
}

impl<T: Into<String>> From<T> for Status {
    fn from(text: T) -> Self {
        let level = Level::Error;
        let text = text.into();
        Self { text, level }
    }
}

/// Something worked.
pub fn done(text: impl Into<String>) -> Status {
    let level = Level::Success;
    let text = text.into();
    Status { text, level }
}

/// Something good to know.
pub fn tip(text: impl Into<String>) -> Status {
    let level = Level::Info;
    let text = text.into();
    Status { text, level }
}

/// Something the person has to change first.
pub fn check(text: impl Into<String>) -> Status {
    let level = Level::Warning;
    let text = text.into();
    Status { text, level }
}

pub struct Notice {
    pub msg: String,
    pub level: Level,
    pub count: usize,
    pub until: Option<Instant>,
    pub at: Instant,
}

/// Messages, the newest last. They lie on a pile that opens while the pointer is on it.
#[derive(Default)]
pub struct Queue {
    pub all: Vec<Notice>,
    pub over: Option<String>,
    pub left: Option<Instant>,
}

/// How long the pile stays open for the way from one message to the next.
pub const LEAVE: Duration = Duration::from_millis(220);

impl Queue {
    /// Whether all messages can be read, and not only the newest.
    pub fn open(&self) -> bool {
        self.over.is_some() || self.left.is_some_and(|t| t.elapsed() < LEAVE)
    }

    pub fn point(&mut self, msg: &str, on: bool, now: Instant) {
        if on {
            self.over = Some(msg.into())
        } else if self.over.as_deref() == Some(msg) {
            self.over = None;
            self.left = Some(now);
            // What waited for the pointer stays a moment longer.
            for n in &mut self.all {
                n.until = n.until.map(|t| t.max(now + Duration::from_millis(1500)))
            }
        }
    }

    pub fn dismiss(&mut self, msg: &str) {
        self.all.retain(|n| n.msg != msg);
        if self.over.as_deref() == Some(msg) {
            self.over = None;
            self.left = Some(Instant::now())
        }
    }

    pub fn demo_open(&mut self) {
        self.demo();
        self.over = Some("Save failed".into())
    }

    pub fn demo(&mut self) {
        for status in [
            // Not translated: only for a picture.
            done("Screen moved"),
            tip("Tip: hold a widget on the display to move it without opening this window"),
            "Save failed".into(),
            "Save failed".into(),
        ] {
            self.push(status, Instant::now())
        }
    }

    pub fn push(&mut self, status: Status, now: Instant) {
        let Status { text: msg, level } = status;
        let count = self
            .all
            .iter()
            .position(|v| v.msg == msg)
            .map_or(1, |i| self.all.remove(i).count + 1);
        let until = (level != Level::Error)
            .then(|| now + Duration::from_secs(if level == Level::Success { 4 } else { 6 }));
        self.all.push(Notice {
            at: now,
            msg,
            level,
            until,
            count,
        });
    }
}

#[test]
fn grouping_and_expiry() {
    let t = Instant::now();
    let mut q = Queue::default();
    for _ in 0..3 {
        q.push("Save failed".into(), t)
    }
    assert_eq!(q.all.len(), 1);
    assert_eq!(q.all[0].count, 3);
    assert!(q.all[0].until.is_none());
    q.push(done("Layout saved"), t);
    assert_eq!(q.all[1].until, Some(t + Duration::from_secs(4)))
}

#[test]
fn the_pile_opens_and_waits_for_the_pointer() {
    let t = Instant::now();
    let mut q = Queue::default();
    q.push(done("Layout saved"), t);
    q.push(done("Screen moved"), t);
    assert!(!q.open());
    q.point("Screen moved", true, t);
    // The pointer goes on to the next message, which may be told first.
    q.point("Layout saved", true, t);
    q.point("Screen moved", false, t);
    assert!(q.open());
    q.point("Layout saved", false, t + Duration::from_secs(9));
    assert!(q.all[0].until > Some(t + Duration::from_secs(10)));
    q.dismiss("Layout saved");
    assert_eq!(q.all.len(), 1);
}
