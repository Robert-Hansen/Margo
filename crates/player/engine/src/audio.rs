//! Output and decoder lifecycle. No catalog, account or UI state lives here.
use crate::shape::{Controls, Shaped};
use rodio::{Decoder, OutputStream, OutputStreamBuilder, Sink, Source};
use std::{
    fs::File,
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering::Relaxed},
    },
    time::Duration,
};

/// The name of the speakers or headphones Windows plays through now.
fn device() -> Option<String> {
    use rodio::cpal::traits::{DeviceTrait, HostTrait};

    // The audio library panics if a device disappears while it is asked for its name.
    std::panic::catch_unwind(|| {
        rodio::cpal::default_host()
            .default_output_device()?
            .name()
            .ok()
    })
    .ok()
    .flatten()
}

/// Says when to connect again: another device was chosen, or the current one is gone.
fn moved(last: &mut Option<String>, now: Option<String>, lost: bool) -> bool {
    let changed = *last != now;
    *last = now;
    changed || lost
}

/// Call `tell` after every change of output, until it returns false.
pub fn watch(lost: Arc<AtomicBool>, tell: impl Fn() -> bool + Send + 'static) {
    std::thread::spawn(move || {
        let mut last = device();
        loop {
            std::thread::sleep(Duration::from_secs(1));
            if moved(&mut last, device(), lost.swap(false, Relaxed)) && !tell() {
                return;
            }
        }
    });
}

pub struct Player {
    active: Option<Sink>,
    /// The song before, while it fades out.
    old: Option<Sink>,
    leave: Arc<AtomicU64>,
    output: Option<OutputStream>,
    volume: f32,
    /// Lowers the volume for a moment without changing the setting.
    duck: f32,
    rate: u32,
    /// Where in the song the current sound began.
    from: u64,
    /// Set by the output when its device stops working.
    pub lost: Arc<AtomicBool>,
    pub controls: Arc<Controls>,
}

impl Player {
    pub fn new() -> Self {
        Self {
            active: None,
            old: None,
            leave: Arc::default(),
            output: None,
            volume: 0.55,
            duck: 1.,
            rate: 0,
            from: 0,
            lost: Arc::default(),
            controls: Arc::default(),
        }
    }

    pub fn stop(&mut self) {
        self.drop_old();
        if let Some(s) = self.active.take() {
            s.stop()
        }
    }

    pub fn drop_old(&mut self) {
        if let Some(s) = self.old.take() {
            s.stop()
        }
    }

    /// Fade the song out beside the next one.
    pub fn fade_out(&mut self, ms: u64) {
        self.drop_old();
        self.leave.store(ms.max(1), Relaxed);
        self.old = self.active.take();
    }

    /// Let go of the output device. The next sound opens the current one.
    pub fn disconnect(&mut self) {
        self.stop();
        self.output = None;
    }

    pub fn start(&mut self, path: &Path, at: u64) -> Result<u64, Box<dyn std::error::Error>> {
        self.stop();
        let mut audio = Decoder::try_from(File::open(path)?)?;
        let length = audio.total_duration().unwrap_or_default();
        let at = Duration::from_millis(at);
        if !at.is_zero() && (length.is_zero() || at < length) {
            audio.try_seek(at)?;
            self.play(audio, at.as_millis() as u64, None, false, 0)?;
        } else {
            self.play(audio, 0, None, false, 0)?;
        }
        Ok(length.as_secs_f64().ceil() as u64)
    }

    /// Play `audio`, which begins `from` milliseconds into its song and fades in for
    /// `enter` milliseconds.
    pub fn play(
        &mut self,
        audio: impl Source<Item = f32> + Send + 'static,
        from: u64,
        loudness: Option<f64>,
        paused: bool,
        enter: u64,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(s) = self.active.take() {
            s.stop()
        }
        self.leave = Arc::default();
        let audio = Shaped::new(
            audio,
            self.controls.clone(),
            loudness,
            enter,
            self.leave.clone(),
        );
        self.rate = audio.sample_rate();
        self.from = from;
        if self.output.is_none() {
            let lost = self.lost.clone();
            let mut output = OutputStreamBuilder::from_default_device()?
                .with_error_callback(move |_| lost.store(true, Relaxed))
                .open_stream_or_fallback()?;
            output.log_on_drop(false);
            self.output = Some(output)
        }
        let sink = Sink::connect_new(self.output.as_ref().unwrap().mixer());
        sink.set_volume(self.volume * self.duck);
        if paused {
            sink.pause()
        }
        sink.append(audio);
        self.active = Some(sink);
        Ok(())
    }

    pub fn volume(&mut self, value: f32) {
        self.volume = value.clamp(0., 1.);
        self.level()
    }

    pub fn duck(&mut self, value: f32) {
        self.duck = value.clamp(0., 1.);
        self.level()
    }

    fn level(&self) {
        for s in self.active.iter().chain(&self.old) {
            s.set_volume(self.volume * self.duck)
        }
    }

    /// Position in the song, including silence that was left out.
    pub fn position(&self) -> u64 {
        self.active.as_ref().map_or(0, |s| {
            self.from + s.get_pos().as_millis() as u64 + self.controls.skipped_ms()
        })
    }

    pub fn bands(&self) -> Option<Vec<f32>> {
        let playing = self.active.as_ref().is_some_and(|s| !s.is_paused());
        (playing && self.controls.spectrum_on())
            .then(|| self.controls.bands(self.rate))
            .flatten()
    }

    pub fn current(&self) -> Option<&Sink> {
        self.active.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_the_output_device() {
        let name = |s: &str| Some(s.to_string());
        let mut last = name("Speakers");
        assert!(!moved(&mut last, name("Speakers"), false));
        assert!(moved(&mut last, name("Headphones"), false));
        assert!(!moved(&mut last, name("Headphones"), false));
        assert!(moved(&mut last, None, false)); // unplugged, nothing left
        assert!(moved(&mut last, name("Speakers"), false));
        assert!(moved(&mut last, name("Speakers"), true)); // same one, restarted
    }
}
