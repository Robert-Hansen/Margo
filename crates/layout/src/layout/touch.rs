use super::*;

// Keep the gesture draft on the output window. Only Done can publish it
// to the controller, which owns persistence and the normal Undo history.
pub struct Draft {
    pub base: Vec<Widget>,
    pub undo: Vec<Vec<Widget>>,
    pub holding: bool,
    /// The list of widgets is open.
    pub pick: Option<Pick>,
}

/// What a widget from the list is for.
#[derive(Clone, Copy, PartialEq)]
pub struct Pick {
    /// The one it takes the place of. None adds it.
    pub instead: Option<usize>,
    /// The one that it shares a place with.
    pub beside: Option<usize>,
    /// The open group.
    pub group: usize,
}
