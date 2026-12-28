//! What Twitch tells about the person's own channel, put together from its messages. It only
//! reacts to them, so it can be tested without Twitch.
use crate::api::{now, time};
use margo_player_engine::t;
use serde_json::{Value, json};

/// How many events the app gets.
const EVENTS: usize = 30;
/// How many minutes of viewers the graph has.
const TRAIL: usize = 60;
/// How long the result of a poll or prediction stays, in seconds.
const RESULT: i64 = 60;

/// One stream of the person, since it began.
#[derive(Default)]
struct Stream {
    since: Option<i64>,
    trail: Vec<u64>,
    followers: u64,
    subs: u64,
    peak: u64,
}

#[derive(Default)]
pub struct Feed {
    stream: Stream,
    events: Vec<Value>,
    pub poll: Value,
    pub prediction: Value,
    pub ads: Value,
    /// Whether the followers were asked for.
    pub begun: bool,
    /// When the result of a poll and a prediction goes away.
    over: [Option<i64>; 2],
}

fn text(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}

/// Who did something, unless they did not want to say.
fn somebody(e: &Value) -> &str {
    match e["user_name"].as_str() {
        Some(name) if e["is_anonymous"] != true => name,
        _ => t!("player-twitch-somebody"),
    }
}

impl Feed {
    /// The poll or prediction in the form of the app. Requests and messages name some things
    /// differently.
    fn asked(v: &Value, predict: bool) -> Value {
        let (list, count) = if predict {
            ("outcomes", "channel_points")
        } else {
            ("choices", "votes")
        };
        let choices: Vec<_> = v[list]
            .as_array()
            .into_iter()
            .flatten()
            .map(
                |c| json!({"id":c["id"],"title":c["title"],"count":c[count].as_u64().unwrap_or(0)}),
            )
            .collect();
        let window = |from: &str, length: &str| Some(time(&v[from])? + v[length].as_i64()?);
        let until = time(&v["ends_at"])
            .or_else(|| time(&v["locks_at"]))
            .or_else(|| window("started_at", "duration"))
            .or_else(|| window("created_at", "prediction_window"));
        let until = until.or_else(|| time(&v["ended_at"])).unwrap_or_else(now);
        json!({"id":v["id"],"title":v["title"],"choices":choices,"until":until})
    }

    /// A poll that was read or changed. One that is long over does not count.
    pub fn set_poll(&mut self, v: &Value) {
        let running = text(&v["status"]).eq_ignore_ascii_case("active");
        if running || self.poll["id"] == v["id"] {
            self.poll = Self::asked(v, false);
            self.poll["done"] = json!(!running);
            self.over[0] = (!running).then(|| now() + RESULT)
        }
    }

    pub fn set_prediction(&mut self, v: &Value) {
        let status = text(&v["status"]).to_lowercase();
        let running = matches!(status.as_str(), "active" | "locked");
        if running || self.prediction["id"] == v["id"] {
            self.prediction = Self::asked(v, true);
            self.prediction["locked"] = json!(status != "active");
            self.prediction["right"] = match (running, &v["winning_outcome_id"]) {
                (true, _) => Value::Null,
                (_, Value::String(id)) => json!(id),
                _ => json!(""),
            };
            self.over[1] = (!running).then(|| now() + RESULT)
        }
    }

    /// Takes away results that were shown long enough. Tells when to ask again.
    pub fn tidy(&mut self) -> Option<i64> {
        for (over, what) in self
            .over
            .iter_mut()
            .zip([&mut self.poll, &mut self.prediction])
        {
            if over.is_some_and(|at| at <= now()) {
                *over = None;
                *what = Value::Null
            }
        }
        self.over.iter().flatten().min().copied()
    }

    pub fn set_ads(&mut self, v: &Value) {
        self.ads["unknown"] = json!(false);
        self.ads["next"] = json!(time(&v["next_ad_at"]));
        self.ads["snoozes"] = json!(v["snooze_count"].as_u64().unwrap_or(0))
    }

    pub fn ads_run(&mut self, since: i64, length: i64) {
        self.ads["until"] = json!(since + length);
        self.ads["length"] = json!(length)
    }

    /// The stream as it is now, None while there is none. True when another one began.
    pub fn set_stream(&mut self, live: Option<&Value>) -> bool {
        let since = live.and_then(|v| time(&v["started_at"]));
        let new = since.is_some() && since != self.stream.since;
        if new {
            self.stream = Stream::default()
        }
        if let Some(live) = live {
            let viewers = live["viewer_count"].as_u64().unwrap_or(0);
            let s = &mut self.stream;
            s.peak = s.peak.max(viewers);
            s.trail.push(viewers);
            let old = s.trail.len().saturating_sub(TRAIL);
            s.trail.drain(..old);
        }
        // The numbers of a stream stay after its end, until the next one.
        self.stream.since = since;
        new
    }

