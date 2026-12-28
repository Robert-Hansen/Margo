//! Comfort on the touch display: dimming while nobody is around, and the dots that show
//! which screen is open.
pub use margo_savers::Saver;

use super::*;

/// How long a try on the display lasts.
pub const TRY: Duration = Duration::from_secs(30);
pub const FILE: &str = "strip.json";
/// How far below its place the row of dots waits.
pub const HIDE: f32 = 140.;

#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Strip {
    pub minutes: u16,
    pub clock: bool,
    /// Takes the place of the clock.
    pub saver: Option<Saver>,
    /// On which side the card for what needs somebody is.
    pub left: bool,
    /// Coding agents may ask there while their widget is not in view.
    pub agents: bool,
    #[serde(skip)]
    pub dim: bool,
    /// A scene wants the display dark.
    #[serde(skip)]
    pub forced: bool,
    /// Since when somebody tries it from Preferences.
    #[serde(skip)]
    pub trying: Option<Instant>,
}

impl Default for Strip {
    fn default() -> Self {
        Self {
            minutes: 10,
            clock: true,
            saver: None,
            left: false,
            agents: true,
            dim: false,
            forced: false,
            trying: None,
        }
    }
}

impl Strip {
    pub fn load() -> Self {
        if !profiles::stored() {
            return Self::default();
        }
        profiles::json(0, FILE).unwrap_or_default()
    }

    pub fn due(&self, idle: Duration) -> bool {
        self.minutes > 0 && idle.as_secs() >= u64::from(self.minutes) * 60
    }

    /// Someone wants to see it now.
    pub fn tried(&self) -> bool {
        self.trying.is_some_and(|since| since.elapsed() < TRY)
    }

    /// Nothing of the widgets shows.
    pub fn still(&self) -> bool {
        self.dim && (self.clock || self.saver.is_some())
    }
}

/// The panel that is pulled down from the top edge of the display.
pub struct Quick {
    pub open: bool,
    /// How far it is from its place.
    pub place: rune::Live<[f32; 2]>,
    /// How far the screens are scrolled.
    pub offset: f32,
    /// The name of the profile in use. Only the controller knows the list.
    pub profile: String,
}

impl Default for Quick {
    fn default() -> Self {
        Self {
            open: false,
            place: rune::Live::new([0., 0.]),
            offset: 0.,
            profile: String::new(),
        }
    }
}

/// The dots slide in when a swipe begins and leave shortly after it ends.
pub struct Dots {
    pub place: rune::Live<[f32; 2]>,
    pub until: std::cell::Cell<Option<Instant>>,
}

impl Default for Dots {
    fn default() -> Self {
        Self {
            place: rune::Live::new([0., HIDE]),
            until: Default::default(),
        }
    }
}

impl Dots {
    pub fn show(&self) {
        self.until
            .set(Some(Instant::now() + Duration::from_millis(1400)));
        self.place.set([0., 0.]);
    }

    pub fn tick(&self) {
        if self.until.get().is_some_and(|t| t <= Instant::now()) {
            self.until.set(None);
            self.place.set([0., HIDE]);
        }
    }

    #[cfg(any(test, feature = "testing"))]
    pub fn shown(&self) -> bool {
        self.until.get().is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dims_only_after_the_chosen_time() {
        let mut v = Strip::default();
        assert!(!v.due(Duration::from_secs(599)) && v.due(Duration::from_secs(600)));
        v.minutes = 0;
        assert!(!v.due(Duration::from_hours(25)));
    }

    #[test]
    fn the_file_names_the_screensaver() {
        let v = Strip {
            saver: Some(Saver::Lighthouse),
            trying: Some(Instant::now()),
            ..Strip::default()
        };
        let text = serde_json::to_string(&v).unwrap();
        assert!(text.contains("\"lighthouse\"") && !text.contains("trying"));
        let read: Strip = serde_json::from_str(&text).unwrap();
        assert_eq!((read.saver, read.trying), (v.saver, None));
        // Files from before have none.
        let old: Strip = serde_json::from_str(r#"{"minutes":5,"clock":true}"#).unwrap();
        assert_eq!((old.saver, old.minutes), (None, 5));
    }
}
