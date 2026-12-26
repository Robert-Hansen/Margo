#[derive(Default, Clone)]
pub struct Track {
    pub title: String,
    pub artist: String,
    pub playing: bool,
    pub position: f64,
    pub length: f64,
    pub seekable: bool,
}

#[derive(Default)]
pub struct State {
    pub track: Track,
    pub open: bool,
    pub mode: u8,
    pub seeking: Option<f64>,
}
