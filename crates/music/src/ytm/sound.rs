//! What happens between songs and to their sound: the equalizer, crossfade, the next
//! song in line and the sleep timer.
use super::*;

pub type Levels = [i8; 10];
/// Sounds to start from, in dB for each band.
pub const PRESETS: [(&str, Levels); 9] = [
    (id!("music-eq-flat"), [0; 10]),
    (id!("music-eq-bass"), [6, 6, 5, 3, 1, 0, 0, 0, 0, 0]),
    (
        id!("music-eq-less-bass"),
        [-8, -6, -4, -2, 0, 0, 0, 0, 0, 0],
    ),
    (id!("music-eq-treble"), [0, 0, 0, 0, 0, 1, 2, 4, 5, 6]),
    (id!("music-eq-voices"), [-4, -3, -1, 1, 3, 4, 4, 2, 0, -1]),
    (id!("music-eq-rock"), [4, 3, 2, 0, -1, -1, 1, 2, 3, 4]),
    (id!("music-eq-electronic"), [5, 5, 3, 0, -2, 1, 0, 2, 4, 5]),
    (id!("music-eq-acoustic"), [3, 3, 2, 1, 1, 1, 2, 3, 2, 1]),
    (id!("music-eq-small"), [-6, -2, 3, 4, 2, 0, 1, 2, 3, 2]),
];

/// When the music should stop.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sleep {
    At(Instant),
    AfterSong,
}

pub const SLEEP: [(&str, u64); 7] = [
    (id!("common-off"), 0),
    (id!("common-minutes", 15), 15),
    (id!("common-minutes", 30), 30),
    (id!("common-minutes", 45), 45),
    (id!("common-hours", 1), 60),
    (id!("common-hours", 2), 120),
    (id!("music-sleep-song"), 0),
];
/// Seconds the music takes to become silent.
pub const HUSH: f32 = 12.;
/// The part of the volume that goes away while someone talks in a call.
pub const TALK: f32 = 0.7;
/// The next song is loaded this long before it is needed.
pub const AHEAD: u64 = 15_000;

impl State {
    pub fn preset(&self) -> Option<usize> {
        PRESETS.iter().position(|p| p.1 == self.prefs.eq)
    }

    pub fn set_sleep(&mut self, choice: usize) {
        let minutes = SLEEP.get(choice).map_or(0, |s| s.1);
        self.sleep = match minutes {
            0 if choice + 1 == SLEEP.len() => Some(Sleep::AfterSong),
            0 => None,
            n => Some(Sleep::At(
                Instant::now() + std::time::Duration::from_secs(n * 60),
            )),
        };
        self.sleep_choice = choice;
        self.duck(1.);
        self.line_up()
    }

    pub fn sleep_label(&self) -> Option<String> {
        Some(match self.sleep? {
            Sleep::AfterSong => t!("music-song").into(),
            Sleep::At(end) => {
                let left = end.saturating_duration_since(Instant::now()).as_secs();
                if left < 60 {
                    t!("common-seconds-short", count = left)
                } else {
                    t!("common-minutes-short", count = left.div_ceil(60))
                }
            }
        })
    }

    pub fn duck(&mut self, level: f32) {
        self.dozed = 1. - level;
        self.mix()
    }

    /// Lower the music while someone talks: quickly down, gently back up.
    pub fn hush(&mut self, on: bool) {
        let now = Instant::now();
        let passed = self
            .hush_step
            .replace(now)
            .map_or(0., |at| now.duration_since(at).as_secs_f32());
        let on = on && matches!(self.playback, Playback::Playing | Playback::Loading);
        let goal = if on { TALK } else { 0. };
        if self.hushed == goal {
            return;
        }
        let step = TALK * passed / if on { 0.2 } else { 0.9 };
        self.hushed = if on {
            (self.hushed + step).min(goal)
        } else {
            (self.hushed - step).max(goal)
        };
        self.mix()
    }

    pub fn mix(&mut self) {
        let level = (1. - self.dozed) * (1. - self.hushed);
        if (self.ducked.unwrap_or(1.) - level).abs() > 0.015 || level == 1. && self.ducked.is_some()
        {
            self.ducked = (level < 1.).then_some(level);
            self.send(json!({"op":"duck","value":level}))
        }
    }

