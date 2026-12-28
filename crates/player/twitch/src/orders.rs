//! What the buttons ask for.
use super::*;
use margo_player_engine::t;
use reqwest::Method;

/// How long somebody may not write after a time-out, in seconds.
const QUIET: u64 = 600;
/// How long a raid waits on Twitch before the viewers go.
const RAID: i64 = 90;

impl Worker {
    fn do_it(
        &mut self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: Option<&Value>,
    ) -> Result<Value, Why> {
        let api = self.api.as_mut().ok_or(Why::Expired)?;
        api.call(&method, path, query, body)
    }

    fn note(&self, text: &str) {
        self.say("note", json!(text))
    }

    /// Says why something was not done.
    pub(crate) fn explain(&self, why: &Why) {
        let text = match why {
            Why::Expired => return,
            Why::Offline => t!("player-twitch-offline"),
            Why::Refused(401 | 403, _) => t!("player-twitch-not-allowed"),
            Why::Refused(404, _) => t!("player-twitch-not-live"),
            Why::Refused(429, _) => t!("player-twitch-too-soon"),
            Why::Refused(..) => t!("player-twitch-refused"),
        };
        self.note(text)
    }

    pub(crate) fn act(&mut self, op: &str, m: &Value) -> Result<(), Why> {
        let me = self.me.clone().unwrap_or_default();
        let id = me.id.as_str();
        let mine = [("broadcaster_id", id)];
        let text = |key: &str| m[key].as_str().unwrap_or_default();
        match op {
            "say" => self.write(&me, text("channel"), text("text"), m["reply"].as_str())?,
            "delete" => {
                let query = [
                    ("broadcaster_id", id),
                    ("moderator_id", id),
                    ("message_id", text("message")),
                ];
                // Without a message Twitch would clear the whole chat.
                if !text("message").is_empty() {
                    self.do_it(Method::DELETE, "moderation/chat", &query, None)?;
                }
            }
            "timeout" => {
                let query = [("broadcaster_id", id), ("moderator_id", id)];
                let body = json!({"data":{"user_id":text("user"),"duration":QUIET}});
                self.do_it(Method::POST, "moderation/bans", &query, Some(&body))?;
            }
            "clip" => {
                self.do_it(Method::POST, "clips", &mine, None)?;
                self.note(t!("player-twitch-clip"))
            }
            "marker" => {
                let body = json!({"user_id":id});
                self.do_it(Method::POST, "streams/markers", &[], Some(&body))?;
                self.note(t!("player-twitch-marker"))
            }
            "poll" => {
                let choices = titles(&m["answers"]);
                let body = json!({"broadcaster_id":id,"title":text("title"),"choices":choices,
                    "duration":m["seconds"]});
                let v = self.do_it(Method::POST, "polls", &[], Some(&body))?;
                self.feed.set_poll(&v["data"][0]);
                self.share()
            }
            "end-poll" => {
                let poll = self.feed.poll["id"].clone();
                let body = json!({"broadcaster_id":id,"id":poll,"status":"TERMINATED"});
                let v = self.do_it(Method::PATCH, "polls", &[], Some(&body))?;
                self.feed.set_poll(&v["data"][0]);
                self.share()
            }
            "predict" => {
                let outcomes = titles(&m["answers"]);
                let body = json!({"broadcaster_id":id,"title":text("title"),"outcomes":outcomes,
                    "prediction_window":m["seconds"]});
                let v = self.do_it(Method::POST, "predictions", &[], Some(&body))?;
                self.feed.set_prediction(&v["data"][0]);
                self.share()
            }
            "lock" | "resolve" | "refund" => {
                let mut body = json!({"broadcaster_id":id,"id":self.feed.prediction["id"]});
                body["status"] = json!(match op {
                    "lock" => "LOCKED",
                    "refund" => "CANCELED",
                    _ => "RESOLVED",
                });
                if op == "resolve" {
                    body["winning_outcome_id"] = m["choice"].clone()
                }
                let v = self.do_it(Method::PATCH, "predictions", &[], Some(&body))?;
                self.feed.set_prediction(&v["data"][0]);
                self.share()
            }
            "snooze" => {
                let v = self.do_it(Method::POST, "channels/ads/schedule/snooze", &mine, None)?;
                self.feed.set_ads(&v["data"][0]);
                self.share()
            }
            "ad" => {
                let length = m["seconds"].as_i64().unwrap_or(60);
                let body = json!({"broadcaster_id":id,"length":length});
                let v = self.do_it(Method::POST, "channels/commercial", &[], Some(&body))?;
                let length = v["data"][0]["length"].as_i64().unwrap_or(length);
                self.feed.ads_run(api::now(), length);
                self.share()
            }
            "raid" => {
                let query = [
                    ("from_broadcaster_id", id),
                    ("to_broadcaster_id", text("channel")),
                ];
                self.do_it(Method::POST, "raids", &query, None)?;
                self.show("raid", json!({"name":text("name"),"at":api::now() + RAID}))
            }
            "stay" => {
                self.do_it(Method::DELETE, "raids", &mine, None)?;
                self.show("raid", Value::Null)
            }
            _ => {}
        }
        Ok(())
    }

    fn write(
        &mut self,
        me: &Me,
        channel: &str,
        text: &str,
        reply: Option<&str>,
    ) -> Result<(), Why> {
        let login = if channel.is_empty() {
            &me.login
        } else {
            channel
        };
        let to = self.known.get(login).map(|u| u["id"].clone());
        let Some(to) = to.filter(Value::is_string) else {
            self.note(t!("player-twitch-not-sent"));
            return Ok(());
        };
        let mut body = json!({"broadcaster_id":to,"sender_id":me.id,"message":text});
        if let Some(reply) = reply {
            body["reply_parent_message_id"] = json!(reply)
        }
        let v = self.do_it(Method::POST, "chat/messages", &[], Some(&body))?;
        let sent = &v["data"][0];
        if sent["is_sent"] == false {
            let why = &sent["drop_reason"];
            match why["code"].as_str() {
                Some("user_timed_out") => self.bar(login, "timeout"),
                Some("user_banned") => self.bar(login, "banned"),
                _ => {
                    let text = why["message"].as_str();
                    self.note(text.unwrap_or(t!("player-twitch-not-sent")))
                }
            }
        }
        Ok(())
    }
}

fn titles(answers: &Value) -> Vec<Value> {
    let all = answers.as_array().into_iter().flatten();
    all.map(|a| json!({"title":a})).collect()
}
