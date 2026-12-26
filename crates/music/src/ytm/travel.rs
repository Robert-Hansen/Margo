//! Pages, their history and the search.
use super::*;
use search::KINDS;

impl State {
    pub fn visit(&mut self, op: &'static str, q: &str, title: &str) {
        if let Some(page) = self.location.as_mut().filter(|p| p.op == op && p.q == q) {
            // Another kind of result for the same words.
            page.title = title.into();
            return;
        }
        self.forward.clear();
        let library = |op| matches!(op, "playlists" | "albums" | "artists");
        let beside = |p: &MusicPage| p.op == op || library(p.op) && library(op);
        self.way = if self.location.as_ref().is_none_or(beside) {
            0.
        } else {
            1.
        };
        if op != "search" {
            self.query = Default::default()
        }
        if let Some(old) = self.leave() {
            if self.back.len() >= 64 {
                self.back.remove(0);
            }
            self.back.push(old);
        }
        self.location = Some(MusicPage {
            op,
            q: q.into(),
            title: title.into(),
            filter: String::new(),
        });
    }

    pub fn leave(&mut self) -> Option<MusicPage> {
        let mut old = self.location.take()?;
        old.filter = self.library_query.text.clone();
        Some(old)
    }

    pub fn navigate(&mut self, forward: bool) {
        let Some(page) = (if forward {
            self.forward.pop()
        } else {
            self.back.pop()
        }) else {
            return;
        };
        if let Some(old) = self.leave() {
            if forward {
                self.back.push(old)
            } else {
                self.forward.push(old)
            }
        }
        self.way = if forward { 1. } else { -1. };
        self.query = Default::default();
        self.library_query = rune::TextEdit::new(page.filter.clone());
        self.location = Some(page);
        self.load_location(false);
    }

    pub fn load_location(&mut self, refresh: bool) {
        let Some(page) = self.location.clone() else {
            return;
        };
        match page.op {
            "queue" => self.show_queue(),
            "playlists" | "albums" | "artists" => {
                self.library_tab = match page.op {
                    "albums" => LibraryTab::Albums,
                    "artists" => LibraryTab::Artists,
                    _ => LibraryTab::Playlists,
                };
                self.library();
                if refresh && page.op == "playlists" {
                    self.refresh_library();
                }
            }
            "home" => self.show_home(&page.q),
            op => self.browse(op, &page.q, &page.title),
        }
    }

    pub fn show_queue(&mut self) {
        self.visit("queue", "", "Queue");
        self.settings = false;
        self.keys = false;
        self.request += 1;
        self.rows = self.queue.clone();
        self.queue_art(false);
        self.collection = false;
        self.liked_view = false;
        self.front = None;
        self.heading = "Queue".into();
        self.notice.clear();
        self.busy = false;
    }

    pub fn local_search(&self) -> bool {
        self.account && self.in_library()
    }

    pub fn input(&self) -> &rune::TextEdit {
        if self.local_search() {
            &self.library_query
        } else {
            &self.query
        }
    }

    pub fn input_mut(&mut self) -> &mut rune::TextEdit {
        if self.local_search() {
            &mut self.library_query
        } else {
            &mut self.query
        }
    }

    pub fn matches(&self) -> Vec<usize> {
        let q = self.library_query.text.trim();
        if !self.local_search() || q.is_empty() {
            return (0..self.rows.len())
                .filter(|&i| !self.hidden(&self.rows[i]))
                .collect();
        }
        let query = q.to_lowercase();
        let words: Vec<_> = query.split_whitespace().collect();
        self.rows
            .iter()
            .enumerate()
            .filter_map(|(i, t)| {
                if self.hidden(t) {
                    return None;
                }
                let text = format!("{} {}", t.title, t.artist).to_lowercase();
                words.iter().all(|word| text.contains(word)).then_some(i)
            })
            .collect()
    }

    pub fn clear_filter(&mut self) {
        self.library_query = Default::default();
    }

    pub fn clear_navigation(&mut self) {
        self.location = None;
        self.back.clear();
        self.forward.clear();
        self.clear_filter();
    }

    pub fn browse(&mut self, op: &'static str, q: &str, title: &str) {
        self.visit(op, q, title);
        self.more = None;
        self.appending = false;
        self.collection = matches!(op, "playlist" | "album" | "artist");
        self.liked_view = op == "playlist" && q == "LM";
        self.front = None;
        self.request += 1;
        self.keys = false;
        self.notice.clear();
        self.busy = true;
        self.settings = false;
        self.rows.clear();
        self.heading = title.into();
        if op == "search" {
            if self.query.text.trim() != q {
                self.query = rune::TextEdit::new(q)
            }
            self.finder.asked = q.into();
            if q.is_empty() {
                self.busy = false;
                return;
            }
        }
        let mut ask = json!({"op":op,"q":q,"request":self.request});
        if op == "search" {
            ask["kind"] = json!(self.search_kind().to_lowercase())
        }
        self.send(ask)
    }

    pub fn search(&mut self) {
        if self.local_search() {
            self.keys = false;
            return;
        }
        let q = self.query.text.trim().to_owned();
        if !q.is_empty() {
            self.searched(&q);
            let shown = self.busy || !self.rows.is_empty();
            if shown && self.searching() && !self.typing() {
                // The results came while the words were typed.
                self.keys = false;
                self.settings = false;
                return;
            }
            let kind = self.search_kind();
            self.browse("search", &q, kind)
        }
    }
}

impl State {
    /// The search with its keyboard, which starts with earlier searches.
    pub fn open_search(&mut self) {
        if !self.searching() {
            let q = self.query.text.trim().to_owned();
            self.browse("search", &q, KINDS[0])
        }
        self.settings = false;
        self.digits = false;
        self.keys = true
    }

    /// Show results while someone types. For the way back it stays the same page, and the
    /// last results stay until the new ones are there.
    pub fn follow_search(&mut self, q: &str) {
        let (keys, kind) = (self.keys, self.search_kind());
        let old = if let Some(page) = self.location.as_mut().filter(|p| p.op == "search") {
            page.q = q.into();
            std::mem::take(&mut self.rows)
        } else {
            Vec::new()
        };
        self.browse("search", q, kind);
        self.rows = old;
        self.keys = keys
    }

    pub fn show_home(&mut self, params: &str) {
        self.mood = params.into();
        self.browse("home", params, "Home")
    }

    pub fn expand(&mut self) {
        if self.now().is_none() {
            return;
        }
        if matches!(self.picker, Some(Picker::Song | Picker::AddTo)) {
            self.picker = None
        }
        self.transition = Some((Instant::now(), self.progress()));
        self.expanded = !self.expanded;
        if self.lists() {
            self.queue_art(true)
        }
        self.ask_lyrics()
    }
}
