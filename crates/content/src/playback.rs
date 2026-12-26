pub use margo_services_playback::playback::*;

use super::*;
use rune::{Player, PlayerState, SurfaceFit};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

/// How a video was cut and placed, for a file.
pub fn settings_data(v: &State) -> serde_json::Value {
    serde_json::json!([v.start, v.end, v.repeat, v.offset, v.controls])
}

/// How a video was cut and placed when it was last saved.
pub fn remembered(path: &Path, id: u64, profile: u64) -> State {
    let mut state = State::default();
    if let Ok(bytes) =
        fs::read(profiles::file(profile, &format!("playback-{id}.json"))).or_else(|e| {
            if id < 1000 {
                fs::read(profiles::file(profile, "playback.json"))
            } else {
                Err(e)
            }
        })
        && let Ok((p, a, b, r, o)) = serde_json::from_slice::<Saved>(&bytes)
        && p == path
    {
        state.start = a.max(0.);
        state.end = b;
        state.repeat = r;
        state.offset = o.map(|v| v.clamp(0., 1.));
    }
    if let Ok(bytes) = fs::read(profiles::file(profile, &format!("playback-{id}.json")))
        && let Ok((p, a, b, r, o, controls)) =
            serde_json::from_slice::<(PathBuf, f64, Option<f64>, bool, [f32; 2], u8)>(&bytes)
        && p == path
    {
        state.start = a.max(0.);
        state.end = b;
        state.repeat = r;
        state.offset = o.map(|x| x.clamp(0., 1.));
        state.controls = controls.min(2);
    }
    state
}

/// Saves how a video from a file is cut and placed, before it plays.
pub fn remember(path: &Path, id: u64, profile: u64, data: &serde_json::Value) {
    type Cut = (f64, Option<f64>, bool, [f32; 2], u8);

    if !profiles::stored() || !crate::extras::is_movie(path) {
        return;
    }
    if let Ok((start, end, repeat, offset, controls)) = serde_json::from_value::<Cut>(data.clone())
    {
        let offset = offset.map(|t| t.clamp(0., 1.));
        let data = serde_json::json!([path, start.max(0.), end, repeat, offset, controls.min(2)]);
        let _ = profiles::write(
            profile,
            &format!("playback-{id}.json"),
            data.to_string().as_bytes(),
        );
    }
}

#[derive(Clone)]
pub struct Clip {
    pub profile: u64,
    pub id: u64,
    pub player: Player,
    pub mirror: rune::NativeSurface,
    pub mirrored: Arc<std::sync::atomic::AtomicU64>,
    pub path: PathBuf,
    pub state: Arc<Mutex<State>>,
    pub seen: Arc<Mutex<Seen>>,
}

impl Clip {
    pub fn open(path: &Path, id: u64, profile: u64) -> Self {
        let state = remembered(path, id, profile);
        let player = Player::video_only(path);
        player.set_looping(false);
        player.set_muted(true);
        if state.start > 0. {
            player.seek(state.start)
        }
        player.play();
        Self {
            profile,
            id,
            player,
            mirror: rune::NativeSurface::new(),
            mirrored: Default::default(),
            path: path.to_owned(),
            state: Arc::new(Mutex::new(state)),
            seen: Arc::new(Mutex::new(Seen {
                at: Instant::now(),
                resting: false,
            })),
        }
    }

    pub fn independent_copy(&self, id: u64) -> Self {
        let copy = Self::open(&self.path, id, self.profile);
        let mut state = self.snapshot();
        state.ended = false;
        *copy.state.lock().unwrap() = state;
        copy.player.seek(state.start);
        copy.save();
        copy
    }

    pub fn snapshot(&self) -> State {
        *self.state.lock().unwrap()
    }

    pub fn save(&self) {
        let v = self.snapshot();
        if !cfg!(any(test, feature = "testing"))
            && let Ok(bytes) =
                serde_json::to_vec(&(&self.path, v.start, v.end, v.repeat, v.offset, v.controls))
        {
            let _ = profiles::write(self.profile, &format!("playback-{}.json", self.id), &bytes);
        }
    }

    pub fn show(&self) {
        let mut seen = self.seen.lock().unwrap();
        seen.at = Instant::now();
        if std::mem::take(&mut seen.resting) {
            self.player.play()
        }
    }

    /// Hands the newest picture to the preview, which then draws itself and nothing around it.
    pub fn reflect(&self) {
        use std::sync::atomic::Ordering;

        let source = self.player.surface();
        let revision = source.revision();
        if revision != self.mirrored.load(Ordering::Relaxed)
            && let Some(frame) = source.latest_video_frame()
        {
            self.mirror.push_video_frame(&frame);
            self.mirrored.store(revision, Ordering::Relaxed);
        }
    }

