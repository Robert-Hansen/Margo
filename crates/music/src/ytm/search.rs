//! Help with finding music: words while typing, earlier searches, and what to look for.
use super::*;

pub const FILE: &str = "music-searches.json";
pub const RECENT: usize = 8;
/// Wait for a pause in the typing before asking YouTube.
pub const PAUSE: Duration = Duration::from_millis(250);
pub const KINDS: [&str; 5] = ["All", "Songs", "Albums", "Artists", "Playlists"];

#[derive(Default)]
pub struct Finder {
    /// The text of the last look, and when it changed.
    pub typed: Option<(Instant, String)>,
    pub asked: String,
    pub words: Vec<String>,
    /// The text that the words belong to.
    pub words_for: String,
    pub recent: Option<Vec<String>>,
}

impl State {
    pub fn searching(&self) -> bool {
        self.location.as_ref().is_some_and(|p| p.op == "search")
    }

    /// The kind of result on screen, or the one a new search shows.
    pub fn search_kind(&self) -> &'static str {
        let title = self.location.as_ref().filter(|p| p.op == "search");
        KINDS
            .into_iter()
            .find(|k| title.is_some_and(|p| p.title == *k))
            .unwrap_or(KINDS[0])
    }

    /// Whether the words in the field were not searched for yet.
    pub fn typing(&self) -> bool {
        let text = self.query.text.trim();
        let done = self.location.as_ref().filter(|p| p.op == "search");
        !text.is_empty() && done.is_none_or(|p| p.q != text)
    }

    pub fn suggests(&self) -> bool {
        !local_audio() && !self.local_search() && (self.keys || self.typing())
    }

    /// Ask for words and results when the typing pauses.
    pub fn follow_typing(&mut self) {
        if !self.open || !self.suggests() {
            return;
        }
        let text = self.query.text.trim().to_owned();
        match &self.finder.typed {
            Some((at, last)) if *last == text => {
                if at.elapsed() >= PAUSE && !text.is_empty() && self.finder.asked != text {
                    self.send(json!({"op":"suggest","q":text}));
                    self.follow_search(&text)
                }
            }
            _ => self.finder.typed = Some((Instant::now(), text)),
        }
    }

    pub fn suggested(&mut self, v: &Value) {
        let q = v["suggest"].as_str().unwrap_or_default();
        // An answer to older words is of no use.
        if q == self.query.text.trim() {
            self.finder.words = serde_json::from_value(v["words"].clone()).unwrap_or_default();
            self.finder.words_for = q.into()
        }
    }

    pub fn recent(&self) -> &[String] {
        self.finder.recent.as_deref().unwrap_or_default()
    }

    pub fn load_recent(&mut self) {
        if self.finder.recent.is_none() {
            let saved = (!voice::preview())
                .then(|| std::fs::read(FILE).ok())
                .flatten()
                .and_then(|b| serde_json::from_slice(&b).ok());
            self.finder.recent = Some(saved.unwrap_or_default())
        }
    }

    pub fn searched(&mut self, q: &str) {
        self.load_recent();
        let list = self.finder.recent.get_or_insert_default();
        list.retain(|old| old.to_lowercase() != q.to_lowercase());
        list.insert(0, q.chars().take(80).collect());
        list.truncate(RECENT);
        self.save_recent()
    }

    pub fn forget_searches(&mut self) {
        self.finder.recent = Some(Vec::new());
        self.save_recent()
    }

    pub fn save_recent(&mut self) {
        if !voice::preview()
            && std::fs::write(FILE, serde_json::to_vec(self.recent()).unwrap()).is_err()
        {
            self.notice = t!("music-search-not-saved").into()
        }
    }

    pub fn look_for(&mut self, words: &str) {
        self.query = rune::TextEdit::new(words);
        self.search()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recent_searches_keep_the_newest_first() {
        let mut m = State::default();
        for i in 0..12 {
            m.searched(&format!("song {i}"))
        }
        m.searched("SONG 9");
        assert_eq!(m.recent().len(), RECENT);
        assert_eq!(m.recent()[0], "SONG 9");
        assert_eq!(m.recent()[1], "song 11");
        m.forget_searches();
        assert!(m.recent().is_empty());
    }
}
