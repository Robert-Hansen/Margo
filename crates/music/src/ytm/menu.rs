//! The menu that opens when a song is held: the queue, radio, ratings, playlists and
//! the pages behind the song.
use super::*;

/// The song the menu is about.
pub struct Held {
    pub item: Item,
    /// Its place in the queue, when it was held there.
    pub queued: Option<usize>,
}

/// Where a song was held.
#[derive(Clone, Copy)]
pub enum Place {
    Row(usize),
    Queue(usize),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    PlayNext,
    Queue,
    Radio,
    Like,
    Dislike,
    Playlist,
    Remove,
    Browser,
    Artist,
    Album,
}

/// Playlists a song can be added to. Liked Music has its own button.
pub fn playlists(m: &State) -> impl Iterator<Item = &Item> {
    m.saved.iter().filter(|p| {
        let id = p.id.trim_start_matches("VL");
        p.list && !p.album && !p.artist_page && !matches!(id, "LM" | "SE")
    })
}

/// The song on the website, which also plays what YouTube keeps from this player.
pub fn page(id: &str) -> Option<String> {
    let plain = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    (!id.is_empty() && id.chars().all(plain))
        .then(|| format!("https://music.youtube.com/watch?v={id}"))
}

impl State {
    pub fn hold(&mut self, place: Place) {
        let (item, queued) = match place {
            Place::Row(i) => (self.rows.get(i), (self.heading == "Queue").then_some(i)),
            Place::Queue(i) => (self.queue.get(i), Some(i)),
        };
        let Some(item) = item.filter(|t| !t.list && !self.hidden(t)).cloned() else {
            return;
        };
        // The buttons show the rating the song has now.
        self.rate_song(&item, false, false);
        if !local_audio() && (item.artist_id.is_none() || item.album_id.is_none()) {
            self.send(json!({"op":"metadata","g":self.g,"id":item.id}))
        }
        self.held = Some(Held { item, queued });
        self.picker = Some(Picker::Song)
    }

    /// Fill in the artist and album pages once they are known.
    pub fn learn(&mut self, metadata: &Value) {
        if let Some(held) = &mut self.held
            && let Ok(extra) = serde_json::from_value::<Item>(metadata.clone())
            && extra.id == held.item.id
        {
            let t = &mut held.item;
            t.artist_id = t.artist_id.take().or(extra.artist_id);
            t.album_id = t.album_id.take().or(extra.album_id);
            if t.album_title.is_empty() {
                t.album_title = extra.album_title
            }
            if t.main_artist.is_empty() {
                t.main_artist = extra.main_artist
            }
        }
    }

    pub fn say(&mut self, text: &'static str) {
        if self.now().is_some() {
            self.rating_note = Some((Instant::now(), text))
        } else {
            // The player bar shows notes, and it is not there yet.
            self.notice = text.into()
        }
    }

    pub fn actions(&self, held: &Held) -> Vec<(Action, &'static str, &'static str)> {
        let t = &held.item;
        let current = held.queued == Some(self.index);
        let mut all = Vec::new();
        if !current {
            all.push((Action::PlayNext, "next", t!("music-play-next")))
        }
        if held.queued.is_none() {
            all.push((Action::Queue, "queue", t!("music-add-to-queue")))
        }
        if !local_audio() {
            all.push((Action::Radio, "radio", t!("music-start-radio")))
        }
        if self.account {
            let rating = self.ratings.get(t.rating_key());
            all.push(if rating.is_some_and(|r| r.liked) {
                (Action::Like, "heart-filled", t!("music-remove-like"))
            } else {
                (Action::Like, "heart", t!("music-like"))
            });
            if self.prefs.content.dislike {
                let down = rating.is_some_and(|r| r.disliked);
                let name = if down {
                    t!("music-remove-dislike")
                } else {
                    t!("music-dislike")
                };
                all.push((Action::Dislike, "dislike", name))
            }
            if playlists(self).next().is_some() {
                all.push((Action::Playlist, "library", t!("music-add-to-playlist")))
            }
        }
        if held.queued.is_some() && !current {
            all.push((Action::Remove, "close", t!("music-remove-from-queue")))
        }
        if !local_audio() {
            all.push((Action::Browser, "link", t!("music-open-youtube")))
        }
        // These can arrive a moment later, so they come last and nothing moves.
        if t.artist_id.is_some() {
            all.push((Action::Artist, "mic", t!("music-go-to-artist")))
        }
        if t.album_id.is_some() {
            all.push((Action::Album, "disc", t!("music-go-to-album")))
        }
        all
    }

