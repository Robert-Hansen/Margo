//! Likes.
use super::*;

impl State {
    pub fn request_rating(&mut self, write: bool) {
        self.rate(write, false)
    }

    pub fn rate(&mut self, write: bool, down: bool) {
        let Some(t) = self.now().cloned() else { return };
        if write
            && self.account
            && self
                .ratings
                .get(t.rating_key())
                .is_some_and(|r| r.liked && !r.pending)
            && self.prefs.content.protect
            && !self
                .remove_guard
                .take()
                .is_some_and(|(at, key)| key == t.rating_key() && at.elapsed().as_secs_f32() < 3.)
        {
            self.remove_guard = Some((Instant::now(), t.rating_key().into()));
            self.rating_note = Some((Instant::now(), t!("music-like-again")));
            return;
        }
        self.rate_song(&t, write, down)
    }

    /// Read a song's rating, or change it.
    pub fn rate_song(&mut self, t: &Item, write: bool, down: bool) {
        if !self.account {
            return;
        }
        let id = t.rating_key().to_string();
        let r = self.ratings.entry(id.clone()).or_default();
        if r.pending {
            return;
        }
        r.generation = self.g;
        self.serial += 1;
        r.version = self.serial;
        r.pending = write;
        r.failed = false;
        let mut request =
            json!({"op":if write{"like"}else{"rating"},"id":id,"version":self.serial});
        if write {
            request["disliked"] = json!(down && !r.disliked);
            request["liked"] = json!(!down && !r.liked)
        }
        self.send(request)
    }

    pub fn rating_response(&mut self, id: &str, v: &Value) {
        let Some(r) = self.ratings.get_mut(id) else {
            return;
        };
        if !self.account || v["version"].as_u64() != Some(r.version) {
            return;
        }
        let write = r.pending;
        r.pending = false;
        let Some(liked) = v["liked"].as_bool() else {
            r.failed = write;
            return;
        };
        let old_down = r.disliked;
        r.liked = liked;
        r.disliked = v["disliked"] == true;
        let skip = write && r.disliked && self.prefs.content.skip && r.generation == self.g;
        if write && self.prefs.content.notify {
            self.rating_note = Some((
                Instant::now(),
                if liked {
                    t!("music-liked")
                } else if r.disliked {
                    t!("music-disliked")
                } else if old_down {
                    t!("music-dislike-removed")
                } else {
                    t!("music-like-removed")
                },
            ));
        } else if write {
            self.rating_note = None
        }
        if write && self.liked_view {
            if !liked {
                self.rows.retain(|t| t.rating_key() != id)
            } else if !self.rows.iter().any(|t| t.rating_key() == id)
                && let Some(t) = self.queue.iter().find(|t| t.rating_key() == id)
            {
                self.rows.insert(0, t.clone())
            }
        }
        if skip && self.now().is_some_and(|t| t.rating_key() == id) {
            self.next_song()
        }
    }

    pub fn more_likes(&mut self) {
        if !self.liked_view || self.appending || !self.account {
            return;
        }
        if let Some(token) = self.more.clone() {
            self.request += 1;
            self.appending = true;
            self.notice.clear();
            self.send(json!({"op":"playlist","q":"LM","request":self.request,"more":token}))
        }
    }

    pub fn open_likes(&mut self) {
        if self.account {
            self.browse("playlist", "LM", "Liked Music")
        }
    }
}
