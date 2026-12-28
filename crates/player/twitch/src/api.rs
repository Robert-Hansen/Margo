//! Requests to Twitch, and the permission that they need. The person signs in on the page of
//! Twitch, so Margo never sees a password.
use reqwest::{Method, Url, blocking::Client};
use serde_json::{Value, json};
use std::time::{Duration, Instant};

/// What Margo may do for the person. The page of Twitch lists it before they agree.
const SCOPES: &str = "user:read:follows user:read:chat user:write:chat \
    moderator:read:followers moderator:manage:chat_messages moderator:manage:banned_users \
    channel:read:subscriptions bits:read clips:edit channel:manage:broadcast \
    channel:manage:polls channel:manage:predictions channel:read:ads channel:manage:ads \
    channel:edit:commercial channel:manage:raids";
/// Renew the permission when it has less than this left, in seconds.
const RENEW: i64 = 300;
/// Only this page is ever opened to sign in.
const PAGE: &str = "https://www.twitch.tv/";

/// Where the parts of Twitch are. Tests have their own.
#[derive(Clone)]
pub struct Places {
    pub id: String,
    pub api: String,
    pub socket: String,
}

impl Default for Places {
    fn default() -> Self {
        Self {
            id: "https://id.twitch.tv/oauth2/".into(),
            api: "https://api.twitch.tv/helix/".into(),
            socket: "wss://eventsub.wss.twitch.tv/ws".into(),
        }
    }
}

/// The safe place for the permission.
#[derive(Clone, Copy)]
pub struct Store {
    /// An error means that the password store does not open.
    pub load: fn() -> Result<Option<String>, ()>,
    pub save: fn(&str),
    pub clear: fn(),
}

#[derive(Debug, PartialEq)]
pub enum Why {
    /// The person has to sign in once more.
    Expired,
    Offline,
    /// Twitch said no, with the number of the answer and its reason.
    Refused(u16, String),
}

#[derive(Clone, PartialEq, Debug)]
pub struct Permit {
    access: String,
    refresh: String,
    until: i64,
}

impl Permit {
    fn read(text: &str) -> Option<Self> {
        let v: Value = serde_json::from_str(text).ok()?;
        Some(Self {
            access: v["access"].as_str()?.into(),
            refresh: v["refresh"].as_str()?.into(),
            until: v["until"].as_i64()?,
        })
    }

    fn text(&self) -> String {
        json!({"access":self.access,"refresh":self.refresh,"until":self.until}).to_string()
    }

    /// From the answer of Twitch.
    fn given(v: &Value) -> Option<Self> {
        Some(Self {
            access: v["access_token"].as_str()?.into(),
            refresh: v["refresh_token"].as_str()?.into(),
            until: now() + v["expires_in"].as_i64()?,
        })
    }
}

/// What the person enters on the page of Twitch, and what Margo asks with meanwhile.
pub struct Code {
    device: String,
    pub user: String,
    pub link: String,
    pub every: Duration,
    pub until: Instant,
}

pub fn now() -> i64 {
    chrono::Utc::now().timestamp()
}

/// Seconds since 1970, from a number or a written time. Twitch uses both.
pub fn time(v: &Value) -> Option<i64> {
    if let Some(n) = v.as_i64() {
        return (n > 0).then_some(n);
    }
    let at = chrono::DateTime::parse_from_rfc3339(v.as_str()?).ok()?;
    Some(at.timestamp())
}

pub struct Api {
    app: String,
    places: Places,
    client: Client,
    store: Store,
    permit: Option<Permit>,
}

