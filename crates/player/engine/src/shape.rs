//! Volume levelling, the equalizer, silence skipping, fades and the spectrum tap. Everything happens in
//! one rodio source between the decoder and the output.
use crate::equalizer::{Equalizer, Levels};
use rodio::{ChannelCount, SampleRate, Source, source::SeekError};
use std::{
    collections::VecDeque,
    f32::consts::PI,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering::Relaxed},
    },
    time::Duration,
};

const WINDOW: usize = 2048;
const BLOCK: usize = 512;
/// About -62 dB. Quieter than this for [`QUIET_MS`] counts as silence.
const QUIET: f32 = 0.0008;
const QUIET_MS: u64 = 700;
/// Longest stretch dropped at once, so the output thread never waits long.
const DROP_MS: u64 = 500;

/// Settings shared by the worker and the song that is playing.
pub struct Controls {
    normalize: AtomicU8,
    skip: AtomicBool,
    spectrum: AtomicBool,
    skipped: AtomicU64,
    tap: Mutex<VecDeque<f32>>,
    levels: Mutex<Levels>,
    /// Goes up when the levels change, so songs only look then.
    tuned: AtomicU64,
}

impl Default for Controls {
    fn default() -> Self {
        Self {
            normalize: AtomicU8::new(2),
            skip: AtomicBool::new(false),
            spectrum: AtomicBool::new(false),
            skipped: AtomicU64::new(0),
            tap: Mutex::default(),
            levels: Mutex::default(),
            tuned: AtomicU64::new(0),
        }
    }
}

impl Controls {
    pub fn preferences(&self, m: &serde_json::Value) {
        self.skip.store(m["skip"] == true, Relaxed);
        let normalize = m["normalize"].as_u64().unwrap_or(2);
        self.normalize.store(normalize.min(3) as u8, Relaxed);
        let mut new = Levels::default();
        for (level, v) in new.iter_mut().zip(m["eq"].as_array().into_iter().flatten()) {
            let range = i64::from(crate::equalizer::RANGE);
            *level = v.as_i64().unwrap_or(0).clamp(-range, range) as i8;
        }
        let mut levels = self.levels.lock().unwrap();
        if *levels != new {
            *levels = new;
            self.tuned.fetch_add(1, Relaxed);
        }
    }

    pub fn set_spectrum(&self, on: bool) {
        self.spectrum.store(on, Relaxed);
        self.tap.lock().unwrap().clear();
    }

    pub fn spectrum_on(&self) -> bool {
        self.spectrum.load(Relaxed)
    }

    /// Silence left out since the last seek. The output cannot count it.
    pub fn skipped_ms(&self) -> u64 {
        self.skipped.load(Relaxed)
    }

    pub fn reset(&self) {
        self.skipped.store(0, Relaxed);
    }

    /// 24 logarithmic bands from 40 Hz to 14 kHz, each from 0 to 1.
    pub fn bands(&self, rate: u32) -> Option<Vec<f32>> {
        let mut re: Vec<f32> = {
            let tap = self.tap.lock().unwrap();
            if tap.len() < WINDOW {
                return None;
            }
            tap.iter().copied().collect()
        };
        for (i, x) in re.iter_mut().enumerate() {
            *x *= 0.5 - 0.5 * (2. * PI * i as f32 / WINDOW as f32).cos();
        }
        let mut im = vec![0.; WINDOW];
        fft(&mut re, &mut im);
        let width = rate as f32 / WINDOW as f32;
        let edge = |i: usize| 40. * 350f32.powf(i as f32 / 24.) / width;
        let bands = (0..24)
            .map(|i| {
                let from = (edge(i) as usize).clamp(1, WINDOW / 2 - 1);
                let to = (edge(i + 1).ceil() as usize).clamp(from + 1, WINDOW / 2);
                let peak = (from..to).map(|n| re[n].hypot(im[n])).fold(0., f32::max);
                // A full scale tone reaches a quarter of the window. Show the top 70 dB.
                let db = 20. * (peak / (WINDOW as f32 / 4.)).max(1e-6).log10();
                ((db + 70.) / 70.).clamp(0., 1.)
            })
            .collect();
        Some(bands)
    }
}

