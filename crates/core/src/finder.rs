//! What is typed in the search of Preferences, and the setting it led to.

#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub page: usize,
    /// The nearest part around the setting that has a key, as some names occur more than once.
    pub above: String,
    pub key: String,
}

#[derive(Default)]
pub struct Finder {
    text: rune::TextEdit,
    /// The page that was open while typing. Another page ends the search.
    page: usize,
    pub index: usize,
    /// The setting that was opened last. It stays marked.
    pub found: Option<Place>,
    /// Whether Own style shows its finer details.
    pub finer: bool,
}

impl Finder {
    /// The text, if it was typed while this page was open.
    pub fn text(&self, page: usize) -> &str {
        if self.page == page {
            &self.text.text
        } else {
            ""
        }
    }

    pub fn on(&self, page: usize) -> bool {
        !self.text(page).trim().is_empty()
    }

    pub fn field(&self, page: usize) -> rune::TextEdit {
        if self.page == page {
            self.text.clone()
        } else {
            rune::TextEdit::new("")
        }
    }

    pub fn edit(&mut self, page: usize) -> &mut rune::TextEdit {
        if self.page != page {
            self.text = rune::TextEdit::new("");
            self.index = 0;
            self.page = page
        }
        &mut self.text
    }

    pub fn clear(&mut self) {
        *self = Self::default()
    }
}
