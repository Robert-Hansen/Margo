//! A 10-band graphic equalizer. Each band is a peaking filter with the coefficients
//! from the public Audio EQ Cookbook by Robert Bristow-Johnson.
use std::f32::consts::PI;

pub const BANDS: [f32; 10] = [
    31., 62., 125., 250., 500., 1000., 2000., 4000., 8000., 16000.,
];
/// Bands are an octave apart, so each filter is about an octave wide.
const WIDTH: f32 = 1.41;
/// Most a band can be raised or lowered, in dB.
pub const RANGE: i8 = 12;
pub type Levels = [i8; BANDS.len()];

#[derive(Clone, Copy)]
struct Filter {
    b: [f32; 3],
    a: [f32; 2],
}

impl Filter {
    fn peak(freq: f32, db: f32, rate: f32) -> Self {
        let turn = 2. * PI * freq / rate;
        let (sin, cos) = turn.sin_cos();
        let alpha = sin / (2. * WIDTH);
        let amp = 10f32.powf(db / 40.);
        let all = 1. + alpha / amp;
        Self {
            b: [
                (1. + alpha * amp) / all,
                -2. * cos / all,
                (1. - alpha * amp) / all,
            ],
            a: [-2. * cos / all, (1. - alpha / amp) / all],
        }
    }
}

#[derive(Default)]
pub struct Equalizer {
    filters: Vec<Filter>,
    /// Two past values for every filter of every channel.
    past: Vec<[f32; 2]>,
    /// Room for raised bands, so loud songs stay clear.
    room: f32,
}

impl Equalizer {
    pub fn new(levels: &Levels, rate: u32, channels: usize) -> Self {
        let rate = rate as f32;
        let filters: Vec<_> = BANDS
            .iter()
            .zip(levels)
            .filter(|(freq, level)| **level != 0 && **freq < rate * 0.45)
            .map(|(freq, level)| {
                Filter::peak(*freq, f32::from((*level).clamp(-RANGE, RANGE)), rate)
            })
            .collect();
        let top = levels.iter().copied().max().unwrap_or(0).clamp(0, RANGE);
        Self {
            past: vec![[0.; 2]; filters.len() * channels],
            filters,
            room: 10f32.powf(-f32::from(top) * 0.5 / 20.),
        }
    }

    pub fn is_flat(&self) -> bool {
        self.filters.is_empty()
    }

    pub fn apply(&mut self, channel: usize, x: f32) -> f32 {
        let n = self.filters.len();
        let past = &mut self.past[channel * n..(channel + 1) * n];
        let mut x = x * self.room;
        for (f, z) in self.filters.iter().zip(past) {
            let y = f.b[0] * x + z[0];
            z[0] = f.b[1] * x - f.a[0] * y + z[1];
            z[1] = f.b[2] * x - f.a[1] * y;
            x = y;
        }
        x
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How much louder a tone gets, in dB, without the room.
    fn change(levels: Levels, freq: f32) -> f32 {
        let mut eq = Equalizer::new(&levels, 44100, 2);
        let peak = (0..44100)
            .map(|n| {
                let x = 0.1 * (2. * PI * freq * n as f32 / 44100.).sin();
                let y = eq.apply(1, x);
                if n > 22050 { y.abs() } else { 0. }
            })
            .fold(0., f32::max);
        20. * (peak / 0.1 / eq.room).log10()
    }

    #[test]
    fn a_band_changes_its_own_range() {
        let mut up = [0; 10];
        up[5] = 9;
        assert!((change(up, 1000.) - 9.).abs() < 0.3);
        assert!(change(up, 62.).abs() < 0.3);
        assert!(change(up, 12000.).abs() < 0.5);
        up[5] = -9;
        assert!((change(up, 1000.) + 9.).abs() < 0.3);
        assert!(Equalizer::new(&[0; 10], 44100, 2).is_flat());
    }

    #[test]
    fn extreme_levels_stay_stable() {
        for (levels, rate) in [([12; 10], 48000), ([-12; 10], 8000), ([12; 10], 22050)] {
            let mut eq = Equalizer::new(&levels, rate, 1);
            let end = (0..rate * 2).fold(0f32, |_, n| eq.apply(0, if n < 100 { 1. } else { 0. }));
            assert!(end.is_finite() && end.abs() < 1e-3, "{end}");
        }
    }
}
