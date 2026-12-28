//! Which song plays, and which one after it.
use super::*;

/// A song of the queue that is being moved.
#[derive(Clone, Copy)]
pub struct Lifted {
    /// Its place among the songs that are shown.
    pub from: usize,
    pub pointer: f32,
    /// Where on the song the finger is.
    pub grab: f32,
}

/// After this many milliseconds, going back starts the same song again.
const AGAIN: u64 = 3000;

impl State {
    pub fn play(&mut self, i: usize) {
        self.play_at(i, 0)
    }

    pub fn play_at(&mut self, i: usize, at: u64) {
        if self.queue.get(i).is_some_and(|t| self.hidden(t)) {
            self.next_song();
            return;
        }
        self.remove_guard = None;
        if self
            .rating_note
            .is_some_and(|(_, text)| text == t!("music-like-again"))
        {
            self.rating_note = None;
        }
        self.bands = [0.; 24];
        if i < self.queue.len() && self.absent() {
            self.start_again();
            self.send(json!({"op":"volume","value":self.level()}))
        }
        let Some(t) = self.queue.get(i) else { return };
        let reuse = self.index == i && self.playback == Playback::Ready;
        self.turn = if i < self.index { -1. } else { 1. };
        self.index = i;
        self.g += 1;
        self.began = Some(Instant::now());
        self.lifted = None;
        self.position = at / 1000;
        if !reuse {
            let hue = self.hue.take();
            if let Some(cover) = self.cover.take() {
                self.past = Some((cover, hue))
            }
            if self.thumbs.contains_key(&t.art) {
                self.dressed = self.began
            }
        }
        self.lyrics = None;
        self.timed.clear();
        self.ms = at;
        self.anchor = None;
        self.asking = false;
        self.seeking = None;
        self.playback = Playback::Loading;
        self.playback_error.clear();
        self.notice.clear();
        let play = json!({"op":"play","id":t.id,"art":t.art,"len":t.len,"g":self.g,"at":at});
        self.send(play);
        self.missing_metadata();
        self.remember();
        self.request_rating(false);
        self.ask_lyrics()
    }

    pub fn queue_art(&mut self, up_next: bool) {
        let first = if up_next { self.index } else { 0 };
        let rows: Vec<_> = self
            .queue
            .iter()
            .skip(first)
            .chain(self.alike.rows.iter().flatten())
            .filter(|t| !t.art.is_empty() && !self.thumbs.contains_key(&t.art))
            .map(|t| json!({"art":t.art}))
            .collect();
        if !rows.is_empty() {
            self.send(json!({"op":"queue_art","rows":rows}))
        }
    }

    pub fn select_queued(&mut self, i: usize) {
        if i == self.index && matches!(self.playback, Playback::Ready | Playback::Paused) {
            self.toggle()
        } else {
            self.play(i)
        }
    }

    pub fn choose(&mut self, i: usize) {
        self.broken = 0;
        self.radio = None;
        if self.rows.get(i).is_some_and(|t| self.hidden(t)) {
            return;
        }
        if self.heading == "Queue" && i < self.queue.len() {
            self.select_queued(i);
            return;
        }
        if self.searching() {
            let q = self.query.text.trim().to_owned();
            if !q.is_empty() {
                self.searched(&q)
            }
        }
        if let Some(t) = self.rows.get(i) {
            if t.list {
                let t = t.clone();
                self.browse(
                    if t.artist_page {
                        "artist"
                    } else if t.album {
                        "album"
                    } else {
                        "playlist"
                    },
                    &t.id,
                    &t.title,
                )
            } else if self.searching() && !local_audio() {
                self.play_alone(t.clone())
            } else {
                let index = self.rows[..i]
                    .iter()
                    .filter(|v| !v.list && !self.hidden(v))
                    .count();
                self.source = if self.collection {
                    self.heading.clone()
                } else {
                    String::new()
                };
                self.removed = None;
                self.queue = self
                    .rows
                    .iter()
                    .filter(|v| !v.list && !self.hidden(v))
                    .cloned()
                    .collect();
                for (rank, t) in self.queue.iter_mut().enumerate() {
                    t.rank = rank
                }
                self.index = index;
                if self.shuffle {
                    self.reorder(true)
                }
                self.play(self.index)
            }
        }
    }

