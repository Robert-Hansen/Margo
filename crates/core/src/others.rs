//! What the page with screens from others knows.
pub use margo_services_others::*;

use super::*;

/// The content of a screen.
#[derive(Default)]
pub enum Content {
    #[default]
    Waiting,
    /// It could not be read, or this version does not know its form.
    Missing,
    Here(Box<backup::Opened>),
}

pub struct Offer {
    pub entry: Entry,
    pub content: Content,
}

/// A screen that was just taken from the page.
pub struct Taken {
    pub file: String,
    /// Shown on the display to look at it, and not kept yet.
    pub trying: bool,
}

#[derive(Default)]
pub struct Form {
    pub state: State,
    pub offers: Vec<Offer>,
    /// Only these. None shows all.
    pub group: Option<Group>,
    /// The file of the screen that somebody looks at.
    pub open: Option<String>,
    pub taken: Option<Taken>,
    pub failed: bool,
}
