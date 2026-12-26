use super::*;
use rune_kit::{ColorInputState, Hsv};

pub const FILE: &str = "accent.json";

#[derive(Default)]
pub struct Accent {
    pub rgb: Option<[u8; 3]>,
    pub open: bool,
    pub widget: Option<(usize, usize, bool)>,
    pub threshold: bool,
    pub draft: Option<Hsv>,
    pub inputs: Option<ColorInputState>,
}

impl Accent {
    pub fn load(profile: u64) -> Self {
        let mut a = Self::default();
        if profiles::stored() {
            a.rgb = profiles::json::<Option<_>>(profile, FILE).flatten();
        }
        a
    }

    pub fn persist(&self, profile: u64) -> bool {
        !profiles::stored()
            || profiles::write(profile, FILE, &serde_json::to_vec(&self.rgb).unwrap()).is_ok()
    }

    pub fn color(&self) -> Option<Color> {
        self.rgb.map(|rgb| Hsv::from_srgb8(rgb).to_color())
    }
}