    pub fn rest(&self) {
        let mut seen = self.seen.lock().unwrap();
        if seen.at.elapsed() > UNSEEN && self.player.is_playing() {
            seen.resting = true;
            self.player.pause()
        }
    }

    pub fn active(&self) -> bool {
        !self.snapshot().ended
            && matches!(
                self.player.state(),
                PlayerState::Playing | PlayerState::Loading | PlayerState::Ended
            )
    }

    pub fn duration(&self) -> f64 {
        self.player
            .duration()
            .filter(|t| t.is_finite() && *t > 0.)
            .unwrap_or(0.)
    }

    pub fn tick(&self) {
        self.rest();
        let state = self.snapshot();
        let total = self.duration();
        let looping = state.repeat && state.start == 0. && state.end.is_none();
        if self.player.looping() != looping {
            self.player.set_looping(looping);
        }
        if state.ended || total == 0. || self.player.is_seeking() {
            return;
        }
        let (start, end) = state.range(total);
        if matches!(self.player.state(), PlayerState::Ended)
            || self.player.is_playing() && self.player.time() >= end
        {
            if state.repeat {
                self.player.seek(start);
                self.player.play()
            } else {
                self.player.pause();
                self.state.lock().unwrap().ended = true;
            }
        }
    }

    pub fn toggle(&self) {
        self.seen.lock().unwrap().resting = false;
        if !self.snapshot().ended && self.player.is_playing() {
            self.player.pause();
            return;
        }
        self.state.lock().unwrap().revealed = Some(Instant::now());
        let state = self.snapshot();
        let (a, b) = state.range(self.duration());
        if state.ended
            || self.player.time() < a
            || self.player.time() >= b
            || matches!(self.player.state(), PlayerState::Ended)
        {
            self.player.seek(a)
        }
        self.state.lock().unwrap().ended = false;
        self.player.play()
    }

    pub fn seek(&self, f: f32, fast: bool) {
        let t = self.duration() * f.clamp(0., 1.) as f64;
        {
            let mut s = self.state.lock().unwrap();
            s.ended = false;
            s.revealed = Some(Instant::now());
        }
        if fast {
            self.player.seek_fast(t)
        } else {
            self.player.seek(t)
        }
    }

    pub fn mark(&self, which: usize) {
        let t = self.player.time();
        let total = self.duration();
        let mut state = self.state.lock().unwrap();
        let (a, b) = state.range(total);
        match which {
            0 if t + 0.1 < b => state.start = t,
            1 if t > a + 0.1 => state.end = Some(t),
            2 => {
                state.start = 0.;
                state.end = None
            }
            _ => return,
        }
        state.ended = false;
        drop(state);
        self.save()
    }

    pub fn overflow(&self, w: f32, h: f32) -> [f32; 2] {
        let Some((x, y)) = self.player.natural_size() else {
            return [0.; 2];
        };
        if x == 0 || y == 0 {
            return [0.; 2];
        }
        let scale = (w / x as f32).max(h / y as f32);
        [
            (scale * x as f32 - w).max(0.),
            (scale * y as f32 - h).max(0.),
        ]
    }

    /// With `mirror` it is a copy, see `borrows`.
    pub fn surface(&self, mirror: bool, base: El, w: f32, h: f32, fill: bool, u: f32) -> El {
        self.show();
        let render = |el: El, fit| {
            if !mirror {
                return el.video(&self.player, fit);
            }
            self.reflect();
            el.native_surface(&self.mirror, fit)
        };
        if !fill {
            return render(base, SurfaceFit::Fit);
        }
        let [x, y] = self.overflow(w, h);
        let [a, b] = self.snapshot().offset;
        base.clip_rounded(16. * u).child(render(
            el().absolute(-a * x, -b * y).size(w + x, h + y),
            SurfaceFit::Fill,
        ))
    }

    pub fn pan(&self, d: &mut rune::Drag, w: f32, h: f32) {
        let range = self.overflow(w, h);
        let mut state = self.state.lock().unwrap();
        if matches!(d.phase, rune::Phase::Down) {
            d.data_xy = state.offset
        }
        let delta = [d.dx, d.dy];
        for i in 0..2 {
            if range[i] > 0.5 {
                state.offset[i] = if d.cancelled || d.escaped {
                    d.data_xy[i]
                } else {
                    (d.data_xy[i] - delta[i] / range[i]).clamp(0., 1.)
                }
            }
        }
        drop(state);
        if matches!(d.phase, rune::Phase::Up) {
            self.save()
        }
    }

    pub fn center(&self) {
        self.state.lock().unwrap().offset = [0.5; 2];
        self.save()
    }
}
