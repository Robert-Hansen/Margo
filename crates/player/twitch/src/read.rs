//! What has to be asked again and again, as Twitch does not tell it by itself.
use super::*;
use margo_player_engine::pixels;
use std::io::Read;

/// Viewers and ads.
const LOOK: Duration = Duration::from_mins(1);
/// Plans of streams, and how many channels the person follows.
const SELDOM: Duration = Duration::from_hours(1);
/// How many live channels the app gets: as many as Twitch puts on one page.
const CHANNELS: usize = 100;
/// Twitch answers for so many channels at once.
const ONCE: usize = 100;
const FACE: u32 = 96;
/// Where pictures come from. No others are loaded.
const PICTURES: &str = "https://static-cdn.jtvnw.net/";

/// A channel in the form of the app, from a stream that runs.
fn live(v: &Value) -> Value {
    json!({
        "id":v["user_id"], "login":v["user_login"], "name":v["user_name"],
        "game":v["game_name"], "viewers":v["viewer_count"], "since":api::time(&v["started_at"]),
    })
}

fn list(v: &Value) -> &[Value] {
    v["data"].as_array().map_or(&[], Vec::as_slice)
}

/// What a refusal leaves empty.
fn allowed(answer: Result<Value, Why>) -> Result<Option<Value>, Why> {
    match answer {
        Ok(v) => Ok(Some(v)),
        Err(Why::Refused(..)) => Ok(None),
        Err(why) => Err(why),
    }
}

impl Worker {
    fn ask(&mut self, path: &str, query: &[(&str, &str)]) -> Result<Option<Value>, Why> {
        let api = self.api.as_mut().ok_or(Why::Expired)?;
        allowed(api.get(path, query))
    }

    pub(crate) fn read(&mut self) -> Result<(), Why> {
        let Some(me) = self.me.clone() else {
            return Ok(());
        };
        let id = me.id.as_str();
        if self.is_due("valid") {
            self.api.as_mut().ok_or(Why::Expired)?.valid()?;
            self.after("valid", Duration::from_hours(1))
        }
        if self.is_due("live") && self.wants.live {
            self.read_live(id)?;
            self.after("live", LOOK)
        }
        let named = !(self.wants.chats.is_empty() && self.wants.ones.is_empty());
        if self.is_due("channels") && named {
            self.read_channels(&me)?;
            self.after("channels", LOOK)
        }
        if self.is_due("mine") && self.wants.mine {
            self.read_mine(id)?;
            self.after("mine", LOOK)
        }
        if self.is_due("events") && self.wants.events {
            let query = [("broadcaster_id", id), ("first", "10")];
            if let Some(v) = self.ask("channels/followers", &query)? {
                self.feed.set_followers(&v)
            }
            self.feed.begun = true;
            self.share()
        }
        if self.is_due("ask") && self.wants.ask && me.partner {
            let query = [("broadcaster_id", id), ("first", "1")];
            if let Some(v) = self.ask("polls", &query)? {
                self.feed.set_poll(&v["data"][0])
            }
            if let Some(v) = self.ask("predictions", &query)? {
                self.feed.set_prediction(&v["data"][0])
            }
            self.share()
        }
        if self.is_due("ads") && self.wants.ads && me.partner {
            match self.ask("channels/ads", &[("broadcaster_id", id)])? {
                Some(v) => self.feed.set_ads(&v["data"][0]),
                None => self.feed.ads["unknown"] = json!(true),
            }
            self.share();
            self.after("ads", LOOK)
        }
        if self.is_due("topics") {
            self.follow()?
        }
        if self.is_due("tidy") {
            let until = self.feed.tidy();
            self.show("poll", self.feed.poll.clone());
            self.show("prediction", self.feed.prediction.clone());
            if let Some(until) = until {
                let wait = (until - api::now()).clamp(1, 600) as u64;
                self.after("tidy", Duration::from_secs(wait))
            }
        }
        Ok(())
    }

    fn read_live(&mut self, me: &str) -> Result<(), Why> {
        let fresh = self.counted.is_some_and(|at| at.elapsed() < SELDOM);
        if self.follows == 0 || !fresh {
            let query = [("user_id", me), ("first", "1")];
            if let Some(v) = self.ask("channels/followed", &query)? {
                self.follows = v["total"].as_u64().unwrap_or(0)
            }
            self.counted = Some(Instant::now())
        }
        let Some(v) = self.ask("streams/followed", &[("user_id", me)])? else {
            return Ok(());
        };
        let all: Vec<_> = list(&v).iter().take(CHANNELS).map(live).collect();
        let ids = all
            .iter()
            .filter_map(|c| c["id"].as_str().map(String::from));
        let ids = ids.collect();
        self.show("live", json!({"all":all,"follows":self.follows}));
        self.read_faces(ids)
    }

