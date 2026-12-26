//! What was played, for how long and how often. Everything stays in a file on this
//! computer.
use super::*;
use chrono::{Days, NaiveDate};
use std::collections::{BTreeMap, HashMap};

pub const FILE: &str = "music-stats.json";
/// A song counts as played after this long, or half of it if it is shorter.
pub const PLAY_MS: u64 = 30_000;
pub const SAVE_EVERY: std::time::Duration = std::time::Duration::from_secs(60);

#[derive(serde::Serialize, serde::Deserialize, Clone, Default)]
pub struct Song {
    pub title: String,
    pub artist: String,
    pub art: String,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Default, PartialEq, Debug)]
pub struct Heard {
    pub ms: u64,
    pub plays: u32,
}

#[derive(serde::Serialize, serde::Deserialize, Default)]
#[serde(default)]
pub struct Book {
    pub songs: HashMap<String, Song>,
    pub days: BTreeMap<NaiveDate, HashMap<String, Heard>>,
}

#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum Range {
    Today,
    #[default]
    Week,
    Month,
    All,
}

#[derive(Default)]
pub struct Stats {
    /// Read when first needed.
    pub book: Option<Book>,
    pub range: Range,
    /// The playback this counts, its last position and how much of it was heard.
    pub song: (u64, u64, u64),
    pub changed: Option<Instant>,
    /// Another file than the usual one, for tests.
    place: Option<std::path::PathBuf>,
}

pub struct Summary {
    pub total: Heard,
    pub songs: Vec<(Song, Heard)>,
    pub artists: Vec<(String, Heard)>,
}

/// Tests and preview pictures leave the real numbers alone.
pub fn preview() -> bool {
    cfg!(any(test, feature = "testing"))
        || std::env::args().any(|a| a == "--scene" || a == "--snap")
}

/// Closing the player keeps what was counted since the last save.
impl Drop for Stats {
    fn drop(&mut self) {
        self.save(true)
    }
}

impl Stats {
    fn file(&self) -> Option<std::path::PathBuf> {
        let usual = || (!preview()).then(|| FILE.into());
        self.place.clone().or_else(usual)
    }

    /// None while the file cannot be read, so that nothing is written over it.
    fn book(&mut self) -> Option<&mut Book> {
        if self.book.is_none() {
            self.book = match self.file() {
                Some(file) => profiles::record(&file),
                None => Some(Book::default()),
            }
        }
        self.book.as_mut()
    }

    /// Count progress in a song. True once per playback, when it counts as a play.
    pub fn heard(&mut self, g: u64, at: u64, song: &Item, day: NaiveDate) -> bool {
        if self.song.0 != g {
            self.song = (g, at, 0);
            return false;
        }
        let step = at.saturating_sub(self.song.1);
        self.song.1 = at;
        // A larger step is a jump, not listening.
        if step == 0 || step > 2000 {
            return false;
        }
        let before = self.song.2;
        self.song.2 += step;
        let mark = match song.len {
            0 => PLAY_MS,
            len => PLAY_MS.min(len * 500),
        };
        let played = before < mark && self.song.2 >= mark;
        let Some(book) = self.book() else {
            return played;
        };
        let known = book.songs.entry(song.id.clone()).or_default();
        if known.title != song.title || known.art != song.art || known.artist != song.artist {
            *known = Song {
                title: song.title.clone(),
                artist: song.artist.clone(),
                art: song.art.clone(),
            }
        }
        let heard = book
            .days
            .entry(day)
            .or_default()
            .entry(song.id.clone())
            .or_default();
        heard.ms += step;
        heard.plays += u32::from(played);
        self.changed.get_or_insert_with(Instant::now);
        played
    }

    pub fn save(&mut self, now: bool) {
        if !self
            .changed
            .is_some_and(|at| now || at.elapsed() >= SAVE_EVERY)
        {
            return;
        }
        self.changed = None;
        if let Some(file) = self.file()
            && let Some(book) = &self.book
            && let Ok(data) = serde_json::to_vec(book)
            && profiles::replace(&file, &data).is_err()
        {
            self.changed = Some(Instant::now())
        }
    }

    pub fn erase(&mut self) {
        self.book = Some(Book::default());
        self.changed = Some(Instant::now());
        self.save(true)
    }

    pub fn load(&mut self) {
        self.book();
    }