/// In-place radix 2 transform. Both slices have the same power of two length.
fn fft(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    let bits = n.trailing_zeros();
    for i in 0..n {
        let j = i.reverse_bits() >> (usize::BITS - bits);
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut size = 2;
    while size <= n {
        for start in (0..n).step_by(size) {
            for k in 0..size / 2 {
                let (sin, cos) = (-2. * PI * k as f32 / size as f32).sin_cos();
                let (a, b) = (start + k, start + k + size / 2);
                let (x, y) = (re[b] * cos - im[b] * sin, re[b] * sin + im[b] * cos);
                (re[b], im[b]) = (re[a] - x, im[a] - y);
                re[a] += x;
                im[a] += y;
            }
        }
        size *= 2;
    }
}

/// `loudness` is how far the song sits above YouTube's volume target in dB.
fn gain(mode: u8, loudness: Option<f64>) -> f32 {
    let level = -loudness.unwrap_or(0.).clamp(0., 20.) as f32;
    let db = match mode {
        0 => 0.,
        1 => level - 5.,
        3 => level + 5.,
        _ => level,
    };
    10f32.powf(db / 20.)
}

/// Leaves normal levels alone and bends only what would clip.
fn soften(x: f32) -> f32 {
    const KNEE: f32 = 0.9;
    let over = x.abs() - KNEE;
    if over <= 0. {
        x
    } else {
        x.signum() * (KNEE + (1. - KNEE) * (over / (1. - KNEE)).tanh())
    }
}

/// Fades one song in and out. The two halves of a crossfade keep the loudness even.
struct Fade {
    /// Frames so far, and how many the fade in takes.
    enter: (u64, u64),
    /// The same for the fade out, once it began.
    leave: Option<(u64, u64)>,
    /// Milliseconds the fade out should take. Zero while the song goes on.
    ask: Arc<AtomicU64>,
}

impl Fade {
    /// The volume of the next frame, or None when the song has faded out.
    fn step(&mut self, rate: u64) -> Option<f32> {
        if self.leave.is_none() {
            let ms = self.ask.load(Relaxed);
            if ms > 0 {
                self.leave = Some((0, (ms * rate / 1000).max(1)));
            }
        }
        let mut level = 1.;
        if self.enter.0 < self.enter.1 {
            self.enter.0 += 1;
            level = (self.enter.0 as f32 / self.enter.1 as f32 * PI / 2.).sin();
        }
        if let Some((n, all)) = &mut self.leave {
            *n += 1;
            if n > all {
                return None;
            }
            level *= (*n as f32 / *all as f32 * PI / 2.).cos();
        }
        Some(level)
    }

    fn leaving(&self) -> bool {
        self.leave.is_some()
    }
}

pub struct Shaped<S> {
    inner: S,
    controls: Arc<Controls>,
    loudness: Option<f64>,
    mode: u8,
    gain: f32,
    frame: VecDeque<f32>,
    quiet: u64,
    mono: Vec<f32>,
    fade: Fade,
    level: f32,
    eq: Equalizer,
    tuned: u64,
}

impl<S: Source<Item = f32>> Shaped<S> {
    /// `enter` is how long the song fades in, in milliseconds. A number in `leave`
    /// later fades it out and ends it.
    pub fn new(
        inner: S,
        controls: Arc<Controls>,
        loudness: Option<f64>,
        enter: u64,
        leave: Arc<AtomicU64>,
    ) -> Self {
        let mode = controls.normalize.load(Relaxed);
        controls.reset();
        let rate = inner.sample_rate();
        let tuned = controls.tuned.load(Relaxed);
        let levels = *controls.levels.lock().unwrap();
        let eq = Equalizer::new(&levels, rate, inner.channels().into());
        Self {
            inner,
            controls,
            loudness,
            mode,
            gain: gain(mode, loudness),
            frame: VecDeque::new(),
            quiet: 0,
            mono: Vec::with_capacity(BLOCK),
            fade: Fade {
                enter: (0, enter * u64::from(rate) / 1000),
                leave: None,
                ask: leave,
            },
            level: 1.,
            eq,
            tuned,
        }
    }

    /// Decode one frame. Whole frames keep the channels in order when skipping.
    fn pull(&mut self) -> bool {
        self.frame.clear();
        for _ in 0..self.inner.channels() {
            let Some(x) = self.inner.next() else { break };
            self.frame.push_back(x);
        }
        !self.frame.is_empty()
    }

    fn advance(&mut self) -> bool {
        let rate = u64::from(self.inner.sample_rate()).max(1);
        let mut dropped = 0;
        let more = loop {
            if !self.pull() {
                break false;
            }
            if self.frame.iter().any(|x| x.abs() > QUIET) {
                self.quiet = 0;
                break true;
            }
            self.quiet += 1;
            if !self.controls.skip.load(Relaxed)
                || self.quiet * 1000 < QUIET_MS * rate
                || dropped * 1000 >= DROP_MS * rate
            {
                break true;
            }
            dropped += 1;
        };
        // The next song counts its own silence once this one fades out.
        if dropped > 0 && !self.fade.leaving() {
            self.controls
                .skipped
                .fetch_add(dropped * 1000 / rate, Relaxed);
        }
        more
    }

    fn meter(&mut self) {
        self.mono
            .push(self.frame.iter().sum::<f32>() / self.frame.len() as f32);
        if self.mono.len() >= BLOCK {
            // Losing a block is fine. Waiting on the output thread is not.
            if self.controls.spectrum_on()
                && !self.fade.leaving()
                && let Ok(mut tap) = self.controls.tap.try_lock()
            {
                tap.extend(&self.mono);
                let extra = tap.len().saturating_sub(WINDOW);
                tap.drain(..extra);
            }
            self.mono.clear();
        }
    }
}

impl<S: Source<Item = f32>> Iterator for Shaped<S> {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if self.frame.is_empty() {
            if !self.advance() {
                return None;
            }
            self.level = self.fade.step(self.inner.sample_rate().into())?;
            self.meter();
            let tuned = self.controls.tuned.load(Relaxed);
            // Try again with the next frame if the levels are being changed right now.
            if tuned != self.tuned
                && let Ok(levels) = self.controls.levels.try_lock()
            {
                self.tuned = tuned;
                self.eq = Equalizer::new(
                    &levels,
                    self.inner.sample_rate(),
                    self.inner.channels().into(),
                );
            }
            if !self.eq.is_flat() {
                for (channel, x) in self.frame.iter_mut().enumerate() {
                    *x = self.eq.apply(channel, *x);
                }
            }
            let mode = self.controls.normalize.load(Relaxed);
            if mode != self.mode {
                self.mode = mode;
                self.gain = gain(mode, self.loudness);
            }
        }
        let x = self.frame.pop_front()? * self.gain;
        let loud = self.gain > 1. || !self.eq.is_flat();
        Some(if loud { soften(x) } else { x } * self.level)
    }
}