    /// The channels that widgets show by their names.
    fn read_channels(&mut self, me: &Me) -> Result<(), Why> {
        let mut logins: Vec<String> = Vec::new();
        for login in self.wants.chats.iter().chain(&self.wants.ones) {
            let login = if login.is_empty() { &me.login } else { login };
            if !logins.contains(login) {
                logins.push(login.clone())
            }
        }
        logins.truncate(ONCE);
        let new: Vec<_> = logins
            .iter()
            .filter(|l| !self.known.contains_key(*l))
            .cloned()
            .collect();
        if !new.is_empty() {
            let query: Vec<_> = new.iter().map(|l| ("login", l.as_str())).collect();
            // A refusal says nothing about whether they exist, so they are asked for again.
            let Some(found) = self.ask("users", &query)? else {
                return Ok(());
            };
            for login in &new {
                let user = list(&found).iter().find(|u| u["login"] == login.as_str());
                self.known
                    .insert(login.clone(), user.cloned().unwrap_or_default());
            }
            // Now their chats can be followed.
            self.soon("topics")
        }
        let query: Vec<_> = logins.iter().map(|l| ("user_login", l.as_str())).collect();
        let Some(running) = self.ask("streams", &query)? else {
            return Ok(());
        };
        let mut all = Vec::new();
        for login in &logins {
            let stream = list(&running)
                .iter()
                .find(|s| s["user_login"] == login.as_str());
            if let Some(stream) = stream {
                all.push(live(stream));
                continue;
            }
            let user = &self.known[login];
            let Some(id) = user["id"].as_str().map(str::to_owned) else {
                continue;
            };
            let name = user["display_name"].clone();
            let next = if self.wants.ones.contains(login) {
                self.plan(&id)?
            } else {
                Value::Null
            };
            all.push(json!({"id":id,"login":login,"name":name,"next":next}))
        }
        let ids = all
            .iter()
            .filter_map(|c| c["id"].as_str().map(String::from));
        let ids = ids.collect();
        self.show("channels", json!(all));
        self.read_faces(ids)
    }

    /// When the next planned stream of a channel begins.
    fn plan(&mut self, id: &str) -> Result<Value, Why> {
        if let Some((read, next)) = self.plans.get(id)
            && read.elapsed() < SELDOM
        {
            return Ok(next.clone());
        }
        let query = [("broadcaster_id", id), ("first", "5")];
        // Most channels have no plan, and then Twitch refuses.
        let v = self.ask("schedule", &query)?.unwrap_or_default();
        let next = planned(&v["data"]);
        self.plans.insert(id.into(), (Instant::now(), next.clone()));
        Ok(next)
    }

    fn read_mine(&mut self, me: &str) -> Result<(), Why> {
        let Some(v) = self.ask("streams", &[("user_id", me)])? else {
            return Ok(());
        };
        if self.feed.set_stream(list(&v).first()) {
            let query = [("broadcaster_id", me), ("first", "100")];
            if let Some(v) = self.ask("channels/followers", &query)? {
                self.feed.set_followers(&v)
            }
        }
        self.share();
        Ok(())
    }

    /// Loads the pictures of channels that have none yet.
    fn read_faces(&mut self, mut ids: Vec<String>) -> Result<(), Why> {
        ids.retain(|id| !self.faces.contains(id));
        if ids.is_empty() {
            return Ok(());
        }
        let query: Vec<_> = ids.iter().map(|id| ("id", id.as_str())).collect();
        let Some(v) = self.ask("users", &query)? else {
            return Ok(());
        };
        let wanted: Vec<(String, String)> = list(&v)
            .iter()
            .filter_map(|u| {
                let url = u["profile_image_url"].as_str()?;
                Some((u["id"].as_str()?.to_owned(), url.to_owned()))
            })
            .filter(|(_, url)| url.starts_with(PICTURES))
            .collect();
        self.faces.extend(ids);
        // The app shows letters until the pictures are there.
        std::thread::spawn(move || {
            for (id, url) in wanted {
                if let Some(cover) = picture(&url) {
                    tell(json!({"twitch":{"face":{"id":id,"cover":cover}}}))
                }
            }
        });
        Ok(())
    }
}

/// The first planned stream that was not called off, from a schedule.
fn planned(v: &Value) -> Value {
    let pause = |key: &str| api::time(&v["vacation"][key]);
    let away = pause("start_time").zip(pause("end_time"));
    let all = v["segments"].as_array().into_iter().flatten();
    let next = all
        .filter(|s| s["canceled_until"].is_null())
        .filter_map(|s| api::time(&s["start_time"]))
        .find(|at| *at > api::now() && away.is_none_or(|(from, to)| !(from..to).contains(at)));
    json!(next)
}

fn picture(url: &str) -> Option<String> {
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(20))
        .build()
        .ok()?;
    let reply = client.get(url).send().ok()?.error_for_status().ok()?;
    let mut bytes = Vec::new();
    reply.take(4_000_000).read_to_end(&mut bytes).ok()?;
    pixels(&bytes, FACE)
}

#[cfg(test)]
mod checks {
    use super::*;

    #[test]
    fn the_next_stream_is_one_that_happens() {
        let now = api::now();
        let at = |s: i64| {
            let at = chrono::DateTime::from_timestamp(now + s, 0).unwrap();
            json!(at.to_rfc3339())
        };
        let plan = json!({
            "segments":[
                {"start_time":at(-60),"canceled_until":null},
                {"start_time":at(60),"canceled_until":at(90)},
                {"start_time":at(600),"canceled_until":null},
                {"start_time":at(6000),"canceled_until":null},
            ],
            "vacation":{"start_time":at(500),"end_time":at(700)},
        });
        assert_eq!(planned(&plan), json!(api::time(&at(6000))));
        assert!(planned(&Value::Null).is_null());
    }
}
