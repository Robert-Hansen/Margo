//! The sign-in window and what keeps a sign-in working. Google replaces parts of a
//! login within the hour, which only its own pages can do. So each sign-in has a
//! browser profile, and a hidden window visits YouTube Music with it when the login
//! lapses. Nothing sensitive goes over the UI pipe.
use super::{Message, Unverified, Verified, api};
use margo_player_engine::{id, t};
use serde_json::json;
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc,
        mpsc::{Receiver, Sender, TryRecvError, channel},
    },
    thread,
    time::{Duration, Instant, SystemTime},
};
use tao::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopWindowTarget},
    window::WindowBuilder,
};
use wry::{WebContext, WebView, WebViewBuilder};

const SIGN_IN: &str = "https://accounts.google.com/ServiceLogin?service=youtube&continue=https%3A%2F%2Fmusic.youtube.com%2F";

pub enum Request {
    Open,
    /// Renew a saved session. The number returns with the answer.
    Renew(u64, Session),
    /// Close every window and erase the profiles, including this one.
    Forget(Option<PathBuf>),
    Blocked(tao::window::WindowId),
    Quit,
}

fn trusted(url: String) -> bool {
    let Ok(url) = reqwest::Url::parse(&url) else {
        return false;
    };
    url.scheme() == "https"
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
        && matches!(
            url.host_str(),
            Some(
                "music.youtube.com"
                    | "accounts.google.com"
                    | "www.google.com"
                    | "youtube.com"
                    | "accounts.youtube.com"
                    | "consent.google.com"
                    | "consent.youtube.com"
                    | "www.youtube.com"
            )
        )
}

fn connect(view: &WebView, profile: &Path) -> Option<Session> {
    // This profile was created only for this sign-in. Take nothing but what
    // the music service itself would receive.
    let session = view
        .cookies_for_url(api::ORIGIN)
        .ok()?
        .into_iter()
        .map(|c| format!("{}={}", c.name(), c.value()))
        .collect::<Vec<_>>()
        .join("; ");
    let session = Session {
        cookie: session,
        page: None,
        profile: Some(profile.into()),
    };
    session.client().map(|_| session)
}

/// What the credential store keeps. Older versions saved the bare cookie.
#[derive(Clone, PartialEq)]
pub(super) struct Session {
    pub cookie: String,
    /// The brand channel in use. None is the account's own channel.
    pub page: Option<String>,
    /// The browser profile that can renew this login. Older versions had none.
    pub profile: Option<PathBuf>,
}

impl Session {
    pub fn read(saved: &str) -> Self {
        Self::read_in(saved, &folder())
    }

    fn read_in(saved: &str, folder: &Path) -> Self {
        serde_json::from_str::<serde_json::Value>(saved)
            .ok()
            .and_then(|v| {
                Some(Self {
                    cookie: v["cookie"].as_str()?.into(),
                    page: v["page"].as_str().map(str::to_owned),
                    profile: v["profile"].as_str().map(|name| folder.join(name)),
                })
            })
            .unwrap_or_else(|| Self {
                cookie: saved.into(),
                page: None,
                profile: None,
            })
    }

    /// Saves only the name of the profile, because the settings folder may move.
    pub fn write(&self) -> String {
        let profile = self.profile.as_ref().and_then(|p| p.file_name()?.to_str());
        json!({"cookie":self.cookie,"page":self.page,"profile":profile}).to_string()
    }

    fn auth(&self) -> Option<ytmusic_api::BrowserAuth> {
        let mut headers = json!({"cookie":self.cookie,"x-goog-authuser":"0"});
        if let Some(page) = &self.page {
            headers["x-goog-pageid"] = json!(page);
        }
        ytmusic_api::BrowserAuth::from_json_str(&headers.to_string()).ok()
    }

