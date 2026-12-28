//! What the buttons of the widgets ask for.
use super::*;
use api::{is_id, is_mac};

impl Worker {
    pub(crate) fn act(&mut self, op: &str, m: &Value) {
        let Some(api) = self.api.clone() else { return };
        let done = self.carry_out(&api, op, m);
        if let Err(why) = done {
            let text = match why {
                Why::Lost | Why::Changed => t!("player-unifi-lost"),
                // The key may read but not change.
                Why::Refused => t!("player-unifi-not-allowed"),
                Why::Not => t!("player-unifi-refused"),
            };
            self.refuse(m, text);
            if matches!(why, Why::Lost | Why::Changed) {
                self.failed(why)
            }
        }
    }

    /// Says why an order was not carried out.
    pub(crate) fn refuse(&self, m: &Value, why: &str) {
        self.say("note", json!(why));
        // The app showed what it expected to happen.
        self.say("undo", m["id"].clone())
    }

    fn carry_out(&mut self, api: &Api, op: &str, m: &Value) -> Result<(), Why> {
        let id = m["id"].as_str().unwrap_or_default();
        if let Some(cmd) = steers(op) {
            // Nobody could take that back.
            if !is_mac(id) || op == "block" && self.me.as_deref() == Some(id) {
                return Err(Why::Not);
            }
            api.steer(cmd, id)?;
            for what in ["blocked", "clients", "traffic"] {
                self.soon(what)
            }
            return Ok(());
        }
        if op != "code" && !is_id(id) {
            return Err(Why::Not);
        }
        match op {
            "restart" => {
                api.post(
                    &format!("/devices/{id}/actions"),
                    &json!({"action":"RESTART"}),
                )?;
            }
            "power" => {
                let port = m["port"].as_u64().ok_or(Why::Not)?;
                let path = format!("/devices/{id}/interfaces/ports/{port}/actions");
                api.post(&path, &json!({"action":"POWER_CYCLE"}))?;
            }
            "code" => {
                let minutes = m["minutes"].as_u64().ok_or(Why::Not)?;
                let new = json!({"count":1,"name":shape::NAME,"timeLimitMinutes":minutes});
                let made = api.post("/hotspot/vouchers", &new)?;
                let made = made["vouchers"].as_array().cloned().unwrap_or_default();
                self.show("code", shape::code(&made))
            }
            "light" => {
                api.light(id, m["on"] == true)?;
                // Nobody would take it out of the list otherwise, and the worker would not rest.
                if self.wants.cameras {
                    self.after("cameras", Duration::from_secs(1))
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Reads something again that is read anyway. The console needs a moment for it.
    fn soon(&mut self, what: &'static str) {
        if self.due.contains_key(what) {
            self.after(what, Duration::from_secs(2))
        }
    }
}

/// What the console calls an order about one device.
fn steers(op: &str) -> Option<&'static str> {
    match op {
        "kick" => Some("kick-sta"),
        "block" => Some("block-sta"),
        "allow" => Some("unblock-sta"),
        _ => None,
    }
}
