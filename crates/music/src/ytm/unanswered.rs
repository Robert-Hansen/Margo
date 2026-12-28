//! Questions about a song that nobody answered, because the network was away.
use std::time::{Duration, Instant};

/// Seconds before each new question. After the last one only another song brings a new one.
const WAITS: [u64; 6] = [5, 15, 30, 60, 120, 300];

#[derive(Default)]
pub struct Unanswered {
    song: String,
    times: usize,
    last: Option<Instant>,
}

impl Unanswered {
    pub fn note(&mut self, song: &str) {
        if !self.about(song) {
            self.times = 0;
            self.song = song.into()
        }
        self.times += 1;
        self.last = Some(Instant::now())
    }

    /// Whether the last question about this song had no answer.
    pub fn about(&self, song: &str) -> bool {
        self.last.is_some() && self.song == song
    }

    /// Whether it is time to ask about this song.
    pub fn may_ask(&self, song: &str) -> bool {
        let Some(last) = self.last.filter(|_| self.about(song)) else {
            return true;
        };
        let wait = WAITS.get(self.times - 1);
        wait.is_some_and(|wait| last.elapsed() >= Duration::from_secs(*wait))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_question_is_asked_again_later() {
        let mut q = Unanswered::default();
        assert!(q.may_ask("a"));
        q.note("a");
        assert!(q.about("a") && !q.may_ask("a") && q.may_ask("b"));
        q.last = Instant::now().checked_sub(Duration::from_secs(400));
        assert!(q.may_ask("a"));
        for _ in 0..WAITS.len() {
            q.note("a")
        }
        q.last = Instant::now().checked_sub(Duration::from_secs(400));
        assert!(!q.may_ask("a"), "it was asked often enough");
        q.note("b");
        assert_eq!(q.times, 1);
    }
}
