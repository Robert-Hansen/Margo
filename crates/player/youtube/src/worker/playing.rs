//! The song that plays, the one that comes next, and what Margo hears about them.
use super::*;
use crate::Ready;
use margo_player_engine::{id, language};

/// The song that comes next, loaded before it is needed.
pub struct Prepared {
    id: String,
    /// Milliseconds both songs play at once. Zero plays one after the other.
    fade: u64,
    ready: Ready,
}

/// The song that is playing or loading.
#[derive(Default)]
pub struct Current {
    id: String,
    song: Option<Arc<transport::Song>>,
    /// Counts requests for sound, so only the newest one is heard.
    pub turn: Arc<AtomicU64>,
    /// Where the sound that is still loading will start.
    pending: Option<u64>,
    paused: bool,
    failed: bool,
    /// Where a lost connection was last repaired.
    repaired: Option<u64>,
    /// The app knows that the song ended, but its last seconds still play.
    leaving: bool,
    /// How long the song fades in.
    enter: u64,
    /// When to try again after the network went away, and how often that was done.
    again: Option<Instant>,
    tries: usize,
}

/// Seconds before each new try. After the last one the song stays silent, because music that
/// starts by itself hours later would only surprise.
const WAITS: [u64; 6] = [5, 15, 30, 60, 120, 300];

impl Current {
    /// Prepare sound from `at` on without holding up the other commands.
    /// A new address is asked for when `fresh` is set or the song is not open yet.
    fn load(
        &mut self,
        svc: &api::Service,
        out: &Sender<Message>,
        at: u64,
        fresh: bool,
        info: (u64, u64),
    ) {
        let turn = self.turn.fetch_add(1, Relaxed) + 1;
        self.pending = Some(at);
        self.again = None;
        let newest = self.turn.clone();
        let (service, out, id) = (svc.clone(), out.clone(), self.id.clone());
        let song = self.song.clone().filter(|_| !fresh);
        let (epoch, g) = info;
        svc.rt.spawn_blocking(move || {
            if newest.load(Relaxed) != turn {
                return;
            }
            let first = song.is_none();
            let (mut at, mut result) = (at, Err(transport::LOST));
            // An address stops working after some hours. The second try asks for a new one.
            for old in [song, None] {
                let reused = old.is_some();
                result = match old {
                    Some(song) => Ok(song),
                    None => service
                        .media(&id, |duration| {
                            let _ =
                                out.send(Message::Event(epoch, json!({"g":g,"duration":duration})));
                        })
                        .map(Arc::new),
                }
                .and_then(|song| {
                    if let Some(length) = song.length.filter(|n| at >= *n) {
                        at = if first { 0 } else { length.saturating_sub(500) };
                    }
                    let audio = song.decode(at)?;
                    Ok((song, audio))
                });
                if result.is_ok() || !reused || newest.load(Relaxed) != turn {
                    break;
                }
            }
            let _ = out.send(Message::Media(turn, at, first, result));
        });
    }
}

impl Current {
    /// Leave the song. Sound that is still loading for it will be ignored.
    fn forget(&mut self) {
        self.turn.fetch_add(1, Relaxed);
        self.song = None;
        self.pending = None;
        self.paused = false;
        self.failed = false;
        self.repaired = None;
        self.leaving = false;
        self.enter = 0;
        self.again = None;
        self.tries = 0;
    }

    /// Whether the song is tried again later. Not what the person paused, nor what was refused.
    fn wait_for_network(&mut self, reason: &str) -> bool {
        self.again = None;
        if self.paused || !transport::is_away(reason) {
            return false;
        }
        if let Some(wait) = WAITS.get(self.tries) {
            self.tries += 1;
            self.again = Some(Instant::now() + Duration::from_secs(*wait));
        }
        self.again.is_some()
    }

    /// How long nothing happens while no sound plays.
    pub fn rest(&self) -> Duration {
        let most = Duration::from_secs(60);
        self.again.map_or(most, |at| {
            at.saturating_duration_since(Instant::now()).min(most)
        })
    }
}

/// What a song that is loaded has come to.
#[derive(Debug, PartialEq)]
enum Step {
    /// It goes on.
    On,
    /// Its last seconds begin, and the next song may start beside them.
    Leave,
    /// Its last seconds still play, or are over. Margo knows about the end already.
    Leaving,
    Left,
    /// It has no more sound.
    Over,
}