    pub fn act(&mut self, action: Action) {
        self.picker = None;
        let Some(held) = self.held.take() else { return };
        let t = &held.item;
        match action {
            Action::PlayNext => {
                if held.queued.is_none() || self.unqueue(&held).is_some() {
                    self.enqueue(held.item, true);
                    self.say(t!("music-plays-next"))
                }
            }
            Action::Queue => {
                self.enqueue(held.item, false);
                self.say(t!("music-added-to-queue"))
            }
            Action::Remove => {
                if let Some((i, song)) = self.unqueue(&held) {
                    self.note_removed(i, song);
                    self.queue_changed()
                }
            }
            Action::Radio => self.ask_radio(held.item),
            Action::Like => self.rate_song(t, true, false),
            Action::Dislike => self.rate_song(t, true, true),
            Action::Playlist => {
                self.held = Some(held);
                self.picker = Some(Picker::AddTo)
            }
            Action::Browser => {
                if let Some(link) = page(&t.id) {
                    platform::open_link(&link)
                }
            }
            Action::Artist => {
                if let Some(id) = &t.artist_id {
                    let name = if t.main_artist.is_empty() {
                        &t.artist
                    } else {
                        &t.main_artist
                    };
                    self.open_page("artist", id, name)
                }
            }
            Action::Album => {
                if let Some(id) = &t.album_id {
                    let name = if t.album_title.is_empty() {
                        t!("music-album")
                    } else {
                        &t.album_title
                    };
                    self.open_page("album", id, name)
                }
            }
        }
    }

    /// Similar songs take the place of the queue once they are there.
    pub fn ask_radio(&mut self, song: Item) {
        self.serial += 1;
        self.send(json!({"op":"radio","id":song.id,"token":self.serial}));
        self.radio = Some((self.serial, song));
        self.say(t!("music-starting-radio"))
    }

    pub fn open_page(&mut self, op: &'static str, id: &str, name: &str) {
        if self.expanded {
            self.expand()
        }
        self.browse(op, id, name)
    }

    /// Put a song after the current one, or at the end of the queue. `rank` is the
    /// order without shuffle, so the song keeps its place when shuffle is turned off.
    pub fn enqueue(&mut self, mut item: Item, next: bool) {
        let Some(current) = self.now().map(|t| t.rank) else {
            item.rank = 0;
            self.source.clear();
            self.removed = None;
            self.queue = vec![item];
            self.play(0);
            return;
        };
        if next {
            for t in self.queue.iter_mut().filter(|t| t.rank > current) {
                t.rank += 1
            }
            item.rank = current + 1;
            self.queue.insert(self.index + 1, item)
        } else {
            item.rank = self.queue.iter().map(|t| t.rank + 1).max().unwrap_or(0);
            self.queue.push(item)
        }
        self.queue_changed()
    }

    /// Take a held song out of the queue. The current song always stays.
    pub fn unqueue(&mut self, held: &Held) -> Option<(usize, Item)> {
        // The queue may have changed while the menu was open.
        let i = held.queued?;
        Some((i, self.take(i, &held.item.id)?))
    }

    /// The same for a song that was swiped away.
    pub fn drop_queued(&mut self, i: usize, id: &str) {
        if let Some(song) = self.take(i, id) {
            self.note_removed(i, song);
            self.queue_changed()
        }
    }

    pub fn take(&mut self, i: usize, id: &str) -> Option<Item> {
        if i == self.index || self.queue.get(i).is_none_or(|t| t.id != id) {
            return None;
        }
        let song = self.queue.remove(i);
        if i < self.index {
            self.index -= 1
        }
        Some(song)
    }

    pub fn queue_changed(&mut self) {
        if self.heading == "Queue" {
            self.rows = self.queue.clone();
            self.queue_art(false)
        } else if self.lists() {
            self.queue_art(true)
        }
        self.remember()
    }

    pub fn add_to_playlist(&mut self, row: usize) {
        let list = playlists(self).nth(row).map(|p| p.id.clone());
        if let (Some(held), Some(list)) = (self.held.take(), list) {
            self.send(json!({"op":"add","id":held.item.id,"playlist":list}));
            self.say(t!("music-adding"))
        }
    }

    pub fn added(&mut self, ok: bool) {
        self.say(if ok {
            t!("music-added")
        } else {
            t!("music-not-added")
        })
    }

    /// Similar songs arrived. The held song plays first, without starting over if it
    /// is already playing.
    pub fn start_radio(&mut self, v: &Value) {
        if self
            .radio
            .as_ref()
            .is_none_or(|r| Some(r.0) != v["token"].as_u64())
        {
            return;
        }
        let Some((_, seed)) = self.radio.take() else {
            return;
        };
        let mut songs: Vec<Item> = serde_json::from_value(v["rows"].clone()).unwrap_or_default();
        songs.retain(|t| !t.list && t.id != seed.id);
        if songs.is_empty() {
            self.say(t!("music-radio-not-started"));
            return;
        }
        let playing = self.now().is_some_and(|t| t.id == seed.id)
            && matches!(self.playback, Playback::Playing | Playback::Loading);
        songs.insert(0, seed);
        for (rank, t) in songs.iter_mut().enumerate() {
            t.rank = rank
        }
        self.removed = None;
        self.queue = songs;
        self.index = 0;
        self.source = "Radio".into();
        if self.shuffle {
            self.reorder(true)
        }
        if !playing {
            self.play(self.index)
        }
        self.queue_changed();
        self.say(t!("music-radio-started"))
    }
}
