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

/// Pictures that nothing else holds. ImageCache only has weak references, and one that still
/// loads is not on the screen, which would hold it.
#[derive(Default)]
pub struct Held(Vec<(PathBuf, rune::Image, bool)>);

impl Held {
    /// More than one screen has room for.
    const LOADING: usize = 64;

    /// Keeps a picture: all that still load, and the last `limit` of those that were ready.
    fn keep(&mut self, path: &std::path::Path, image: &rune::Image, limit: usize) {
        let ready = image.size().is_some() || image.error().is_some();
        self.0.retain(|h| h.0 != path);
        self.0.push((path.into(), image.clone(), ready));
        let limit = if ready { limit } else { Self::LOADING };
        let mut same = self.0.iter().enumerate().filter(|(_, h)| h.2 == ready);
        let first = same.next().map(|(i, _)| i);
        if same.count() >= limit
            && let Some(first) = first
        {
            self.0.remove(first);
        }
    }
}

#[derive(Default)]
pub struct Tools {
    pub profile: u64,
    pub running: Option<Instant>,
    pub elapsed: Duration,
    pub shift: bool,
    pub sources: [Vec<PathBuf>; 2],
    pub images: Option<ImageCache>,
    pub thumbnails: std::cell::RefCell<Held>,
    pub frames: std::cell::RefCell<Held>,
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

        self.frames.take();
        self.thumbnails.take();

        self.sources = paths;
        self.images = Some(ImageCache::new(std::sync::Arc::new(|| {})));
    }

    /// A picture, which loads in the background when it is new.
    pub fn image(
        &self,
        cache: &ImageCache,
        path: &std::path::Path,
        thumbnail: bool,
    ) -> rune::Image {
        let (size, limit, held) = if thumbnail {
            (240., 8, &self.thumbnails)
        } else {
            (1600., 4, &self.frames)
        };
        let image = cache.file(path, size, 1.);
        held.borrow_mut().keep(path, &image, limit);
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Draws a screen full of pictures again and again, until all of them are there.
    #[test]
    fn every_picture_of_a_full_screen_loads() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let files = [
            "assets/logo-1024.png",
            "assets/logo-light-1024.png",
            "assets/margo-light.png",
            "assets/margo.png",
            "docs/pictures/automation.png",
            "docs/pictures/library.png",
        ]
        .map(|f| root.join(f));
        let tools = Tools::default();
        let cache = ImageCache::new(std::sync::Arc::new(|| {}));
        // What is on the screen holds its pixels until the next picture of it.
        let mut screen = Vec::new();
        let mut draw = || {
            let images = files.iter().map(|f| tools.image(&cache, f, false));
            let ready = images.filter(|i| i.size().is_some());
            screen = ready.map(|i| i.pixels().clone()).collect::<Vec<_>>();
            screen.len()
        };
        let began = Instant::now();
        while draw() < files.len() {
            assert!(began.elapsed() < Duration::from_secs(30), "{}", draw());
            std::thread::sleep(Duration::from_millis(5))
        }
        for _ in 0..3 {
            assert_eq!(draw(), files.len())
        }
        // Those on the screen need no more help.
        assert_eq!(tools.frames.borrow().0.len(), 4);
    }
}