/// `fade` is how long the next song plays beside this one, and zero when it does not.
fn step(leaving: bool, over: bool, playing: bool, ms: u64, fade: u64, length: u64) -> Step {
    match (leaving, over) {
        (true, true) => Step::Left,
        (true, false) => Step::Leaving,
        (false, true) => Step::Over,
        _ if playing && fade > 0 && length > fade * 3 && ms + fade >= length => Step::Leave,
        _ => Step::On,
    }
}

impl Worker {
    fn load(&mut self, at: u64, fresh: bool) {
        let info = (self.access.epoch, self.generation);
        self.current.load(&self.svc, &self.queue, at, fresh, info)
    }

    pub fn stop(&mut self) {
        self.player.stop();
        self.current.forget();
        self.generation += 1;
    }

    /// The sound arrived. An answer to an older request is ignored.
    pub fn media(
        &mut self,
        turn: u64,
        at: u64,
        first: bool,
        result: api::Result<Ready>,
    ) -> io::Result<()> {
        if self.current.turn.load(Relaxed) != turn {
            return Ok(());
        }
        let generation = self.generation;
        let started = result.and_then(|(song, audio)| {
            let loudness = song.loudness;
            let length = song.length;
            self.current.song = Some(song);
            let enter = std::mem::take(&mut self.current.enter);
            self.player
                .play(audio, at, loudness, self.current.paused, enter)
                .map(|()| length)
                .map_err(|_| id!("player-no-speakers"))
        });
        match started {
            Ok(length) => {
                self.current.pending = None;
                self.resume.position(at);
                if first && let Some(ms) = length {
                    self.tell(json!({"g":generation,"duration":ms.div_ceil(1000)}))?;
                }
                let failed = std::mem::take(&mut self.current.failed);
                if (failed || first) && !self.current.paused {
                    self.tell(json!({"g":generation,"state":"playing"}))?;
                }
            }
            // The position is kept, so playback continues when a device returns.
            Err(reason) => {
                self.current.failed = true;
                let again = self.current.wait_for_network(reason);
                self.tell(
                    json!({"g":generation,"state":"failed","reason":language::text(reason),"broken":transport::is_broken(reason),"again":again}),
                )?;
            }
        }
        Ok(())
    }

    /// Load the next song while this one still plays.
    pub fn prepare(&mut self, m: &Value) {
        let id = m["id"].as_str().unwrap_or_default().to_owned();
        let fade = m["fade"].as_u64().unwrap_or(0).min(15_000);
        self.next += 1;
        if let Some(song) = self.prepared.as_mut().filter(|p| p.id == id) {
            song.fade = fade;
            return;
        }
        self.prepared = None;
        if id.is_empty() {
            return;
        }
        let (n, output, service) = (self.next, self.queue.clone(), self.svc.clone());
        // If this fails, playing the song tries again and says why.
        self.svc.rt.spawn_blocking(move || {
            let ready = service.media(&id, |_| ()).and_then(|song| {
                let audio = song.decode(0)?;
                Ok((Arc::new(song), audio))
            });
            if let Ok(ready) = ready {
                let song = Prepared { id, fade, ready };
                let _ = output.send(Message::Prepared(n, song));
            }
        });
    }

    pub fn play(&mut self, m: Value) {
        self.generation = m["g"].as_u64().unwrap_or_default();
        let id = m["id"].as_str().unwrap_or_default();
        let at = m["at"].as_u64().unwrap_or(0);
        self.next += 1;
        let ready = self.prepared.take().filter(|p| p.id == id && at == 0);
        let fade = ready.as_ref().map_or(0, |p| p.fade);
        let length = self.current.song.as_ref().and_then(|s| s.length);
        let left = length.unwrap_or(0).saturating_sub(self.player.position());
        let fade = if self.current.leaving {
            fade.min(left)
        } else {
            0
        };
        if fade > 0 {
            self.player.fade_out(fade);
        } else {
            self.player.stop();
        }
        self.current.forget();
        self.current.id = id.into();
        if let Some(song) = ready {
            self.current.enter = fade;
            self.current.pending = Some(0);
            let turn = self.current.turn.fetch_add(1, Relaxed) + 1;
            let _ = self
                .queue
                .send(Message::Media(turn, 0, true, Ok(song.ready)));
        } else {
            self.load(at, true);
        }
        let (g, epoch) = (self.generation, self.access.epoch);
        let (output, service) = (self.queue.clone(), self.svc.clone());
        self.svc.rt.spawn_blocking(move || {
            if let Some(art) = m["art"].as_str().and_then(|url| service.art(url, 256)) {
                let _ = output.send(Message::Event(epoch, json!({"g":g,"cover":art})));
            }
        });
    }