    /// Sign a request to YouTube itself, outside the music service's own calls.
    pub fn sign(
        &self,
        request: reqwest::blocking::RequestBuilder,
    ) -> Option<reqwest::blocking::RequestBuilder> {
        let auth = self.auth()?;
        let request = request
            .header("Cookie", auth.cookie())
            .header("Authorization", auth.authorization())
            .header("Origin", auth.origin())
            .header("X-Goog-AuthUser", "0");
        Some(match &self.page {
            Some(page) => request.header("X-Goog-PageId", page),
            None => request,
        })
    }

    pub fn client(&self) -> Option<Arc<ytmusic_api::InnerTubeClient>> {
        ytmusic_api::InnerTubeClient::new(self.auth()?)
            .ok()
            .map(Arc::new)
    }
}

const FOLDER: &str = "music-login";
const PREFIX: &str = "login-";

/// Where the profiles are, inside the settings folder in use.
fn folder() -> PathBuf {
    std::env::current_dir().unwrap_or_default().join(FOLDER)
}

/// Every sign-in starts with an empty profile, like a private window does.
fn new_profile() -> Option<PathBuf> {
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .ok()?;
    Some(folder().join(format!("{PREFIX}{}", now.as_millis())))
}

/// Whether this path is a profile made here, so that nothing else is ever erased.
fn is_profile(path: &Path) -> bool {
    let name = |p: Option<&Path>| Some(p?.file_name()?.to_str()?.to_owned());
    name(Some(path)).is_some_and(|n| n.starts_with(PREFIX))
        && name(path.parent()).as_deref() == Some(FOLDER)
}

/// Erase profiles in the background. The browser holds on to its files for a moment
/// after its window closed.
fn erase(profiles: Vec<PathBuf>) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        for _ in 0..40 {
            let left = profiles
                .iter()
                .filter(|p| is_profile(p) && p.exists() && std::fs::remove_dir_all(p).is_err());
            if left.count() == 0 {
                break;
            }
            thread::sleep(Duration::from_millis(500));
        }
        // Fails while another profile is inside, which is right.
        if let Some(folder) = profiles
            .iter()
            .find(|p| is_profile(p))
            .and_then(|p| p.parent())
        {
            let _ = std::fs::remove_dir(folder);
        }
    })
}

/// Erase every profile in this folder except the one in use.
pub(super) fn sweep(keep: Option<&Path>) -> thread::JoinHandle<()> {
    sweep_in(&folder(), keep)
}

fn sweep_in(folder: &Path, keep: Option<&Path>) -> thread::JoinHandle<()> {
    let found = std::fs::read_dir(folder).into_iter().flatten().flatten();
    erase(
        found
            .map(|f| folder.join(f.file_name()))
            .filter(|p| Some(p.as_path()) != keep)
            .collect(),
    )
}

const POLL: Duration = Duration::from_millis(750);
const TIMEOUT: Duration = Duration::from_secs(300);

/// Opens the sign-in page. With `visible` off nothing shows and nothing takes focus.
fn window(
    target: &EventLoopWindowTarget<Request>,
    profile: &Path,
    visible: bool,
    blocked: impl Fn(tao::window::WindowId) + 'static,
) -> Option<(WebView, tao::window::Window)> {
    let win = WindowBuilder::new()
        .with_title(t!("player-sign-in-title"))
        .with_inner_size(tao::dpi::LogicalSize::new(560., 760.))
        .with_visible(visible)
        .with_focused(visible)
        .build(target)
        .ok()?;
    let id = win.id();
    let mut context = WebContext::new(Some(profile.into()));
    let b = WebViewBuilder::new_with_web_context(&mut context)
        .with_focused(visible)
        .with_navigation_handler(move |url| {
            let allowed = trusted(url);
            if !allowed {
                blocked(id);
            }
            allowed
        })
        .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
        .with_url(SIGN_IN);
    #[cfg(any(windows, target_os = "macos"))]
    let web = b.build(&win).ok()?;
    #[cfg(target_os = "linux")]
    let web = {
        use tao::platform::unix::WindowExtUnix;
        use wry::WebViewBuilderExtUnix;

        b.build_gtk(win.default_vbox()?).ok()?
    };
    Some((web, win))
}

