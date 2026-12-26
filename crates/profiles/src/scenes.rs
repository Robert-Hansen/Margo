//! What happens by itself when a game starts or a call begins: another screen, another
//! volume, a dark display and the lights at home.
use super::*;

pub const FILE: &str = "scenes.json";

#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Scene {
    pub on: bool,
    pub screen: Option<usize>,
    pub volume: Option<u8>,
    pub dim: bool,
    pub lights: Option<u8>,
    pub back: bool,
}

impl Default for Scene {
    fn default() -> Self {
        Self {
            on: false,
            screen: None,
            volume: None,
            dim: false,
            lights: None,
            back: true,
        }
    }
}

/// How things were before anything changed them.
#[derive(Default)]
pub struct Before {
    pub page: Option<(u64, usize)>,
    pub volume: Option<(String, f32)>,
    pub lit: bool,
}

/// What the events of now want, each thing from the highest one that has a wish for it. The
/// second part of each says whether to put it back afterwards.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Wish {
    pub screen: Option<(usize, bool)>,
    pub volume: Option<(u8, bool)>,
    pub lights: Option<(u8, bool)>,
    pub dim: bool,
}

#[derive(Default)]
pub struct State {
    pub scenes: [Scene; 2],
    /// Which of them last right now, and for how many seconds each has been different.
    pub active: [bool; 2],
    pub changing: [u8; 2],
    pub wish: Wish,
    pub before: Before,
    /// The one whose settings are open, and how high they are.
    pub open: Option<usize>,
    pub height: f32,
}

impl State {
    pub fn load() -> Self {
        let scenes = profiles::stored()
            .then(|| profiles::json(0, FILE))
            .flatten()
            .unwrap_or_default();
        Self {
            scenes,
            ..Default::default()
        }
    }

    pub fn wants_games(&self) -> bool {
        self.scenes[0].on
    }

    pub fn wants_calls(&self) -> bool {
        self.scenes[1].on
    }
}
