//! Where the window was, for the next start.
use super::*;
use rune::{Tx, WindowPlacement};
use std::time::Duration;

pub const FILE: &str = "controller-window.json";
pub const DELAY: Duration = Duration::from_millis(300);

#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub struct Saved {
    pub position: (i32, i32),
    pub size: (u32, u32),
    pub scale: f64,
    pub maximized: bool,
}

impl Saved {
    pub fn valid(self) -> bool {
        let (x, y) = self.position;
        let (w, h) = self.size;
        x.abs_diff(0) < 1_000_000
            && y.abs_diff(0) < 1_000_000
            && (0.25..=10.).contains(&self.scale)
            && (100..=65536).contains(&w)
            && (100..=65536).contains(&h)
    }

    pub fn placement(self) -> WindowPlacement {
        WindowPlacement {
            position: self.position,
            content_size: self.size,
            scale: self.scale,
            maximized: self.maximized,
            ..Default::default()
        }
    }
}

#[derive(Default)]
pub struct Memory {
    pub saved: Option<Saved>,
    pub dirty: Option<Instant>,
    #[cfg(target_os = "linux")]
    pub positioned: bool,
}

impl Memory {
    pub fn load(&mut self, displays: &[rune::Display]) -> Option<WindowPlacement> {
        self.saved = profiles::read(0, FILE, |bytes| {
            serde_json::from_slice::<Saved>(bytes)
                .ok()
                .filter(|saved| saved.valid())
        });
        let mut place = self.saved.map(Saved::placement)?;
        // The large screen that it was on may be gone.
        let most =
            |side: fn((u32, u32)) -> u32| displays.iter().map(|d| side(d.work_area().1)).max();
        if let (Some(w), Some(h)) = (most(|a| a.0), most(|a| a.1)) {
            place.content_size.0 = place.content_size.0.min(w);
            place.content_size.1 = place.content_size.1.min(h)
        }
        Some(place)
    }

    pub fn update(&mut self, p: WindowPlacement) {
        if p.minimized || p.full_screen {
            return;
        }
        let mut next = Saved {
            position: p.position,
            size: p.content_size,
            scale: p.scale,
            maximized: p.maximized,
        };
        if p.maximized {
            // Windows provides the normal frame. Elsewhere retain the last unmaximized one.
            if let Some((position, size)) = p.restore {
                next.position = position;
                next.size = size;
            } else if let Some(last) = self.saved {
                next = Saved {
                    maximized: true,
                    ..last
                };
            }
        }
        if next.valid() && self.saved != Some(next) {
            self.saved = Some(next);
            self.dirty = Some(Instant::now());
        }
    }

    pub fn flush(&mut self) {
        if self.dirty.take().is_some()
            && let Some(saved) = self.saved
            && let Ok(data) = serde_json::to_vec(&saved)
            && profiles::stored()
            && let Err(e) = profiles::write(0, FILE, &data)
        {
            margo_log::error("app", format!("Cannot save the place of the window: {e}"));
        }
    }

    pub fn poll(&mut self, tx: &mut Tx) {
        if let Some(t) = self.dirty {
            let left = DELAY.saturating_sub(t.elapsed());
            if left.is_zero() {
                self.flush()
            } else {
                tx.wake_after(left)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remember_normal_frame_and_ignore_minimized() {
        let mut m = Memory::default();
        let normal = WindowPlacement {
            position: (-1700, 45),
            content_size: (1450, 900),
            scale: 1.25,
            ..Default::default()
        };
        m.update(normal);
        m.update(WindowPlacement {
            maximized: true,
            content_size: (2560, 1440),
            ..normal
        });
        m.update(WindowPlacement {
            minimized: true,
            position: (-32000, -32000),
            ..normal
        });
        let saved = m.saved.unwrap();
        let data = serde_json::to_vec(&saved).unwrap();
        let p = serde_json::from_slice::<Saved>(&data).unwrap().placement();
        assert_eq!(p.position, normal.position);
        assert_eq!(p.content_size, normal.content_size);
        assert_eq!(p.scale, 1.25);
        assert!(p.maximized);
        m.update(WindowPlacement {
            maximized: true,
            restore: Some(((300, 80), (1200, 820))),
            ..normal
        });
        assert_eq!(m.saved.unwrap().position, (300, 80));
        assert_eq!(m.saved.unwrap().size, (1200, 820));
    }

    #[test]
    fn invalid_frames_do_not_replace_good_ones() {
        let mut m = Memory::default();
        m.update(WindowPlacement {
            content_size: (1100, 700),
            scale: 1.,
            ..Default::default()
        });
        let before = m.saved.unwrap();
        m.update(WindowPlacement {
            content_size: (0, 0),
            ..before.placement()
        });
        m.update(WindowPlacement {
            scale: 0.,
            ..before.placement()
        });
        assert_eq!(m.saved, Some(before));
    }
}