impl<S: Source<Item = f32>> Source for Shaped<S> {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        self.inner.channels()
    }

    fn sample_rate(&self) -> SampleRate {
        self.inner.sample_rate()
    }

    fn total_duration(&self) -> Option<Duration> {
        self.inner.total_duration()
    }

    fn try_seek(&mut self, at: Duration) -> Result<(), SeekError> {
        self.inner.try_seek(at)?;
        self.frame.clear();
        self.quiet = 0;
        self.controls.reset();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rodio::buffer::SamplesBuffer;
    use serde_json::json;

    const RATE: u32 = 48000;

    fn tone(hz: f32, level: f32, ms: u32) -> Vec<f32> {
        (0..RATE / 1000 * ms)
            .flat_map(|n| {
                let x = level * (2. * PI * hz * n as f32 / RATE as f32).cos();
                [x, x]
            })
            .collect()
    }

    fn shaped(data: Vec<f32>, c: &Arc<Controls>, loud: Option<f64>) -> Vec<f32> {
        Shaped::new(
            SamplesBuffer::new(2, RATE, data),
            c.clone(),
            loud,
            0,
            Arc::default(),
        )
        .collect()
    }

    #[test]
    fn silence_is_shortened_and_counted() {
        let c = Arc::new(Controls::default());
        let mut data = tone(440., 0.5, 200);
        data.extend(vec![0.; RATE as usize * 2 * 3]);
        data.extend(tone(440., 0.5, 200));
        let whole = data.len();
        assert_eq!(shaped(data.clone(), &c, None).len(), whole);
        c.preferences(&json!({"skip":true}));
        let out = shaped(data, &c, None);
        let removed = (whole - out.len()) as u64 * 1000 / u64::from(RATE * 2);
        assert!((2200..=2310).contains(&removed), "{removed}");
        assert!(removed.abs_diff(c.skipped_ms()) < 20);
        assert_eq!(out[out.len() - 2], out[out.len() - 1]);
    }

    #[test]
    fn levels() {
        let peak = |mode, loud| {
            let c = Arc::new(Controls::default());
            c.preferences(&json!({"normalize":mode}));
            shaped(tone(440., 0.8, 50), &c, loud)
                .into_iter()
                .fold(0., f32::max)
        };
        assert!((peak(0, Some(6.)) - 0.8).abs() < 0.01);
        assert!((peak(2, Some(6.)) - 0.4).abs() < 0.01);
        assert!((peak(2, Some(-6.)) - 0.8).abs() < 0.01);
        assert!(peak(1, None) < 0.5);
        assert!((0.9..=1.).contains(&peak(3, None)));
    }

    #[test]
    fn spectrum_finds_the_tone() {
        let c = Arc::new(Controls::default());
        shaped(tone(1000., 0.8, 100), &c, None);
        assert!(c.bands(RATE).is_none());
        c.set_spectrum(true);
        shaped(tone(1000., 0.8, 100), &c, None);
        let bands = c.bands(RATE).unwrap();
        let top = (0..24)
            .max_by(|a, b| bands[*a].total_cmp(&bands[*b]))
            .unwrap();
        // 40 * 350^(13/24) is 954 Hz and 40 * 350^(14/24) is 1218 Hz.
        assert_eq!((bands.len(), top), (24, 13));
        assert!(bands[13] > 0.9 && bands[0] < 0.4);
    }

    #[test]
    fn a_crossfade_keeps_the_loudness_and_ends_the_first_song() {
        let c = Arc::new(Controls::default());
        let song = |enter, leave: &Arc<AtomicU64>| {
            let data = vec![0.5; RATE as usize * 2 * 2];
            Shaped::new(
                SamplesBuffer::new(2, RATE, data),
                c.clone(),
                None,
                enter,
                leave.clone(),
            )
        };
        let ask = Arc::new(AtomicU64::new(0));
        let mut first = song(0, &ask);
        assert_eq!(first.by_ref().take(RATE as usize).last(), Some(0.5));
        ask.store(1000, Relaxed);
        let old: Vec<_> = first.collect();
        let new: Vec<_> = song(1000, &Arc::default()).collect();
        assert_eq!(old.len(), RATE as usize * 2);
        for (a, b) in old.iter().zip(&new) {
            assert!((a * a + b * b - 0.25).abs() < 0.001);
        }
        assert!(old.last().unwrap().abs() < 0.001 && new[0] < 0.001);
        assert_eq!(*new.last().unwrap(), 0.5);
    }

    #[test]
    fn the_equalizer_can_change_while_a_song_plays() {
        let c = Arc::new(Controls::default());
        let data = tone(1000., 0.2, 400);
        let mut song = Shaped::new(
            SamplesBuffer::new(2, RATE, data),
            c.clone(),
            None,
            0,
            Arc::default(),
        );
        let peak =
            |song: &mut dyn Iterator<Item = f32>| song.take(9600).fold(0f32, |a, x| a.max(x.abs()));
        assert!((peak(&mut song) - 0.2).abs() < 0.001);
        c.preferences(&json!({"eq":[0,0,0,0,0,-12,0,0,0,0]}));
        peak(&mut song);
        assert!(peak(&mut song) < 0.06);
        c.preferences(&json!({}));
        assert!((peak(&mut song) - 0.2).abs() < 0.001);
    }
}
