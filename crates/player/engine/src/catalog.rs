use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

pub struct Catalog {
    pub root: PathBuf,
    tracks: BTreeMap<String, PathBuf>,
}

impl Catalog {
    pub fn open(path: &Path) -> std::io::Result<Self> {
        let root = path.canonicalize()?;
        let mut tracks = BTreeMap::new();
        for entry in fs::read_dir(&root)?.flatten() {
            if !entry.file_type().is_ok_and(|t| t.is_file()) {
                continue;
            }
            let path = entry.path();
            let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or_default()
                .to_ascii_lowercase();
            if matches!(ext.as_str(), "wav" | "mp3" | "flac" | "ogg" | "m4a") {
                tracks.insert(name, path);
            }
        }
        Ok(Self { root, tracks })
    }

    // Only IDs issued by this catalog may reach the decoder.
    pub fn resolve(&self, id: &str) -> Option<&Path> {
        let path = self.tracks.get(id)?;
        fs::symlink_metadata(path)
            .is_ok_and(|m| m.is_file())
            .then_some(path.as_path())
    }

    pub fn search(&self, query: &str) -> Vec<Value> {
        let q = query.to_lowercase();
        self.tracks.iter().filter_map(|(id,path)|{
            let key=id.to_lowercase();
            if !q.split_whitespace().all(|word|key.contains(word)){return None}
            let stem=path.file_stem()?.to_str()?;
            let (artist,title)=stem.split_once(" - ").unwrap_or((crate::t!("player-local-music"),stem));
            Some(json!({"id":id,"title":title,"song":title,"artist":artist,"main_artist":artist}))
        }).collect()
    }

    pub fn lyrics(&self, id: &str) -> String {
        let Some(path) = self.resolve(id) else {
            return String::new();
        };
        let lrc = path.with_extension("lrc");
        if !fs::symlink_metadata(&lrc).is_ok_and(|m| m.is_file() && m.len() < 1_000_000) {
            return String::new();
        }
        fs::read_to_string(lrc).unwrap_or_default()
    }
}

pub fn timed_lines(text: &str) -> Vec<(u64, String)> {
    let mut result = Vec::new();
    for line in text.lines() {
        let mut rest = line.trim_start_matches('\u{feff}');
        let mut times = Vec::new();
        while let Some((tag, next)) = rest.strip_prefix('[').and_then(|s| s.split_once(']')) {
            rest = next;
            let Some((min, sec)) = tag.split_once(':') else {
                continue;
            };
            let (Ok(min), Ok(sec)) = (min.parse::<u32>(), sec.parse::<f64>()) else {
                continue;
            };
            if (0.0..60.0).contains(&sec) {
                times.push(u64::from(min) * 60000 + (sec * 1000.).round() as u64)
            }
        }
        if !rest.trim().is_empty() {
            for ms in times {
                result.push((ms, rest.trim().to_owned()))
            }
        }
    }
    result.sort_by_key(|line| line.0);
    result
}
