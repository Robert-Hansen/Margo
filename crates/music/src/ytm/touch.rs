//! Sizes and panels for fingers. The music screens run on small touch displays, so
//! nothing tappable is smaller than `TOUCH`, including lists after they open.
/// The list that is open.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Picker {
    Channel,
    /// What to do with the held song.
    Song,
    /// The playlist it goes to.
    AddTo,
    /// A Discord setting, numbered as in `discord::setting`.
    Discord(usize),
    Sleep,
    /// An equalizer preset.
    Preset,
    /// Asks before the listening stats are erased.
    EraseStats,
}