type Checked = Receiver<Result<Box<Verified>, Unverified>>;

/// A hidden visit to YouTube Music that brings a lapsed login up to date.
struct Renewal {
    view: WebView,
    _win: tao::window::Window,
    epoch: u64,
    session: Session,
    next: Instant,
    deadline: Instant,
    /// Since when the page has been at its current stop.
    arrived: Option<(Stop, Instant)>,
    pending: Option<Checked>,
    last: Unverified,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Stop {
    /// Google let the visit through to YouTube Music.
    Music,
    /// Google wants a password again.
    Password,
}

fn stop(url: &str) -> Option<Stop> {
    let url = reqwest::Url::parse(url).ok()?;
    match url.host_str()? {
        "music.youtube.com" => Some(Stop::Music),
        "accounts.google.com" if url.path().contains("/signin/") => Some(Stop::Password),
        _ => None,
    }
}

impl Renewal {
    fn open(target: &EventLoopWindowTarget<Request>, epoch: u64, session: Session) -> Option<Self> {
        let profile = session.profile.clone().filter(|p| p.is_dir())?;
        let (view, _win) = window(target, &profile, false, |_| ())?;
        let now = Instant::now();
        Some(Self {
            view,
            _win,
            epoch,
            session,
            next: now + POLL,
            deadline: now + Duration::from_secs(40),
            arrived: None,
            pending: None,
            last: Unverified::Offline,
        })
    }

    /// The answer, once there is one.
    fn poll(
        &mut self,
        now: Instant,
        queue: &Sender<Message>,
    ) -> Option<Result<Box<Verified>, Unverified>> {
        if now < self.next {
            return None;
        }
        self.next = now + POLL;
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(Ok(user)) => return Some(Ok(user)),
                Err(TryRecvError::Empty) if now < self.deadline => return None,
                other => {
                    if let Ok(Err(reason)) = other {
                        self.last = reason;
                    }
                    self.pending = None;
                    self.next = now + Duration::from_secs(3);
                }
            }
        }
        if now >= self.deadline {
            return Some(Err(self.last));
        }
        let at = self.view.url().ok().and_then(|url| stop(&url));
        if self.arrived.map(|a| a.0) != at {
            self.arrived = at.map(|stop| (stop, now));
        }
        let (stop, since) = self.arrived?;
        let stayed = now.duration_since(since);
        if stop == Stop::Password && stayed >= Duration::from_secs(6) {
            return Some(Err(Unverified::Refused));
        }
        if stop == Stop::Music
            && stayed >= Duration::from_secs(1)
            && self.pending.is_none()
            && let Some(new) = connect(&self.view, self.session.profile.as_deref()?)
        {
            let (send, receive) = channel();
            self.pending = Some(receive);
            let session = Session {
                page: self.session.page.clone(),
                ..new
            };
            let _ = queue.send(Message::Verify(session, send));
        }
        None
    }
}

struct Attempt {
    view: WebView,
    win: tao::window::Window,
    next: Instant,
    deadline: Instant,
    returned: Option<Instant>,
    blocked: bool,
    pending: Option<Checked>,
    tries: u8,
    profile: PathBuf,
    signed_in: bool,
}

impl Attempt {
    /// Gives nothing as soon as one step fails.
    fn open(
        target: &EventLoopWindowTarget<Request>,
        proxy: &tao::event_loop::EventLoopProxy<Request>,
    ) -> Option<Self> {
        let profile = new_profile()?;
        let sender = proxy.clone();
        let (view, win) = window(target, &profile, true, move |id| {
            let _ = sender.send_event(Request::Blocked(id));
        })?;
        let now = Instant::now();
        Some(Self {
            view,
            win,
            next: now + POLL,
            deadline: now + TIMEOUT,
            returned: None,
            blocked: false,
            pending: None,
            tries: 0,
            profile,
            signed_in: false,
        })
    }

