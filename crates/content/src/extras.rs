use super::*;
use crate::playback::Clip;
use rune::ImageCache;
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Clone, Default)]
pub struct Media {
    pub files: Vec<PathBuf>,
    pub clip: Option<Clip>,
}

#[derive(Default)]
pub struct Tools {
    pub profile: u64,
    pub running: Option<Instant>,
    pub elapsed: Duration,
    pub shift: bool,
    pub sources: [Vec<PathBuf>; 2],
    pub images: Option<ImageCache>,
    pub thumbnails: std::cell::RefCell<std::collections::VecDeque<rune::Image>>,
    pub frames: std::cell::RefCell<std::collections::VecDeque<rune::Image>>,
    pub media: HashMap<u64, Media>,
    pub posters: std::cell::RefCell<std::collections::HashMap<PathBuf, rune::Thumbnails>>,
    pub recent: Vec<PathBuf>,
    pub browsing: bool,
    pub start: usize,
}

impl Tools {
    /// Without `play`, the videos of the widgets stay closed.
    pub fn load(profile: u64, layouts: &layout::Layouts, play: bool) -> Self {
        let mut t = Self {
            profile,
            ..Default::default()
        };
        t.images = Some(ImageCache::new(std::sync::Arc::new(|| {})));
        if let Some((paths, recent)) = profiles::read(profile, "gallery.json", decode_gallery) {
            t.recent = recent;
            t.configure(paths);
        }
        let files: HashMap<u64, Vec<PathBuf>> =
            profiles::json(profile, "media.json").unwrap_or_default();
        for r in layouts
            .iter()
            .flatten()
            .filter(|r| kinds::is_picture(r.kind))
        {
            let paths = files.get(&r.id).cloned().unwrap_or_else(|| {
                if r.id < 1000 {
                    t.sources[r.kind - kinds::IMAGE].clone()
                } else {
                    Vec::new()
                }
            });
            t.place(r.id, r.kind, paths, play)
        }
        if let Some(paths) = files.get(&WALLPAPER) {
            t.place(WALLPAPER, 21, paths.clone(), play)
        }
        t.sources = Default::default();
        t
    }

    pub fn save_media(&self, layouts: &layout::Layouts) {
        if !profiles::stored() {
            return;
        }
        let mut files = layouts
            .iter()
            .flatten()
            .filter(|r| kinds::is_picture(r.kind))
            .map(|r| (r.id, self.paths(r.id)))
            .collect::<HashMap<_, _>>();
        if !self.paths(WALLPAPER).is_empty() {
            files.insert(WALLPAPER, self.paths(WALLPAPER));
        }
        if let Ok(b) = serde_json::to_vec(&files) {
            let _ = profiles::write(self.profile, "media.json", &b);
        }
    }

    pub fn clip(&self, id: u64) -> Option<&Clip> {
        self.media.get(&id)?.clip.as_ref()
    }

    pub fn paths(&self, id: u64) -> &[PathBuf] {
        self.media.get(&id).map_or(&[], |m| m.files.as_slice())
    }

    pub fn assign(&mut self, id: u64, kind: usize, files: Vec<PathBuf>) {
        self.place(id, kind, files, true)
    }

    /// Without `play`, a video stays closed.
    pub fn place(&mut self, id: u64, kind: usize, files: Vec<PathBuf>, play: bool) {
        if self.images.is_none() {
            self.images = Some(ImageCache::new(std::sync::Arc::new(|| {})))
        }
        let clip = files
            .first()
            .filter(|p| play && kind == kinds::IMAGE && is_movie(p))
            .map(|p| Clip::open(p, id, self.profile));
        self.media.insert(id, Media { files, clip });
    }

    /// How the video of a widget was cut and placed.
    pub fn cut(&self, id: u64) -> Option<crate::playback::State> {
        let media = self.media.get(&id)?;
        if let Some(clip) = &media.clip {
            return Some(clip.snapshot());
        }
        let path = media.files.first().filter(|p| is_movie(p))?;
        Some(crate::playback::remembered(path, id, self.profile))
    }

    pub fn duplicate(&mut self, old: u64, id: u64) {
        if let Some(m) = self.media.get(&old) {
            let copy = Media {
                files: m.files.clone(),
                clip: m.clip.as_ref().map(|c| c.independent_copy(id)),
            };
            self.media.insert(id, copy);
        }
    }

    pub fn tick(&self) {
        for c in self.media.values().filter_map(|m| m.clip.as_ref()) {
            c.tick()
        }
    }

    pub fn configure(&mut self, paths: [Vec<PathBuf>; 2]) {
        if self.sources == paths && self.images.is_some() {
            return;
        }

        self.frames.get_mut().clear();
        self.thumbnails.get_mut().clear();

        self.sources = paths;
        self.images = Some(ImageCache::new(std::sync::Arc::new(|| {})));
    }

    // ImageCache keeps weak references. Keep the current frame and visible
    // history tiles alive while the background decoder publishes pixels.
    pub fn image(
        &self,
        cache: &ImageCache,
        path: &std::path::Path,
        thumbnail: bool,
    ) -> rune::Image {
        let (size, limit, queue) = if thumbnail {
            (240., 8, &self.thumbnails)
        } else {
            (1600., 4, &self.frames)
        };
        let image = cache.file(path, size, 1.);
        let mut held = queue.borrow_mut();
        held.push_back(image.clone());
        if held.len() > limit {
            held.pop_front();
        }
        image
    }

    /// New pictures of the videos for the preview.
    pub fn reflect(&self) {
        let clips = self.media.values().filter_map(|m| m.clip.as_ref());
        clips
            .filter(|v| v.active())
            .for_each(super::playback::Clip::reflect)
    }

    pub fn playing(&self) -> bool {
        self.media
            .values()
            .any(|m| m.clip.as_ref().is_some_and(super::playback::Clip::active))
    }
}

pub fn is_movie(path: &std::path::Path) -> bool {
    matches!(
        path.extension()
            .and_then(|v| v.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase()
            .as_str(),
        "mp4" | "mov" | "m4v"
    )
}

pub type Sources = [Vec<PathBuf>; 2];

pub fn decode_gallery(bytes: &[u8]) -> Option<(Sources, Vec<PathBuf>)> {
    serde_json::from_slice(bytes).ok().or_else(|| {
        let paths: Sources = serde_json::from_slice(bytes).ok()?;
        let recent = paths[0].clone();
        Some((paths, recent))
    })
}

pub const WALLPAPER: u64 = u64::MAX;
