//! The library of the account.
use super::*;

impl State {
    pub fn in_library(&self) -> bool {
        self.heading == "Library" && !self.collection
    }

    pub fn reload_tab(&mut self) {
        if self.library_tab == LibraryTab::Playlists {
            self.refresh_library()
        } else {
            self.library()
        }
    }

    pub fn library(&mut self) {
        if self.account && self.library_tab != LibraryTab::Playlists {
            self.browse(
                if self.library_tab == LibraryTab::Albums {
                    "albums"
                } else {
                    "artists"
                },
                "",
                "Library",
            );
            return;
        }
        self.visit("playlists", "", "Library");
        self.settings = false;
        self.keys = false;
        self.notice.clear();
        self.more = None;
        self.appending = false;
        self.request += 1;
        self.liked_view = false;
        self.collection = false;
        self.front = None;
        self.heading = "Library".into();
        self.busy = self.account && self.fetching;
        if self.library_failed {
            self.notice = t!("music-playlists-not-refreshed").into();
        }
        self.rows = self.saved.clone();
    }

    pub fn refresh_library(&mut self) {
        if !self.account || self.fetching {
            return;
        }
        if self.in_library() && self.library_tab == LibraryTab::Playlists {
            self.notice.clear();
            self.busy = self.rows.is_empty();
        }
        self.epoch += 1;
        self.fetching = true;
        self.send(json!({"op":"saved","epoch":self.epoch}))
    }
}