    /// Counts who followed since the stream began, from the list of the newest.
    pub fn set_followers(&mut self, newest: &Value) {
        let all = newest["data"].as_array().cloned().unwrap_or_default();
        if let Some(since) = self.stream.since {
            let new = |f: &&Value| time(&f["followed_at"]).is_some_and(|at| at >= since);
            self.stream.followers = all.iter().filter(new).count() as u64
        }
        for f in &all {
            if let Some(at) = time(&f["followed_at"]) {
                self.happened("follow", text(&f["user_name"]), 0, at)
            }
        }
    }

    pub fn mine(&self) -> Value {
        let s = &self.stream;
        let viewers = s.since.and(s.trail.last()).unwrap_or(&0);
        json!({
            "since":s.since, "viewers":viewers, "trail":s.trail,
            "followers":s.followers, "subs":s.subs, "peak":s.peak,
        })
    }

    pub fn events(&self) -> Value {
        // An empty list means that nothing happened, not that nobody asked yet.
        if self.begun || !self.events.is_empty() {
            json!(self.events)
        } else {
            Value::Null
        }
    }

    /// Adds an event, unless it is there already. The newest stands first.
    fn happened(&mut self, what: &str, name: &str, number: u64, at: i64) {
        let new = json!({"what":what,"name":name,"number":number,"at":at});
        if self.events.contains(&new) {
            return;
        }
        let place = self
            .events
            .partition_point(|e| e["at"].as_i64().unwrap_or(0) > at);
        self.events.insert(place, new);
        self.events.truncate(EVENTS)
    }

    /// A message about the person's channel. False when it means something else.
    pub fn receive(&mut self, kind: &str, e: &Value) -> bool {
        let count = |key: &str| e[key].as_u64().unwrap_or(0);
        match kind {
            "channel.follow" => {
                self.stream.followers += 1;
                let at = time(&e["followed_at"]).unwrap_or_else(now);
                self.happened("follow", somebody(e), 0, at)
            }
            // Whoever gives subscriptions gets an event of their own.
            "channel.subscribe" => {
                self.stream.subs += 1;
                if e["is_gift"] != true {
                    self.happened("sub", somebody(e), 1, now())
                }
            }
            "channel.subscription.message" => {
                self.happened("sub", somebody(e), count("cumulative_months"), now())
            }
            "channel.subscription.gift" => {
                self.happened("gift", somebody(e), count("total"), now())
            }
            "channel.cheer" => self.happened("bits", somebody(e), count("bits"), now()),
            "channel.raid" => {
                let from = text(&e["from_broadcaster_user_name"]);
                self.happened("raid", from, count("viewers"), now())
            }
            "channel.poll.begin" | "channel.poll.progress" => {
                let mut v = e.clone();
                v["status"] = json!("active");
                self.set_poll(&v)
            }
            // Twitch tells it twice: when it ends, and when its result goes away.
            "channel.poll.end" => self.set_poll(e),
            "channel.prediction.begin" | "channel.prediction.progress" => {
                let mut v = e.clone();
                v["status"] = json!("active");
                self.set_prediction(&v)
            }
            "channel.prediction.lock" => {
                let mut v = e.clone();
                v["status"] = json!("locked");
                self.set_prediction(&v)
            }
            "channel.prediction.end" => self.set_prediction(e),
            "channel.ad_break.begin" => {
                let length = &e["duration_seconds"];
                // Some messages have it as text.
                let length = length.as_i64().or_else(|| text(length).parse().ok());
                let since = time(&e["started_at"]).unwrap_or_else(now);
                self.ads_run(since, length.unwrap_or(60))
            }
            _ => return false,
        }
        true
    }
}