    /// Play a song that was searched for. Similar ones follow, not the other results.
    fn play_alone(&mut self, mut song: Item) {
        song.rank = 0;
        self.source.clear();
        self.removed = None;
        self.queue = vec![song];
        self.index = 0;
        self.play(0);
        if self.prefs.endless && self.prefs.advance {
            self.ask_similar()
        }
    }

    /// Play the songs on the page, in their order or mixed.
    pub fn play_page(&mut self, mixed: bool) {
        use std::hash::{BuildHasher, RandomState};

        let songs: Vec<usize> = (0..self.rows.len())
            .filter(|&i| !self.rows[i].list && !self.hidden(&self.rows[i]))
            .collect();
        if songs.is_empty() {
            return;
        }
        let first = if mixed {
            (RandomState::new().hash_one(songs.len()) % songs.len() as u64) as usize
        } else {
            0
        };
        self.shuffle = mixed;
        self.choose(songs[first])
    }

    pub fn toggle(&mut self) {
        match self.playback {
            // A song that still loads is quiet when it comes.
            Playback::Playing | Playback::Loading => {
                self.playback = Playback::Paused;
                self.playback_error.clear();
                self.send(json!({"op":"pause"}))
            }
            Playback::Paused => {
                self.playback = Playback::Playing;
                self.send(json!({"op":"resume"}))
            }
            Playback::Ready | Playback::Failed => self.play_at(self.index, self.ms),
            Playback::Idle => self.play(self.index),
        }
    }
}

impl State {
    pub fn cycle_repeat(&mut self) {
        self.repeat = match self.repeat {
            Repeat::Off => Repeat::All,
            Repeat::All => Repeat::One,
            Repeat::One => Repeat::Off,
        };
        self.remember();
    }

    pub fn reorder(&mut self, keep_current: bool) {
        use std::hash::{BuildHasher, RandomState};

        let current = self.now().map(|t| t.rank);
        if self.shuffle {
            let seed = RandomState::new();
            self.queue.sort_by_cached_key(|t| {
                (
                    keep_current && Some(t.rank) != current,
                    seed.hash_one(t.rank),
                )
            });
        } else {
            self.queue.sort_by_key(|t| t.rank)
        }
        self.index = self
            .queue
            .iter()
            .position(|t| Some(t.rank) == current)
            .unwrap_or_default();
        if self.heading == "Queue" {
            self.rows = self.queue.clone()
        }
    }

    pub fn toggle_shuffle(&mut self) {
        self.shuffle = !self.shuffle;
        self.reorder(true);
        self.remember()
    }

    pub fn next_song(&mut self) {
        if let Some(i) = self
            .queue
            .iter()
            .enumerate()
            .skip(self.index + 1)
            .find(|(_, t)| !self.hidden(t))
            .map(|(i, _)| i)
        {
            self.play(i)
        } else if self.repeat == Repeat::All {
            if self.shuffle && self.queue.len() > 1 {
                let last = self.queue[self.index].rank;
                self.reorder(false);
                if self.queue[0].rank == last {
                    self.queue.swap(0, 1);
                    if self.heading == "Queue" {
                        self.rows = self.queue.clone()
                    }
                }
            }
            if let Some(i) = self.queue.iter().position(|t| !self.hidden(t)) {
                self.play(i)
            }
        }
    }

    /// Move past a song that cannot play. A few in a row point to a bigger problem,
    /// so then the reason stays on screen.
    pub fn skip_broken(&mut self) {
        const LIMIT: u8 = 4;
        self.broken = self.broken.saturating_add(1);
        let others = self
            .queue
            .iter()
            .enumerate()
            .any(|(i, t)| i != self.index && !self.hidden(t));
        if !self.prefs.advance || !others || self.broken > LIMIT {
            return;
        }
        self.next_song();
        if self.playback == Playback::Loading {
            self.rating_note = Some((Instant::now(), t!("music-skipped")))
        }
    }

    pub fn previous(&mut self) {
        let started = !matches!(self.playback, Playback::Loading | Playback::Failed);
        if started && self.ms > AGAIN {
            self.seek(0);
            return;
        }
        let prior = self
            .queue
            .iter()
            .take(self.index)
            .rposition(|t| !self.hidden(t));
        let fallback = if self.repeat == Repeat::All {
            self.queue.iter().rposition(|t| !self.hidden(t))
        } else {
            Some(self.index)
        };
        if let Some(i) = prior.or(fallback) {
            self.play(i)
        }
    }
}

