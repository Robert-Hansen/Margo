//! Brings back songs that were taken out of the queue by mistake.
use super::*;

/// How long they can be brought back.
pub const OFFER: Duration = Duration::from_secs(8);

pub struct Removed {
    pub at: Instant,
    /// Each song and the place it had when it was taken out, in that order.
    pub songs: Vec<(usize, Item)>,
}

impl State {
    pub fn note_removed(&mut self, i: usize, song: Item) {
        let at = Instant::now();
        match &mut self.removed {
            Some(r) if r.at.elapsed() < OFFER => {
                r.at = at;
                r.songs.push((i, song))
            }
            _ => {
                self.removed = Some(Removed {
                    at,
                    songs: vec![(i, song)],
                })
            }
        }
    }

    /// Put the songs back where they were. What plays goes on.
    pub fn undo_removed(&mut self) {
        let Some(removed) = self.removed.take() else {
            return;
        };
        if self.now().is_none() {
            return;
        }
        for (i, song) in removed.songs.into_iter().rev() {
            let i = i.min(self.queue.len());
            self.queue.insert(i, song);
            if i <= self.index {
                self.index += 1
            }
        }
        if !self.shuffle {
            self.rank_all()
        }
        self.cleared = None;
        self.queue_changed()
    }

    pub fn forget_removed(&mut self) {
        if self
            .removed
            .as_ref()
            .is_some_and(|r| r.at.elapsed() >= OFFER)
        {
            self.removed = None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn playing() -> State {
        let songs: Vec<_> = (0..6)
            .map(|i| json!({"id":i.to_string(),"title":"A","len":100,"rank":i}))
            .collect();
        let mut m = State::default();
        m.restore(&json!({"resume":songs,"index":2,"ms":0}));
        m.playback = Playback::Playing;
        m
    }

    fn ids(m: &State) -> String {
        m.queue.iter().map(|t| t.id.as_str()).collect()
    }

    #[test]
    fn songs_come_back_to_their_places() {
        let mut m = playing();
        m.drop_queued(4, "4");
        m.drop_queued(0, "0");
        m.drop_queued(2, "3");
        assert_eq!((ids(&m).as_str(), m.index), ("125", 1));
        m.undo_removed();
        assert_eq!((ids(&m).as_str(), m.index), ("012345", 2));
        assert!(m.removed.is_none());
        assert!(m.queue.iter().enumerate().all(|(i, t)| t.rank == i));
        m.clear_queue();
        assert_eq!(ids(&m), "012");
        m.undo_removed();
        assert_eq!((ids(&m).as_str(), m.index), ("012345", 2));
        assert!(m.cleared.is_none());
    }

    #[test]
    fn the_next_song_may_start_before() {
        let mut m = playing();
        m.drop_queued(3, "3");
        m.next_song();
        m.undo_removed();
        assert_eq!(ids(&m), "012345");
        assert_eq!(m.now().unwrap().id, "4");
    }

    #[test]
    fn it_is_offered_for_a_moment_and_for_this_queue() {
        let mut m = playing();
        m.drop_queued(4, "4");
        m.forget_removed();
        assert!(m.removed.is_some());
        m.removed.as_mut().unwrap().at = Instant::now().checked_sub(OFFER).unwrap();
        m.forget_removed();
        assert!(m.removed.is_none());
        m.drop_queued(4, "5");
        m.browse("album", "x", "LP");
        m.receive(json!({"request":m.request,"rows":[{"id":"a"},{"id":"b"}]}));
        m.choose(0);
        assert!(m.removed.is_none());
        // Moving a song to the front of the queue takes nothing away.
        m.hold(menu::Place::Queue(1));
        m.act(menu::Action::PlayNext);
        assert!(m.removed.is_none() && ids(&m) == "ab");
    }
}
