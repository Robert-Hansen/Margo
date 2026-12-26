use super::*;

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Look {
    pub centered: bool,
    pub knob: bool,
    pub flat: bool,
    pub drift: bool,
    pub dim: bool,
    pub pulse: bool,
    pub bars: bool,
    /// A large view when nobody has touched Now Playing for a while.
    pub calm: bool,
    pub brightness: u16,
    pub speed: u16,
    pub motion: u16,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            centered: true,
            knob: true,
            flat: false,
            drift: false,
            dim: true,
            pulse: false,
            bars: false,
            calm: true,
            brightness: 100,
            speed: 100,
            motion: 100,
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Content {
    pub clean: bool,
    pub dislike: bool,
    pub badges: bool,
    pub dim: bool,
    pub skip: bool,
    pub notify: bool,
    pub protect: bool,
}

impl Default for Content {
    fn default() -> Self {
        Self {
            clean: false,
            dislike: true,
            badges: true,
            dim: true,
            skip: false,
            notify: true,
            protect: false,
        }
    }
}

impl State {
    pub fn duration(&self) -> f32 {
        let speed = self.prefs.appearance.motion;
        if speed == 0 || !themes::motion::lively() {
            0.
        } else {
            31. / speed.clamp(50, 200) as f32
        }
    }

    /// Low and wide screens have more use for their width, so there only signs are shown.
    pub fn names(&self, low: bool) -> bool {
        self.named.unwrap_or(!low)
    }

    pub fn sidebar_fraction(&self, low: bool) -> f32 {
        let target = if self.names(low) { 1. } else { 0. };
        let duration = self.duration() * 0.8;
        if duration == 0. {
            return target;
        }
        self.sidebar_motion.map_or(target, |(at, start)| {
            start + (target - start) * eased(at.elapsed().as_secs_f32() / duration)
        })
    }

    pub fn toggle_sidebar(&mut self, low: bool) {
        self.sidebar_motion = Some((Instant::now(), self.sidebar_fraction(low)));
        self.named = Some(!self.names(low));
    }

    pub fn sync_spectrum(&mut self) {
        let l = &self.prefs.appearance;
        let on = self.engine.is_some()
            && self.open
            && self.expanded
            && self.playback == Playback::Playing
            && (l.bars || (!l.flat && l.pulse));
        if on != self.spectrum_on {
            self.spectrum_on = on;
            self.bands = [0.; 24];
            self.send(json!({"op":"spectrum","enabled":on}));
        }
    }

    pub fn hidden(&self, t: &Item) -> bool {
        self.prefs.content.clean && t.explicit
    }

    pub fn badge(&self, t: &Item, u: f32) -> El {
        let r = self.ratings.get(t.rating_key());
        let glyph = if r.is_some_and(|r| r.liked) {
            "heart-filled"
        } else if r.is_some_and(|r| r.disliked) {
            "dislike"
        } else {
            return el();
        };
        el().absolute(8. * u, 8. * u)
            .size(42. * u, 42. * u)
            .radius(21. * u)
            .fill(ink(0.18))
            .center()
            .child(icons::symbol(glyph, 24. * u, ink(1.)))
            .inert()
    }
}