impl State {
    /// The songs after the current one, and their seconds.
    pub fn ahead(&self) -> (usize, u64) {
        let rest = self.queue.iter().skip(self.index + 1);
        rest.filter(|t| !self.hidden(t))
            .fold((0, 0), |(n, len), t| (n + 1, len + t.len))
    }

    /// Move a song that waits in the queue to another place after the current one.
    pub fn move_queued(&mut self, from: usize, to: usize) {
        let waits = self.index + 1..self.queue.len();
        if from == to || !waits.contains(&from) || !waits.contains(&to) {
            return;
        }
        let song = self.queue.remove(from);
        self.queue.insert(to, song);
        // A mixed queue keeps the order it had before.
        if !self.shuffle {
            self.rank_all()
        }
        self.queue_changed()
    }

    /// The order of the queue becomes the one without shuffle.
    pub fn rank_all(&mut self) {
        for (rank, t) in self.queue.iter_mut().enumerate() {
            t.rank = rank
        }
    }

    pub fn clear_queue(&mut self) {
        while self.queue.len() > self.index + 1
            && let Some(song) = self.queue.pop()
        {
            self.note_removed(self.queue.len(), song)
        }
        self.cleared = self.now().map(|t| t.id.clone());
        self.queue_changed()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn playing(count: usize) -> State {
        let songs: Vec<_> = (0..count)
            .map(|i| json!({"id":i.to_string(),"title":"A","len":100,"rank":i}))
            .collect();
        let mut m = State::default();
        m.restore(&json!({"resume":songs,"index":1,"ms":0}));
        m.playback = Playback::Playing;
        m
    }

    fn ids(m: &State) -> String {
        m.queue.iter().map(|t| t.id.as_str()).collect()
    }

    #[test]
    fn songs_move_within_what_is_ahead() {
        let mut m = playing(5);
        m.move_queued(4, 2);
        assert_eq!((ids(&m).as_str(), m.index), ("01423", 1));
        // Neither the current song nor a place before it.
        m.move_queued(1, 3);
        m.move_queued(3, 0);
        m.move_queued(3, 9);
        assert_eq!(ids(&m), "01423");
        assert_eq!(m.ahead(), (3, 300));
        m.toggle_shuffle();
        m.toggle_shuffle();
        assert_eq!((ids(&m).as_str(), m.index), ("01423", 1));
    }

    #[test]
    fn a_cleared_queue_fills_again_near_the_end() {
        let mut m = playing(3);
        m.clear_queue();
        assert_eq!(ids(&m), "01");
        m.keep_going();
        assert!(m.similar.is_none());
        m.ms = 85_000;
        m.keep_going();
        assert!(m.similar.is_some());
    }

    #[test]
    fn going_back_starts_a_song_again_first() {
        let mut m = playing(3);
        m.ms = 9000;
        m.previous();
        assert_eq!((m.index, m.ms), (1, 0));
        m.previous();
        assert_eq!((m.index, m.turn), (0, -1.));
    }

    #[test]
    fn a_found_song_is_followed_by_similar_ones() {
        let mut m = State::default();
        m.browse("search", "one", "All");
        m.receive(json!({"request":m.request,"rows":[{"id":"a"},{"id":"b"}]}));
        m.choose(1);
        assert_eq!(ids(&m), "b");
        let token = m.similar.as_ref().unwrap().0;
        m.receive(json!({"radio":true,"token":token,"rows":[{"id":"b"},{"id":"c"}]}));
        assert_eq!(ids(&m), "bc");
        assert_eq!(m.recent(), ["one"]);
        // Without endless playing nothing follows.
        m.prefs.endless = false;
        m.choose(0);
        assert!(ids(&m) == "a" && m.similar.as_ref().unwrap().0 == token);
    }

    #[test]
    fn a_page_plays_in_order_or_mixed() {
        let mut m = State::default();
        m.browse("album", "x", "LP");
        m.receive(json!({"request":m.request,"rows":[{"id":"a"},{"id":"b"},{"id":"c"}]}));
        m.play_page(true);
        assert!(m.shuffle && m.queue.len() == 3 && m.index == 0);
        m.play_page(false);
        assert_eq!((ids(&m).as_str(), m.source.as_str()), ("abc", "LP"));
    }
}