    pub fn pause(&mut self, paused: bool) {
        self.current.paused = paused;
        if let Some(s) = self.player.current() {
            if paused { s.pause() } else { s.play() }
        }
        if paused {
            self.current.again = None;
            self.player.drop_old();
            self.resume.save();
        } else if self.current.failed {
            self.reload();
        }
    }

    /// Load the song that failed, from where it stopped.
    fn reload(&mut self) {
        if let Some(at) = self.current.pending {
            self.load(at, true)
        }
    }

    /// Another device was chosen, or the current one stopped working.
    pub fn output(&mut self) {
        let at = self.player.current().map(|_| self.player.position());
        self.player.disconnect();
        if let Some(at) = at.or(self.current.pending.filter(|_| self.current.failed))
            && self.current.song.is_some()
        {
            self.load(at, false);
        }
    }

    pub fn seek(&mut self, ms: u64) {
        self.resume.position(ms);
        if self.current.song.is_some() {
            self.player.stop();
            self.load(ms, false);
        } else if self.current.pending.is_some() {
            self.load(ms, true);
        }
    }

    /// Tell Margo how the song goes on.
    pub fn follow(&mut self) -> io::Result<()> {
        let generation = self.generation;
        if self.current.again.is_some_and(|at| at <= Instant::now()) {
            self.reload();
        }
        if let Some(bands) = self.player.bands() {
            self.tell(json!({"g":generation,"spectrum":bands}))?;
        }
        let Some(s) = self.player.current() else {
            return Ok(());
        };
        if self.tick.elapsed() < Duration::from_millis(100) && !s.is_paused() {
            return Ok(());
        }
        let (over, playing, ms) = (s.empty(), !s.is_paused(), self.player.position());
        self.tick = Instant::now();
        let fade = self.prepared.as_ref().map_or(0, |p| p.fade);
        let song = self.current.song.as_ref();
        let length = song.and_then(|s| s.length).unwrap_or(0);
        match step(self.current.leaving, over, playing, ms, fade, length) {
            Step::On => {
                self.resume.position(ms);
                self.tell(json!({"g":generation,"playing":playing,"ms":ms}))
            }
            Step::Leave => {
                self.current.leaving = true;
                self.resume.position(0);
                self.tell(json!({"g":generation,"state":"end"}))
            }
            Step::Leaving => Ok(()),
            // The next song takes over from here.
            Step::Left => {
                self.player.stop();
                self.current.forget();
                Ok(())
            }
            Step::Over => {
                self.player.stop();
                self.ended(ms)
            }
        }
    }

    /// A song that lost its connection did not end. Continue where it stopped, unless that was
    /// just tried.
    fn ended(&mut self, ms: u64) -> io::Result<()> {
        let generation = self.generation;
        match self.current.song.as_ref().and_then(|s| s.problem()) {
            Some(_) if self.current.repaired.is_none_or(|last| ms > last + 10_000) => {
                self.current.repaired = Some(ms);
                self.current.tries = 0;
                self.load(ms, true);
                Ok(())
            }
            Some(reason) => {
                self.current.failed = true;
                self.current.pending = Some(ms);
                let again = self.current.wait_for_network(&reason);
                self.tell(json!({"g":generation,"state":"failed","reason":language::text(&reason),"again":again}))
            }
            None => {
                self.current.forget();
                self.resume.position(0);
                self.resume.save();
                self.tell(json!({"g":generation,"state":"end"}))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_song_leaves_only_when_another_one_comes() {
        let at = |ms, fade| step(false, false, true, ms, fade, 60_000);
        assert_eq!(at(30_000, 5_000), Step::On);
        assert_eq!(at(55_000, 5_000), Step::Leave);
        assert_eq!(at(59_900, 0), Step::On);
        // A song that is paused near its end, or hardly longer than the fade, plays out.
        assert_eq!(step(false, false, false, 55_000, 5_000, 60_000), Step::On);
        assert_eq!(step(false, false, true, 6_000, 5_000, 10_000), Step::On);
    }

    #[test]
    fn margo_hears_about_an_end_once() {
        assert_eq!(step(false, true, true, 60_000, 0, 60_000), Step::Over);
        assert_eq!(
            step(true, false, true, 57_000, 5_000, 60_000),
            Step::Leaving
        );
        assert_eq!(step(true, true, true, 60_000, 5_000, 60_000), Step::Left);
    }
}
