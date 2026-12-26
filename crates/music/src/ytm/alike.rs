//! Similar songs, shown where a song has no lyrics.
use super::*;

/// As many as someone looks through.
const MOST: usize = 12;
/// Keeps these requests apart from those for the end of the queue.
const TOKENS: u64 = 1 << 41;

#[derive(Default)]
pub struct Alike {
    /// The song that they are like.
    pub to: String,
    pub token: u64,
    /// Nothing until the answer comes.
    pub rows: Option<Vec<Item>>,
}

impl State {
    /// The search for lyrics is over, and there are none.
    pub fn no_lyrics(&self) -> bool {
        self.lyrics.as_deref() == Some("") && self.timed.is_empty()
    }

    /// Ask once for each song, and only while its missing lyrics are on the screen.
    pub fn find_alike(&mut self) {
        if local_audio() || !self.open || !self.sings() || !self.no_lyrics() {
            return;
        }
        let Some(id) = self.now().map(|t| t.id.clone()) else {
            return;
        };
        if self.alike.to == id {
            return;
        }
        self.more_count += 1;
        let token = TOKENS + self.more_count;
        self.send(json!({"op":"radio","id":id,"token":token}));
        self.alike = Alike {
            to: id,
            token,
            rows: None,
        }
    }

    /// False if the songs are for something else.
    pub fn add_alike(&mut self, v: &Value) -> bool {
        let token = v["token"].as_u64().unwrap_or(0);
        if token <= TOKENS {
            return false;
        }
        if token == self.alike.token {
            let mut songs: Vec<Item> =
                serde_json::from_value(v["rows"].clone()).unwrap_or_default();
            // Those that come anyway are of no use here.
            songs.retain(|t| {
                !t.list && t.id != self.alike.to && !self.hidden(t) && !self.waits(&t.id)
            });
            songs.truncate(MOST);
            self.alike.rows = Some(songs);
            self.queue_art(true)
        }
        true
    }

    /// Whether a song is in the queue after the current one.
    pub fn waits(&self, id: &str) -> bool {
        self.queue.iter().skip(self.index + 1).any(|t| t.id == id)
    }

    pub fn alike_song(&self, i: usize) -> Option<&Item> {
        self.alike.rows.as_ref()?.get(i)
    }

    /// Add one of them to the end of the queue, once.
    pub fn queue_alike(&mut self, i: usize) {
        if let Some(song) = self.alike_song(i).cloned()
            && !self.waits(&song.id)
        {
            self.enqueue(song, false)
        }
    }

    /// Play one of them now. The rest of the queue comes after it.
    pub fn play_alike(&mut self, i: usize) {
        if let Some(song) = self.alike_song(i).cloned() {
            self.enqueue(song, true);
            self.next_song()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn silent() -> State {
        let mut m = State::default();
        let song = |i: usize| json!({"id":format!("s{i}"),"title":"A","len":100,"rank":i});
        m.restore(&json!({"resume":[song(0),song(1)],"index":0,"ms":0}));
        m.playback = Playback::Playing;
        m.open = true;
        m.expanded = true;
        m.lyrics = Some(String::new());
        m
    }

    #[test]
    fn similar_songs_take_the_place_of_missing_lyrics() {
        let mut m = silent();
        m.find_alike();
        let token = m.alike.token;
        m.find_alike();
        assert_eq!(m.alike.token, token);
        let rows = json!([{"id":"s0"},{"id":"s1"},{"id":"a"},{"id":"b"},{"id":"L","list":true}]);
        m.receive(json!({"radio":true,"token":token,"rows":rows}));
        let found = m.alike.rows.as_ref().unwrap().iter();
        assert_eq!(found.map(|t| t.id.as_str()).collect::<String>(), "ab");
        m.queue_alike(1);
        m.queue_alike(1);
        assert_eq!(m.queue.len(), 3);
        m.play_alike(0);
        assert_eq!(m.now().unwrap().id, "a");
        assert_eq!(m.queue.len(), 4);
        // The answer for a song that is over changes nothing.
        m.lyrics = Some(String::new());
        m.find_alike();
        m.receive(json!({"radio":true,"token":token,"rows":[{"id":"x"}]}));
        assert!(m.alike.rows.is_none() && m.queue.len() == 4);
    }

    #[test]
    fn nothing_is_asked_while_there_are_lyrics_or_nobody_looks() {
        for change in [
            |m: &mut State| m.lyrics = None,
            |m: &mut State| m.lyrics = Some("La la".into()),
            |m: &mut State| m.timed = vec![(0, "La".into())],
            |m: &mut State| m.expanded = false,
            |m: &mut State| m.up_next = true,
            |m: &mut State| m.open = false,
        ] {
            let mut m = silent();
            change(&mut m);
            m.find_alike();
            assert_eq!(m.alike.token, 0);
        }
    }
}
