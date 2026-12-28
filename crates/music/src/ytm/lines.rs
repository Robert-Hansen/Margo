//! The lyrics widget: the line that is sung now, large enough to read from a distance.
//! And similar songs that keep the queue going.
use super::*;

pub const KIND: usize = kinds::LYRICS;
/// Songs behind the current one that are kept in an endless queue.
pub const BEHIND: usize = 100;

impl State {
    /// Get lyrics while a widget shows them, also when the player is closed.
    pub fn follow(&mut self, on: bool) {
        self.verse = on;
        self.ask_lyrics()
    }

    /// The line that is sung now.
    pub fn line(&self) -> usize {
        let ms = self
            .time_ms()
            .saturating_add_signed(self.prefs.offset.into());
        self.line_at(ms)
    }

    pub fn line_at(&self, ms: u64) -> usize {
        self.timed.partition_point(|l| l.0 <= ms).saturating_sub(1)
    }

    /// The last playable song is on, and nothing else decides what follows.
    pub fn runs_out(&self) -> bool {
        self.prefs.endless
            && self.prefs.advance
            && self.repeat == Repeat::Off
            && self.sleep != Some(sound::Sleep::AfterSong)
            && (self.playback == Playback::Playing || self.strands())
            && !self
                .queue
                .iter()
                .skip(self.index + 1)
                .any(|t| !self.hidden(t))
    }

    /// The last song ended while nobody answered about similar ones.
    fn strands(&self) -> bool {
        self.playback == Playback::Idle && self.now().is_some_and(|t| self.unlike.about(&t.id))
    }

    /// A queue that was cleared stays empty until the song is nearly over.
    fn stays_empty(&self) -> bool {
        const BEFORE_END: u64 = 20_000;
        self.now().is_some_and(|t| {
            self.cleared.as_ref() == Some(&t.id) && self.ms + BEFORE_END < t.len * 1000
        })
    }

    /// Ask for similar songs once, when the queue runs out.
    pub fn keep_going(&mut self) {
        if !local_audio() && self.runs_out() && !self.stays_empty() {
            self.ask_similar()
        }
    }

    pub fn ask_similar(&mut self) {
        let Some(id) = self.now().map(|t| t.id.clone()) else {
            return;
        };
        if self.similar.as_ref().is_some_and(|m| m.1 == id) || !self.unlike.may_ask(&id) {
            return;
        }
        self.more_count += 1;
        // Apart from the numbers of radios the user starts.
        let token = (1 << 40) + self.more_count;
        self.send(json!({"op":"radio","id":id,"token":token}));
        self.similar = Some((token, id))
    }

    /// Similar songs for the end of the queue. False if these are for something else.
    pub fn add_similar(&mut self, v: &Value) -> bool {
        let Some((token, seed)) = &self.similar else {
            return false;
        };
        if v["token"].as_u64() != Some(*token) {
            return false;
        }
        // The user moved on to something else in the meantime.
        if self.now().is_none_or(|t| t.id != *seed) || !self.prefs.endless {
            return true;
        }
        if v["rows"].is_null() {
            self.unlike.note(seed);
            self.similar = None;
            return true;
        }
        self.unlike = Default::default();
        let songs: Vec<Item> = serde_json::from_value(v["rows"].clone()).unwrap_or_default();
        let mut rank = self.queue.iter().map(|t| t.rank + 1).max().unwrap_or(0);
        let mut known: std::collections::HashSet<String> =
            self.queue.iter().map(|t| t.id.clone()).collect();
        for mut song in songs {
            if song.list || !known.insert(song.id.clone()) {
                continue;
            }
            song.rank = rank;
            rank += 1;
            self.queue.push(song)
        }
        while self.index > BEHIND {
            self.queue.remove(0);
            self.index -= 1
        }
        self.queue_changed();
        // The song ended before the answer came.
        if self.playback == Playback::Idle {
            self.next_song()
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn playing(count: usize) -> State {
        let songs: Vec<_> = (0..count)
            .map(|i| json!({"id":format!("s{i}"),"title":"A","artist":"B","len":100,"rank":i}))
            .collect();
        let mut m = State::default();
        m.restore(&json!({"resume":songs,"index":count - 1,"ms":0}));
        m.playback = Playback::Playing;
        m
    }

    fn similar(token: u64) -> Value {
        json!({"radio":true,"token":token,"rows":[
            {"id":"s0","title":"A","artist":"B"},
            {"id":"n1","title":"C","artist":"D"},
            {"id":"n1","title":"C","artist":"D"},
            {"id":"n2","title":"E","artist":"F"}]})
    }

    #[test]
    fn similar_songs_follow_the_last_one() {
        let mut m = playing(2);
        m.keep_going();
        let token = m.similar.as_ref().unwrap().0;
        m.keep_going();
        assert_eq!(m.similar.as_ref().unwrap().0, token);
        m.receive(similar(token));
        let ids: Vec<_> = m.queue.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(ids, ["s0", "s1", "n1", "n2"]);
        assert_eq!((m.index, m.queue[3].rank), (1, 3));
        // The answer came after the end of the song.
        let mut m = playing(1);
        m.keep_going();
        m.playback = Playback::Idle;
        m.receive(similar(m.similar.as_ref().unwrap().0));
        assert_eq!(m.now().unwrap().id, "n1");
    }

    #[test]
    fn a_question_without_an_answer_is_asked_again() {
        let mut m = playing(1);
        m.keep_going();
        let token = m.similar.as_ref().unwrap().0;
        m.receive(json!({"radio":true,"token":token,"rows":null}));
        m.keep_going();
        assert!(m.similar.is_none(), "not at once");
        // The song may end in the meantime, and the music goes on after the answer.
        m.playback = Playback::Idle;
        assert!(m.runs_out());
        m.ask_similar();
        assert!(m.similar.is_none());
        m.similar = Some((9, "s0".into()));
        m.receive(similar(9));
        assert_eq!(m.now().unwrap().id, "n1");
        // Without a question, a queue that ended has ended.
        m.playback = Playback::Idle;
        assert!(!m.runs_out());
    }

    #[test]
    fn nothing_is_added_when_the_queue_should_end() {
        for change in [
            |m: &mut State| m.prefs.endless = false,
            |m: &mut State| m.prefs.advance = false,
            |m: &mut State| m.repeat = Repeat::All,
            |m: &mut State| m.sleep = Some(sound::Sleep::AfterSong),
            |m: &mut State| m.index = 0,
        ] {
            let mut m = playing(2);
            change(&mut m);
            m.keep_going();
            assert!(m.similar.is_none());
        }
        // Another song was chosen before the answer came.
        let mut m = playing(2);
        m.keep_going();
        let token = m.similar.as_ref().unwrap().0;
        m.index = 0;
        m.receive(similar(token));
        assert_eq!(m.queue.len(), 2);
    }
}