    /// Close the window. Keep its profile only if it is signed in now.
    fn close(self) {
        let Self {
            view,
            win,
            profile,
            signed_in,
            ..
        } = self;
        drop((view, win));
        if signed_in {
            sweep(Some(&profile));
        } else {
            erase(vec![profile]);
        }
    }

    fn poll(&mut self, now: Instant, queue: &Sender<Message>) -> bool {
        if now < self.next {
            return false;
        }
        self.next = now + POLL;
        // A service session may be ready even if the approval page never navigates.
        // Only ask the isolated view about the music origin. The worker must
        // still verify the account before publishing a signed-in state.
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(Ok(user)) => {
                    self.signed_in = true;
                    let _ = queue.send(Message::Verified(user));
                    return true;
                }
                Err(TryRecvError::Empty) if now < self.deadline => return false,
                _ => {
                    self.pending = None;
                    if self.tries >= 3 || now >= self.deadline {
                        failed(queue, id!("player-not-verified"));
                        return true;
                    }
                    self.next = now + Duration::from_secs(2);
                    return false;
                }
            }
        }
        if now < self.deadline
            && let Some(client) = connect(&self.view, &self.profile)
        {
            let (send, receive) = channel();
            self.win.set_title(t!("player-verifying"));
            self.pending = Some(receive);
            self.tries += 1;
            let _ = queue.send(Message::Verify(client, send));
            return false;
        }
        if self
            .view
            .url()
            .is_ok_and(|url| url.starts_with("https://music.youtube.com/"))
        {
            self.returned.get_or_insert(now);
        } else {
            self.returned = None;
        }
        if self.blocked {
            failed(queue, id!("player-redirect"));
        } else if self
            .returned
            .is_some_and(|t| now.duration_since(t) >= Duration::from_secs(15))
        {
            failed(queue, id!("player-no-account"));
        } else if now >= self.deadline {
            failed(queue, id!("player-sign-in-timeout"));
        } else {
            return false;
        }
        true
    }
}

pub fn run() {
    let events = EventLoopBuilder::<Request>::with_user_event().build();
    let proxy = events.create_proxy();
    let queue = super::start(proxy.clone());
    let mut login: Option<Attempt> = None;
    let mut renewal: Option<Renewal> = None;
    let give_up = {
        let queue = queue.clone();
        move |epoch| {
            let _ = queue.send(Message::Renewed(epoch, Err(Unverified::Offline)));
        }
    };
    events.run(move |event, target, flow| {
        match event {
            Event::UserEvent(Request::Quit) => {
                *flow = ControlFlow::Exit;
                return;
            }
            Event::UserEvent(Request::Open) => {
                if let Some(active) = &login {
                    active.win.set_focus();
                    return;
                }
                // This is about to replace the login that was being renewed.
                if let Some(old) = renewal.take() {
                    give_up(old.epoch);
                }
                login = Attempt::open(target, &proxy);
                if login.is_none() {
                    failed(&queue, id!("player-no-sign-in-window"))
                }
            }
            Event::UserEvent(Request::Renew(epoch, session)) => {
                if login.is_none() {
                    renewal = Renewal::open(target, epoch, session);
                }
                if renewal.is_none() {
                    give_up(epoch);
                }
            }
            Event::UserEvent(Request::Forget(profile)) => {
                login.take();
                renewal.take();
                sweep(None);
                erase(profile.into_iter().collect());
            }
            Event::UserEvent(Request::Blocked(id)) => {
                if let Some(active) = login.as_mut().filter(|a| a.win.id() == id) {
                    active.blocked = true;
                }
            }
            Event::MainEventsCleared => {
                if login
                    .as_mut()
                    .is_some_and(|a| a.poll(Instant::now(), &queue))
                    && let Some(done) = login.take()
                {
                    done.close();
                }
                if let Some(answer) = renewal
                    .as_mut()
                    .and_then(|r| r.poll(Instant::now(), &queue))
                    && let Some(done) = renewal.take()
                {
                    let _ = queue.send(Message::Renewed(done.epoch, answer));
                }
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                window_id,
                ..
            } if login.as_ref().is_some_and(|a| a.win.id() == window_id) => {
                if let Some(done) = login.take() {
                    done.close();
                }
                failed(&queue, id!("player-sign-in-canceled"));
            }
            _ => {}
        }
        let next = login.as_ref().map(|a| a.next);
        let next = next.into_iter().chain(renewal.as_ref().map(|r| r.next));
        *flow = next.min().map_or(ControlFlow::Wait, ControlFlow::WaitUntil);
    })
}