impl Api {
    pub fn new(app: &str, places: Places, store: Store) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(12))
            .redirect(reqwest::redirect::Policy::none())
            .build();
        Self {
            app: app.into(),
            places,
            client: client.unwrap_or_default(),
            store,
            permit: None,
        }
    }

    /// Whether there is a permission. A store that did not open is asked once more each time.
    pub fn signed_in(&mut self) -> Result<bool, ()> {
        if self.permit.is_none() {
            self.permit = (self.store.load)()?.and_then(|t| Permit::read(&t))
        }
        Ok(self.permit.is_some())
    }

    /// The answer to a form for the sign-in, with its number.
    fn form(&self, path: &str, form: &[(&str, &str)]) -> Result<(u16, Value), Why> {
        let mut body = Url::parse(&self.places.id).map_err(|_| Why::Offline)?;
        body.query_pairs_mut()
            .append_pair("client_id", &self.app)
            .extend_pairs(form);
        let reply = self
            .client
            .post(format!("{}{path}", self.places.id))
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(body.query().unwrap_or_default().to_owned())
            .send()
            .map_err(|_| Why::Offline)?;
        let status = reply.status();
        if status.is_server_error() || status == 429 {
            return Err(Why::Offline);
        }
        Ok((status.as_u16(), reply.json().unwrap_or_default()))
    }

    pub fn code(&self) -> Result<Code, Why> {
        let (status, v) = self.form("device", &[("scopes", SCOPES)])?;
        let text = |key: &str| v[key].as_str().map(str::to_owned);
        let code = || {
            Some(Code {
                device: text("device_code")?,
                user: text("user_code")?,
                link: text("verification_uri").filter(|l| l.starts_with(PAGE))?,
                every: Duration::from_secs(v["interval"].as_u64().unwrap_or(5).clamp(1, 60)),
                until: Instant::now()
                    + Duration::from_secs(v["expires_in"].as_u64()?.clamp(60, 3600)),
            })
        };
        code().ok_or_else(|| refusal(status, &v))
    }

    /// Whether the person agreed by now.
    pub fn agreed(&mut self, code: &Code) -> Result<bool, Why> {
        let (status, v) = self.form(
            "token",
            &[
                ("scopes", SCOPES),
                ("device_code", &code.device),
                ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
            ],
        )?;
        if let Some(permit) = Permit::given(&v) {
            self.keep(permit);
            return Ok(true);
        }
        match v["message"].as_str() {
            Some("authorization_pending" | "slow_down") => Ok(false),
            _ => Err(refusal(status, &v)),
        }
    }

    fn keep(&mut self, permit: Permit) {
        (self.store.save)(&permit.text());
        self.permit = Some(permit)
    }

    /// Each permission can be renewed only once, so the new one is saved right away.
    fn renew(&mut self) -> Result<(), Why> {
        let old = self.permit.clone().ok_or(Why::Expired)?;
        let form = [
            ("grant_type", "refresh_token"),
            ("refresh_token", old.refresh.as_str()),
        ];
        let (_, v) = self.form("token", &form)?;
        let Some(new) = Permit::given(&v) else {
            self.drop();
            return Err(Why::Expired);
        };
        self.keep(new);
        Ok(())
    }

    fn drop(&mut self) {
        self.permit = None;
        (self.store.clear)()
    }

    /// Tells Twitch that Margo gives the permission back, and forgets it.
    pub fn forget(&mut self) {
        let _ = self.signed_in();
        if let Some(permit) = self.permit.clone() {
            let _ = self.form("revoke", &[("token", &permit.access)]);
        }
        self.drop()
    }

    /// Whether the permission still counts. Twitch wants this asked every hour.
    pub fn valid(&mut self) -> Result<(), Why> {
        for renewed in [false, true] {
            let permit = self.permit.as_ref().ok_or(Why::Expired)?;
            let reply = self
                .client
                .get(format!("{}validate", self.places.id))
                .header("Authorization", format!("OAuth {}", permit.access))
                .send()
                .map_err(|_| Why::Offline)?;
            match reply.status().as_u16() {
                200 => return Ok(()),
                401 if !renewed => self.renew()?,
                401 => return Err(Why::Expired),
                _ => return Err(Why::Offline),
            }
        }
        Err(Why::Expired)
    }

    fn send(
        &self,
        method: &Method,
        path: &str,
        query: &[(&str, &str)],
        body: Option<&Value>,
    ) -> Result<(u16, Value), Why> {
        let permit = self.permit.as_ref().ok_or(Why::Expired)?;
        let mut url =
            Url::parse(&format!("{}{path}", self.places.api)).map_err(|_| Why::Offline)?;
        if !query.is_empty() {
            url.query_pairs_mut().extend_pairs(query);
        }
        let mut request = self
            .client
            .request(method.clone(), url)
            .header("Client-Id", &self.app)
            .bearer_auth(&permit.access);
        if let Some(body) = body {
            request = request.json(body)
        }
        let reply = request.send().map_err(|_| Why::Offline)?;
        let status = reply.status();
        if status.is_server_error() {
            return Err(Why::Offline);
        }
        Ok((status.as_u16(), reply.json().unwrap_or_default()))
    }

    pub fn call(
        &mut self,
        method: &Method,
        path: &str,
        query: &[(&str, &str)],
        body: Option<&Value>,
    ) -> Result<Value, Why> {
        if self
            .permit
            .as_ref()
            .is_some_and(|p| p.until < now() + RENEW)
        {
            self.renew()?
        }
        let mut reply = self.send(method, path, query, body)?;
        if reply.0 == 401 {
            self.renew()?;
            reply = self.send(method, path, query, body)?
        }
        match reply {
            (200..300, v) => Ok(v),
            (status, v) => Err(refusal(status, &v)),
        }
    }

    pub fn get(&mut self, path: &str, query: &[(&str, &str)]) -> Result<Value, Why> {
        self.call(&Method::GET, path, query, None)
    }

    pub fn socket(&self) -> String {
        format!("{}?keepalive_timeout_seconds=30", self.places.socket)
    }

    /// Whether an address that a message named is still the same service.
    pub fn is_socket(&self, url: &str) -> bool {
        url.starts_with(&self.places.socket)
    }
}

fn refusal(status: u16, v: &Value) -> Why {
    Why::Refused(status, v["message"].as_str().unwrap_or_default().into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_are_read_in_both_forms() {
        assert_eq!(time(&json!("2026-12-26T10:00:00Z")), Some(1_798_279_200));
        assert_eq!(time(&json!(1_798_279_200)), Some(1_798_279_200));
        for none in [json!(0), json!(""), Value::Null] {
            assert_eq!(time(&none), None);
        }
    }

    #[test]
    fn a_permission_survives_the_store() {
        let permit = Permit::given(
            &json!({"access_token":"a","refresh_token":"b","expires_in":14_000,"scope":[]}),
        );
        let permit = permit.unwrap();
        assert_eq!(Permit::read(&permit.text()), Some(permit));
        assert_eq!(Permit::read("{}"), None);
    }
}
