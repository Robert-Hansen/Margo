//! The time of day in a theme with a sky.
use super::*;

/// The time of day in Horizon, in hours. The sky passes from night through dawn to day
/// and back through dusk, so slowly that nobody sees it move.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sky {
    pub hour: f32,
    pub rise: f32,
    pub set: f32,
}

/// The phase of the moon at `time`: 0 and 1 are a new moon, a half is a full one. It is right to
/// about half a day, as the way of the moon is not quite even.
pub fn moon(time: chrono::DateTime<Local>) -> f32 {
    /// A new moon in January 2000, in seconds, and the days from one to the next.
    const NEW: i64 = 947_182_440;
    const MONTH: f64 = 29.530_588;
    let days = (time.timestamp() - NEW) as f64 / 86400.;
    (days / MONTH).rem_euclid(1.) as f32
}

impl Sky {
    /// The sun touches the sea.
    pub const DUSK: Self = Self {
        hour: 20.,
        rise: 6.,
        set: 20.,
    };
    /// The hour before sunrise and after sunset in which the night comes and goes.
    pub const NIGHTFALL: f32 = 1.;
    /// The time after sunrise and before sunset with a coloured horizon.
    pub const GLOW: f32 = 1.5;

    /// `sun` tells when it rises and sets, as the weather writes it.
    pub fn over(sun: Option<(&str, &str)>) -> Self {
        use chrono::Timelike;

        let hours = |t: chrono::NaiveTime| t.num_seconds_from_midnight() as f32 / 3600.;
        let hour = hours(clock().time());
        // The place that was set for the weather tells when the sun rises and sets.
        let read = |t: &str| {
            chrono::NaiveTime::parse_from_str(t, "%H:%M")
                .ok()
                .map(hours)
        };
        let (rise, set) = sun
            .and_then(|(rise, set)| Some((read(rise)?, read(set)?)))
            .filter(|(rise, set)| set - rise > 2.)
            .unwrap_or((Self::DUSK.rise, Self::DUSK.set));
        Self { hour, rise, set }
    }

    pub fn sun(self) -> bool {
        (self.rise..self.set).contains(&self.hour)
    }

    /// How far the sun, or the moon at night, is on its way, from 0 to 1.
    pub fn along(self) -> f32 {
        let day = self.set - self.rise;
        if self.sun() {
            (self.hour - self.rise) / day
        } else {
            (self.hour - self.set).rem_euclid(24.) / (24. - day)
        }
    }

    /// How much it is day and how much it is night. The rest is dawn or dusk.
    pub fn light(self) -> [f32; 2] {
        let ease = |t: f32| {
            let t = t.clamp(0., 1.);
            t * t * (3. - 2. * t)
        };
        if self.sun() {
            [
                ease((self.hour - self.rise).min(self.set - self.hour) / Self::GLOW),
                0.,
            ]
        } else {
            let gone = (self.hour - self.set).rem_euclid(24.);
            let left = (self.rise - self.hour).rem_euclid(24.);
            [0., ease(gone.min(left) / Self::NIGHTFALL)]
        }
    }

    /// A colour of the dusk at this time of day.
    pub fn dye(self, rgb: u32) -> Color {
        // Dusk, day and night.
        const SKY: [[u32; 3]; 11] = [
            [0x27466F, 0x1C4E88, 0x070B1E],
            [0x345580, 0x28659F, 0x0B1230],
            [0x4C6089, 0x3673A8, 0x111B42],
            [0x8A6E8C, 0x5F99C6, 0x182452],
            [0xC58A80, 0x9CC6DF, 0x203063],
            [0xF0B486, 0xCFE3E6, 0x2A3D75],
            [0xFFF0D2, 0xFFF6DC, 0xE9EEF8],
            [0xDCE6F7, 0xDCE6F7, 0xE9EEF8],
            [0x2A3D5C, 0x24506E, 0x04060F],
            [0x10233A, 0x123F63, 0x0A0E1C],
            [0xFFCF9A, 0xFFE08A, 0xB9C8FF],
        ];
        let Some([dusk, day, night]) = SKY.iter().find(|c| c[0] == rgb).map(|c| c.map(hex)) else {
            return hex(rgb);
        };
        let [bright, dark] = self.light();
        mix(mix(dusk, day, bright), night, dark)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_moon_is_full_and_new_when_it_really_was() {
        let phase = |date: &str| {
            let time = chrono::DateTime::parse_from_rfc3339(date).unwrap();
            moon(time.with_timezone(&Local))
        };
        // The new moons were eclipses of the sun.
        for new in ["2024-04-08T18:21:00Z", "2027-08-02T10:05:00Z"] {
            let away = phase(new);
            assert!(away.min(1. - away) < 0.03, "{new}: {away}");
        }
        for full in ["2025-03-14T06:55:00Z", "2026-12-24T01:28:00Z"] {
            assert!((phase(full) - 0.5).abs() < 0.03, "{full}: {}", phase(full));
        }
    }
}