    #[cfg(any(test, feature = "testing"))]
    pub fn is_empty(&self) -> bool {
        self.book.as_ref().is_none_or(|b| b.days.is_empty())
    }

    pub fn summary(&self, today: NaiveDate) -> Summary {
        let empty = Book::default();
        let book = self.book.as_ref().unwrap_or(&empty);
        let first = match self.range {
            Range::Today => today,
            Range::Week => today - Days::new(6),
            Range::Month => today - Days::new(29),
            Range::All => NaiveDate::MIN,
        };
        let mut total = Heard::default();
        let (mut songs, mut artists) = (HashMap::new(), HashMap::new());
        for (id, heard) in book.days.range(first..).flat_map(|d| d.1) {
            let song = book.songs.get(id).cloned().unwrap_or_default();
            for sum in [
                &mut total,
                songs.entry(id).or_insert_with(Heard::default),
                artists.entry(song.artist).or_insert_with(Heard::default),
            ] {
                sum.ms += heard.ms;
                sum.plays += heard.plays;
            }
        }
        let mut songs: Vec<_> = songs
            .into_iter()
            .map(|(id, heard)| (book.songs.get(id).cloned().unwrap_or_default(), heard))
            .collect();
        songs.sort_by(|a, b| (b.1.ms, &a.0.title).cmp(&(a.1.ms, &b.0.title)));
        let mut artists: Vec<_> = artists.into_iter().filter(|a| !a.0.is_empty()).collect();
        artists.sort_by(|a, b| (b.1.ms, &a.0).cmp(&(a.1.ms, &b.0)));
        Summary {
            total,
            songs,
            artists,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(n: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, n).unwrap()
    }

    fn song(id: &str, artist: &str, len: u64) -> Item {
        Item {
            id: id.into(),
            title: id.to_uppercase(),
            artist: artist.into(),
            len,
            ..Default::default()
        }
    }

    /// Plays `seconds` of a song and returns how often it counted as a play.
    fn listen(s: &mut Stats, g: u64, song: &Item, seconds: u64, on: NaiveDate) -> usize {
        (0..=seconds * 10)
            .filter(|n| s.heard(g, n * 100, song, on))
            .count()
    }

    #[test]
    fn listening_waits_for_a_file_that_cannot_be_read() {
        let place = std::env::temp_dir().join(format!("margo-stats-{}", std::process::id()));
        let a = song("a", "One", 200);
        let open = || {
            let mut s = Stats::default();
            s.place = Some(place.clone());
            s
        };
        // A folder in its place cannot be read, like a file that is locked.
        std::fs::create_dir(&place).unwrap();
        let mut s = open();
        // YouTube still hears about it.
        assert_eq!(listen(&mut s, 1, &a, 40, day(22)), 1);
        assert!(s.changed.is_none() && s.book.is_none());
        std::fs::remove_dir(&place).unwrap();
        // Now the file is back, with what was heard before.
        let old = r#"{"songs":{},"days":{"2026-12-01":{"b":{"ms":5000,"plays":1}}}}"#;
        std::fs::write(&place, old).unwrap();
        listen(&mut s, 2, &a, 10, day(22));
        s.save(true);
        let mut s = open();
        s.load();
        s.range = Range::All;
        assert_eq!(s.summary(day(22)).total.ms, 15_000);
        std::fs::remove_file(&place).unwrap();
    }

    #[test]
    fn counts_listening_and_not_jumps() {
        let mut s = Stats::default();
        let (a, b) = (song("a", "One", 200), song("b", "Two", 20));
        assert_eq!(listen(&mut s, 1, &a, 29, day(22)), 0);
        assert!(!s.heard(1, 190_000, &a, day(22))); // jumped ahead
        assert!(!s.heard(1, 190_900, &a, day(22)));
        assert!(s.heard(1, 191_000, &a, day(22)));
        assert!(!s.heard(1, 192_000, &a, day(22))); // only once
        assert_eq!(listen(&mut s, 2, &b, 11, day(22)), 1); // half of a short song
        s.range = Range::Today;
        let sum = s.summary(day(22));
        assert_eq!((sum.total.ms, sum.total.plays), (42_000, 2));
        assert_eq!((sum.songs[0].0.title.as_str(), sum.artists.len()), ("A", 2));
    }
}