    /// Lower the volume near the end of the sleep timer, then pause.
    pub fn doze(&mut self) {
        let Some(Sleep::At(end)) = self.sleep else {
            return;
        };
        let left = end.saturating_duration_since(Instant::now()).as_secs_f32();
        if left > 0. {
            if left < HUSH {
                self.duck((left / HUSH).powi(2))
            }
            return;
        }
        self.sleep = None;
        if matches!(self.playback, Playback::Playing | Playback::Loading) {
            self.playback = Playback::Paused;
            self.anchor = None;
            self.send(json!({"op":"pause"}));
            self.rating_note = Some((Instant::now(), t!("music-sleep-ended")))
        }
        self.duck(1.)
    }

    /// Whether the volume is being lowered right now, or soon will be.
    pub fn dozing(&self) -> bool {
        self.hushed > 0.
            || matches!(self.sleep, Some(Sleep::At(end))
            if end.saturating_duration_since(Instant::now()).as_secs_f32() < HUSH + 1.)
    }

    /// The song that follows on its own, if that is already certain.
    pub fn upcoming(&self) -> Option<usize> {
        if self.sleep == Some(Sleep::AfterSong) {
            return None;
        }
        if self.repeat == Repeat::One {
            return Some(self.index);
        }
        if !self.prefs.advance && self.repeat != Repeat::All {
            return None;
        }
        let playable = |i: &usize| !self.hidden(&self.queue[*i]);
        let later = (self.index + 1..self.queue.len()).find(playable);
        later.or_else(|| {
            // Shuffle picks a new order for the next round.
            (self.repeat == Repeat::All && !self.shuffle)
                .then(|| (0..self.queue.len()).find(playable))
                .flatten()
        })
    }

    /// Whether this song ends soon enough to get the next one ready.
    pub fn ending(&self) -> bool {
        let fade = u64::from(self.prefs.fade) * 1000;
        self.playback == Playback::Playing
            && self
                .now()
                .is_some_and(|t| t.len > 0 && self.ms + fade + AHEAD >= t.len * 1000)
    }

    /// Tell the engine which song comes next, and again whenever that changes.
    pub fn line_up(&mut self) {
        let same_song = self.lined_up.as_ref().is_some_and(|l| l.0 == self.g);
        if local_audio() || !(self.ending() || same_song) {
            return;
        }
        let next = self.upcoming().map(|i| self.queue[i].id.clone());
        let want = (self.g, next, self.prefs.fade);
        if self.lined_up.as_ref() != Some(&want) {
            self.send(json!({"op":"prepare","id":want.1,"fade":u64::from(want.2) * 1000}));
            self.lined_up = Some(want)
        }
    }

    /// Drag the player bar up to open Now Playing, or down to close it. The screen
    /// follows the finger.
    pub fn pull(&mut self, d: &mut rune::Drag, reach: f32) {
        if d.cancelled || d.escaped {
            self.let_go(false);
            return;
        }
        let slop = reach * 0.03;
        d.data = d.data.max(d.dx.hypot(d.dy));
        if d.data_xy[0] == 0. && d.data > slop {
            let upright = d.dy.abs() > 1.2 * d.dx.abs();
            d.data_xy = [if upright { 1. } else { -1. }, self.progress()]
        }
        if d.data_xy[0] != 1. {
            return;
        }
        let f = (d.data_xy[1] - d.dy / reach).clamp(0., 1.);
        self.pulled = Some(f);
        if d.phase == rune::Phase::Up {
            let flick = -d.velocity[1] / reach;
            let open = if flick.abs() > 0.6 {
                flick > 0.
            } else {
                // The bar is close to the bottom edge, so there is little room to pull down.
                f > if self.expanded { 0.9 } else { 0.15 }
            };
            self.let_go(open != self.expanded)
        }
    }

    pub fn let_go(&mut self, change: bool) {
        let Some(f) = self.pulled.take() else { return };
        if change {
            self.expand()
        }
        self.transition = Some((Instant::now(), f))
    }
}
