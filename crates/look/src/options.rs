//! The choices that every screen of a profile shares.
use serde::{Deserialize, Serialize};

/// Files hold these as sixteen bytes, in the order of the first versions.
#[derive(Clone, Copy, Debug, PartialEq, Hash, Serialize, Deserialize)]
#[serde(from = "[u8; 16]", into = "[u8; 16]")]
pub struct Options {
    /// Whether the first screen of a file without a grid holds a widget for each slot.
    pub slots: bool,
    /// Whether the apps of the mixer scroll. Otherwise they have pages.
    pub scroll: bool,
    /// How large the mixer draws devices and apps: small, medium or large.
    pub device_size: u8,
    pub app_size: u8,
    /// What the two sensor widgets show that have no sensors of their own.
    pub sensors: [[u8; 2]; 2],
    pub sensor_styles: [u8; 2],
    pub seconds: bool,
    /// Twelve hours instead of 24.
    pub twelve: bool,
    /// The date in numbers instead of words.
    pub numeric: bool,
    pub fahrenheit: bool,
    pub cards: u8,
    pub colors: u8,
    /// Round, compact or soft.
    pub corners: u8,
    /// Subtle, neutral or rich.
    pub tint: u8,
    /// Standard, tight or wide.
    pub gaps: u8,
    /// How dark the picture behind the widgets is, or whether the plain ground is graphite.
    pub ground: u8,
}

/// Each widget says whether it has a card.
pub const AS_SET: u8 = 0;
pub const FLAT: u8 = 1;
pub const CARD: u8 = 2;
pub const STUDIO: u8 = 3;

/// The colors of the main window.
pub const DARK: u8 = 0;
pub const LIGHT: u8 = 1;
pub const SYSTEM: u8 = 2;

/// A size in a file. Medium comes first there, because it is what the first versions had.
const SIZES: [u8; 3] = [1, 0, 2];

impl Options {
    /// Whether every choice is one that exists. Files from elsewhere are not trusted.
    pub fn valid(bytes: &[u8; 16]) -> bool {
        bytes[10] <= STUDIO && bytes[11..15].iter().all(|v| *v <= 2)
    }
}

impl From<[u8; 16]> for Options {
    fn from(b: [u8; 16]) -> Self {
        let size = |bits: u8| [1, 0, 2, 1][usize::from(bits & 3)];
        Self {
            slots: b[0] & 1 != 0,
            scroll: b[0] & 2 != 0,
            device_size: size(b[0] >> 2),
            app_size: size(b[0] >> 4),
            sensors: [[b[1], b[2]], [b[3], b[4]]],
            sensor_styles: [b[5], b[6]],
            seconds: b[7] & 1 != 0,
            twelve: b[7] & 2 != 0,
            numeric: b[8] != 0,
            fahrenheit: b[9] != 0,
            cards: b[10].min(STUDIO),
            colors: b[11].min(2),
            corners: b[12].min(2),
            tint: b[13].min(2),
            gaps: b[14].min(2),
            ground: b[15].min(2),
        }
    }
}

impl From<Options> for [u8; 16] {
    fn from(o: Options) -> Self {
        let size = |v: u8| SIZES[usize::from(v.min(2))];
        let mixer = u8::from(o.slots)
            | u8::from(o.scroll) << 1
            | size(o.device_size) << 2
            | size(o.app_size) << 4;
        let [[a, b], [c, d]] = o.sensors;
        let [e, f] = o.sensor_styles;
        [
            mixer,
            a,
            b,
            c,
            d,
            e,
            f,
            u8::from(o.seconds) | u8::from(o.twelve) << 1,
            o.numeric.into(),
            o.fahrenheit.into(),
            o.cards,
            o.colors,
            o.corners,
            o.tint,
            o.gaps,
            o.ground,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_keeps_its_bytes() {
        // Every value that Margo ever wrote, one place at a time.
        let most = [0b10_1011, 3, 3, 3, 3, 255, 255, 3, 1, 1, 3, 2, 2, 2, 2, 2];
        for (i, most) in most.into_iter().enumerate() {
            for v in 0..=most {
                let mut bytes = [0; 16];
                bytes[i] = v;
                // Three is no size.
                if i == 0 && (v >> 2 & 3 == 3 || v >> 4 & 3 == 3) {
                    continue;
                }
                assert_eq!(<[u8; 16]>::from(Options::from(bytes)), bytes, "{i}: {v}");
            }
        }
    }

    #[test]
    fn each_byte_has_its_own_meaning() {
        let o = Options::from([0b10_0110, 1, 2, 3, 0, 7, 8, 2, 1, 0, 3, 1, 2, 1, 2, 1]);
        assert!(o.scroll && !o.slots && o.twelve && !o.seconds && o.numeric && !o.fahrenheit);
        assert_eq!((o.device_size, o.app_size), (0, 2));
        assert_eq!((o.sensors, o.sensor_styles), ([[1, 2], [3, 0]], [7, 8]));
        assert_eq!((o.cards, o.colors, o.corners), (STUDIO, LIGHT, 2));
        assert_eq!((o.tint, o.gaps, o.ground), (1, 2, 1));
    }

    #[test]
    fn unknown_choices_are_noticed_and_never_kept() {
        let mut bytes = [0; 16];
        assert!(Options::valid(&bytes));
        bytes[12] = 3;
        assert!(!Options::valid(&bytes));
        assert_eq!(Options::from(bytes).corners, 2);
    }
}