fn failed(queue: &Sender<Message>, reason: &'static str) {
    let _ = queue.send(Message::Failure(reason));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_at_google_and_returns_to_music() {
        let url = reqwest::Url::parse(SIGN_IN).unwrap();
        assert!(trusted(SIGN_IN.into()));
        assert_eq!(
            url.origin().ascii_serialization(),
            "https://accounts.google.com"
        );
        assert_eq!(url.path(), "/ServiceLogin");
        assert!(
            url.query_pairs()
                .any(|(key, value)| key == "continue" && value == "https://music.youtube.com/")
        );
    }

    #[test]
    fn saved_sessions() {
        let old = Session::read("SAPISID=a; B=c");
        assert_eq!((old.cookie.as_str(), &old.page), ("SAPISID=a; B=c", &None));
        assert!(old.client().is_some());
        let brand = Session {
            page: Some("123".into()),
            profile: Some(folder().join("login-1")),
            ..old
        };
        assert!(Session::read(&brand.write()) == brand);
    }

    #[test]
    fn a_login_survives_moved_settings() {
        let root = std::env::temp_dir().join(format!("deck-moved-{}", std::process::id()));
        let (old, new) = (root.join("old"), root.join("new"));
        let (before, after) = (old.join(FOLDER), new.join(FOLDER));
        std::fs::create_dir_all(before.join("login-1")).unwrap();
        std::fs::create_dir_all(before.join("login-2")).unwrap();
        let session = Session {
            profile: Some(before.join("login-1")),
            ..Session::read("SAPISID=a")
        };
        let saved = session.write();
        assert!(!saved.contains("old"));
        std::fs::rename(&old, &new).unwrap();
        let profile = Session::read_in(&saved, &after).profile;
        assert_eq!(profile, Some(after.join("login-1")));
        sweep_in(&after, profile.as_deref()).join().unwrap();
        assert!(after.join("login-1").is_dir() && !after.join("login-2").exists());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn navigation_scope() {
        assert!(trusted("https://accounts.google.com/signin".into()));
        assert!(trusted("https://www.google.com/accounts/SetSID".into()));
        for s in [
            "https://accounts.google.com.example.org",
            "https://accounts.google.com@evil.example",
            "file:///tmp/login",
            "http://music.youtube.com",
        ] {
            assert!(!trusted(s.into()))
        }
    }

    #[test]
    fn knows_where_a_visit_ended() {
        let google = "https://accounts.google.com";
        assert_eq!(stop("https://music.youtube.com/"), Some(Stop::Music));
        assert_eq!(
            stop(&format!("{google}/v3/signin/identifier?continue=x")),
            Some(Stop::Password)
        );
        assert_eq!(stop(SIGN_IN), None);
        assert_eq!(stop("https://accounts.youtube.com/accounts/SetSID"), None);
        assert_eq!(stop("about:blank"), None);
    }

    #[test]
    fn erases_only_its_own_profiles() {
        let root = std::env::temp_dir().join(format!("deck-login-{}", std::process::id()));
        let folder = root.join(FOLDER);
        let (one, other) = (folder.join("login-1"), folder.join("keep"));
        std::fs::create_dir_all(one.join("a")).unwrap();
        std::fs::create_dir_all(&other).unwrap();
        erase(vec![one.clone(), other.clone(), root.clone()])
            .join()
            .unwrap();
        assert!(!one.exists() && other.exists());
        std::fs::remove_dir_all(root).unwrap();
    }

    /// Opens the hidden window with an empty profile. Google asks for a password then.
    #[cfg(windows)]
    #[test]
    #[ignore = "needs a network connection and a desktop"]
    fn a_hidden_visit_without_a_login_is_refused() {
        use tao::platform::{
            run_return::EventLoopExtRunReturn, windows::EventLoopBuilderExtWindows,
        };

        let root = std::env::temp_dir().join(format!("deck-renew-{}", std::process::id()));
        let profile = root.join(FOLDER).join("login-1");
        std::fs::create_dir_all(&profile).unwrap();
        let mut events = EventLoopBuilder::<Request>::with_user_event()
            .with_any_thread(true)
            .build();
        let (queue, _asked) = channel();
        let session = Session {
            profile: Some(profile.clone()),
            ..Session::read("SAPISID=a")
        };
        let (mut renewal, mut answer) = (None, None);
        events.run_return(|_, target, flow| {
            let now = Instant::now();
            *flow = ControlFlow::WaitUntil(now + POLL);
            let r =
                renewal.get_or_insert_with(|| Renewal::open(target, 0, session.clone()).unwrap());
            assert!(!r._win.is_visible());
            if let Some(a) = r.poll(now, &queue) {
                answer = Some(a.err());
                *flow = ControlFlow::Exit;
            }
        });
        drop(renewal);
        assert!(answer == Some(Some(Unverified::Refused)));
        erase(vec![profile.clone()]).join().unwrap();
        assert!(!profile.exists());
        let _ = std::fs::remove_dir_all(root);
    }

    /// Damages a copy of the saved login the way time does, and renews it.
    /// Changes nothing that is saved.
    #[cfg(windows)]
    #[test]
    #[ignore = "needs a signed-in Margo, a network connection and a desktop"]
    fn renews_a_lapsed_login() {
        use super::super::verify;
        use margo_player_engine::vault;
        use tao::platform::{
            run_return::EventLoopExtRunReturn, windows::EventLoopBuilderExtWindows,
        };

        let saved = vault::Vault(vault::SERVICE).load().unwrap().unwrap();
        let mut session = Session::read(&saved);
        let kept = |c: &&str| !["SIDTS", "SIDRTS", "SIDCC"].iter().any(|n| c.contains(n));
        session.cookie = session
            .cookie
            .split("; ")
            .filter(kept)
            .collect::<Vec<_>>()
            .join("; ");
        let rt = tokio::runtime::Runtime::new().unwrap();
        let first = rt.block_on(verify(session.clone(), false)).err();
        println!(
            "without the renewed parts: {}",
            if first.is_some() {
                "rejected"
            } else {
                "still accepted"
            }
        );
        // Nothing but a visit can help from here on.
        session.cookie = "SAPISID=a".into();
        let mut events = EventLoopBuilder::<Request>::with_user_event()
            .with_any_thread(true)
            .build();
        let (queue, asked) = channel();
        let start = Instant::now();
        let (mut renewal, mut answer) = (None, None);
        events.run_return(|_, target, flow| {
            let now = Instant::now();
            *flow = ControlFlow::WaitUntil(now + POLL);
            let r =
                renewal.get_or_insert_with(|| Renewal::open(target, 0, session.clone()).unwrap());
            while let Ok(Message::Verify(new, reply)) = asked.try_recv() {
                let _ = reply.send(rt.block_on(verify(new, false)).map(Box::new));
            }
            if let Some(a) = r.poll(now, &queue) {
                answer = Some(a.err());
                *flow = ControlFlow::Exit;
            }
        });
        println!("renewed after {:.1} s", start.elapsed().as_secs_f32());
        assert!(answer == Some(None));
    }
}
