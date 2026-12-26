//! Now Playing without its buttons, large enough to read from across the room. It comes
//! when nobody has touched the page for a while.
use super::*;

pub const WAIT: Duration = Duration::from_secs(60);

#[derive(Default)]
pub struct Calm {
    pub on: bool,
    /// The last touch, or when the page began to be one that can rest.
    pub since: Option<Instant>,
    pub turned: Option<(Instant, f32)>,
}

impl State {
    fn may_rest(&self) -> bool {
        self.prefs.appearance.calm
            && self.open
            && self.expanded
            && self.pulled.is_none()
            && self.seeking.is_none()
            && self.picker.is_none()
            && self.lifted.is_none()
            && self.removed.is_none()
            && matches!(self.playback, Playback::Playing | Playback::Loading)
    }

    /// Someone uses the page.
    pub fn touched(&mut self) {
        self.calm.since = Some(Instant::now());
        self.turn_calm(false)
    }

    pub fn settle_down(&mut self) {
        if !self.may_rest() {
            self.calm.since = None;
            self.turn_calm(false)
        } else if self.calm.since.get_or_insert_with(Instant::now).elapsed() >= WAIT {
            self.turn_calm(true)
        }
    }

    fn turn_calm(&mut self, on: bool) {
        if self.calm.on != on {
            let shown = self.calm();
            if shown >= 1. {
                // The list was gone, and starts at its top again.
                self.queue_at.1 = 0.
            }
            self.calm.turned = Some((Instant::now(), shown));
            self.calm.on = on
        }
    }

    /// Slower than what answers a touch, as nobody waits for it.
    fn calm_time(&self) -> f32 {
        self.duration() * if self.calm.on { 2.5 } else { 1. }
    }

    pub fn turning_calm(&self) -> bool {
        self.calm
            .turned
            .is_some_and(|(at, _)| at.elapsed().as_secs_f32() < self.calm_time() + 0.04)
    }

    /// How much of the large view is there, from 0 to 1.
    pub fn calm(&self) -> f32 {
        let target = if self.calm.on { 1. } else { 0. };
        let time = self.calm_time();
        if time == 0. {
            return target;
        }
        self.calm.turned.map_or(target, |(at, from)| {
            from + (target - from) * eased(at.elapsed().as_secs_f32() / time)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn watched() -> State {
        State {
            open: true,
            expanded: true,
            playback: Playback::Playing,
            ..Default::default()
        }
    }

    fn wait(m: &mut State) {
        m.calm.since = Instant::now().checked_sub(WAIT);
        m.settle_down()
    }

    #[test]
    fn it_rests_after_a_while_and_wakes_at_a_touch() {
        let mut m = watched();
        m.settle_down();
        assert!(!m.calm.on && m.calm.since.is_some());
        wait(&mut m);
        assert!(m.calm.on);
        m.touched();
        m.settle_down();
        assert!(!m.calm.on);
        wait(&mut m);
        // Between two songs it stays, but a pause needs the buttons.
        m.playback = Playback::Loading;
        m.settle_down();
        assert!(m.calm.on);
        m.playback = Playback::Paused;
        m.settle_down();
        assert!(!m.calm.on && m.calm.since.is_none());
    }

    #[test]
    fn it_never_covers_what_someone_does() {
        for change in [
            |m: &mut State| m.expanded = false,
            |m: &mut State| m.picker = Some(Picker::Sleep),
            |m: &mut State| m.seeking = Some(0.5),
            |m: &mut State| m.prefs.appearance.calm = false,
        ] {
            let mut m = watched();
            change(&mut m);
            wait(&mut m);
            assert!(!m.calm.on);
        }
    }
}