/// What a message about a chat means for the app. None when it is about something else.
pub fn chat(kind: &str, e: &Value) -> Option<Value> {
    let mut v = match kind {
        "channel.chat.message" => json!({"line":{
            "id":e["message_id"], "user":e["chatter_user_id"], "name":e["chatter_user_name"],
            "login":e["chatter_user_login"], "color":text(&e["color"]), "text":e["message"]["text"],
        }}),
        "channel.chat.message_delete" => json!({"gone":e["message_id"]}),
        "channel.chat.clear_user_messages" => json!({"silenced":e["target_user_id"]}),
        "channel.chat.clear" => json!({"cleared":true}),
        _ => return None,
    };
    v["channel"] = e["broadcaster_user_login"].clone();
    Some(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_happened_stands_in_order() {
        let mut f = Feed::default();
        f.set_followers(&json!({"data":[
            {"user_name":"b","followed_at":"2026-12-26T10:05:00Z"},
            {"user_name":"a","followed_at":"2026-12-26T10:00:00Z"},
        ]}));
        f.receive(
            "channel.raid",
            &json!({"from_broadcaster_user_name":"c","viewers":42}),
        );
        // The same follower again, this time as a message.
        let again = json!({"user_name":"b","followed_at":"2026-12-26T10:05:00Z"});
        f.receive("channel.follow", &again);
        f.receive(
            "channel.cheer",
            &json!({"is_anonymous":true,"user_name":null,"bits":5}),
        );
        let names: Vec<_> = f.events.iter().map(|e| text(&e["name"])).collect();
        assert!(names.contains(&"c") && names.contains(&"Somebody"));
        assert_eq!(names[2..], ["b", "a"]);
    }

    #[test]
    fn a_stream_counts_from_its_start() {
        let mut f = Feed::default();
        let live = |viewers| json!({"started_at":"2026-12-26T10:00:00Z","viewer_count":viewers});
        assert!(f.set_stream(Some(&live(5))));
        assert!(!f.set_stream(Some(&live(9))) && !f.set_stream(Some(&live(7))));
        f.set_followers(&json!({"data":[
            {"user_name":"b","followed_at":"2026-12-26T10:05:00Z"},
            {"user_name":"a","followed_at":"2026-12-26T09:00:00Z"},
        ]}));
        f.receive("channel.follow", &json!({"user_name":"c"}));
        f.receive(
            "channel.subscribe",
            &json!({"user_name":"c","is_gift":true}),
        );
        let mine = f.mine();
        assert_eq!(mine["trail"], json!([5, 9, 7]));
        assert_eq!(
            [&mine["peak"], &mine["followers"], &mine["subs"]],
            [&json!(9), &json!(2), &json!(1)]
        );
        // A gift is told by whoever gave it.
        assert!(!f.events.iter().any(|e| e["what"] == "sub"));
        f.set_stream(None);
        assert_eq!(
            (&f.mine()["viewers"], &f.mine()["peak"]),
            (&json!(0), &json!(9))
        );
        let next = json!({"started_at":"2026-12-27T10:00:00Z","viewer_count":1});
        assert!(f.set_stream(Some(&next)) && f.mine()["peak"] == 1);
    }

    #[test]
    fn a_poll_from_start_to_end() {
        let mut f = Feed::default();
        // One from yesterday is over.
        f.set_poll(&json!({"id":"old","status":"COMPLETED","choices":[]}));
        assert!(f.poll.is_null());
        f.set_poll(
            &json!({"id":"p","title":"A?","status":"ACTIVE","duration":60,
            "started_at":"2026-12-26T10:00:00Z","choices":[{"id":"1","title":"x","votes":2}]}),
        );
        assert_eq!(f.poll["until"], 1_798_279_260);
        f.receive(
            "channel.poll.end",
            &json!({"id":"p","title":"A?","status":"completed","ended_at":"2026-12-26T10:00:40Z",
                "choices":[{"id":"1","title":"x","votes":4}]}),
        );
        assert!(f.poll["done"] == true && f.poll["choices"][0]["count"] == 4);
        assert!(f.tidy().is_some() && !f.poll.is_null());
        f.over[0] = Some(now());
        assert!(f.tidy().is_none() && f.poll.is_null());
    }

    #[test]
    fn a_prediction_from_start_to_end() {
        let mut f = Feed::default();
        let v = json!({"id":"p","title":"A?","locks_at":"2026-12-26T10:00:00Z",
            "outcomes":[{"id":"1","title":"Yes","channel_points":300},{"id":"2","title":"No"}]});
        f.receive("channel.prediction.begin", &v);
        assert!(f.prediction["locked"] == false && f.prediction["choices"][0]["count"] == 300);
        f.receive("channel.prediction.lock", &v);
        assert!(f.prediction["locked"] == true && f.prediction["right"].is_null());
        let mut end = v.clone();
        end["status"] = json!("resolved");
        end["winning_outcome_id"] = json!("2");
        f.receive("channel.prediction.end", &end);
        assert_eq!(f.prediction["right"], "2");
        end["status"] = json!("canceled");
        end["winning_outcome_id"] = Value::Null;
        f.set_prediction(&end);
        assert_eq!(f.prediction["right"], "");
    }

    #[test]
    fn ads_are_planned_and_run() {
        let mut f = Feed::default();
        f.set_ads(&json!({"next_ad_at":1_798_279_200,"snooze_count":3}));
        let begun = json!({"duration_seconds":"90","started_at":"2026-12-26T10:00:00Z"});
        assert!(f.receive("channel.ad_break.begin", &begun));
        assert_eq!(
            f.ads,
            json!({"next":1_798_279_200,"snoozes":3,"until":1_798_279_290,"length":90,"unknown":false})
        );
        f.set_ads(&json!({"next_ad_at":0,"snooze_count":0}));
        assert!(f.ads["next"].is_null() && f.ads["length"] == 90);
    }

    #[test]
    fn a_chat_in_the_form_of_the_app() {
        let said = chat(
            "channel.chat.message",
            &json!({"broadcaster_user_login":"kim","message_id":"m","chatter_user_id":"7",
                "chatter_user_name":"Pip","chatter_user_login":"pip","color":"","message":{"text":"hi"}}),
        );
        let line = json!({"id":"m","user":"7","name":"Pip","login":"pip","color":"","text":"hi"});
        assert_eq!(said, Some(json!({"channel":"kim","line":line})));
        assert!(chat("channel.follow", &json!({})).is_none());
    }
}
