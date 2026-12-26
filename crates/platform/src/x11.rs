//! What the X server tells about other programs: their windows, which one is in front, which
//! ones answer, and how often they draw. Most Linux programs and nearly all games use X11,
//! also on a Wayland desktop. Without an X server every answer is empty.
use std::{
    collections::HashMap,
    sync::{Mutex, OnceLock},
    time::{Duration, Instant},
};
use x11rb::{
    connection::{Connection, RequestConnection},
    protocol::{
        Event,
        present::{self, ConnectionExt as _},
        randr::ConnectionExt as _,
        res::{ClientIdMask, ClientIdSpec, ConnectionExt as _},
        xproto::{
            Atom, AtomEnum, ChangeWindowAttributesAux, ClientMessageEvent, ConnectionExt as _,
            EventMask, Window,
        },
    },
    rust_connection::RustConnection,
    wrapper::ConnectionExt as _,
};

x11rb::atom_manager! {
    pub Names: NamesCookie {
        WM_PROTOCOLS,
        WM_STATE,
        UTF8_STRING,
        _NET_ACTIVE_WINDOW,
        _NET_CLIENT_LIST,
        _NET_WM_NAME,
        _NET_WM_PID,
        _NET_WM_PING,
        _NET_WM_STATE,
        _NET_WM_STATE_HIDDEN,
        _NET_WM_STATE_FULLSCREEN,
    }
}

pub struct Server {
    pub link: RustConnection,
    pub names: Names,
    pub root: Window,
    /// Whether the server knows the real process of a window.
    pub exact: bool,
}

impl Server {
    pub fn open() -> Option<Self> {
        std::env::var_os("DISPLAY")?;
        let (link, screen) = x11rb::connect(None).ok()?;
        let names = Names::new(&link).ok()?.reply().ok()?;
        let root = link.setup().roots.get(screen)?.root;
        let exact = link
            .res_query_version(1, 2)
            .ok()
            .and_then(|c| c.reply().ok())
            .is_some_and(|v| (v.server_major, v.server_minor) >= (1, 2));
        let own = link.setup().resource_id_base;
        let mut server = Self {
            link,
            names,
            root,
            exact,
        };
        // A server in another container counts processes in its own way, which shows when it is
        // asked about this one.
        server.exact = exact && server.told(own) == Some(std::process::id());
        Some(server)
    }

    pub fn numbers(&self, window: Window, name: Atom) -> Vec<u32> {
        self.link
            .get_property(false, window, name, AtomEnum::ANY, 0, 4096)
            .ok()
            .and_then(|c| c.reply().ok())
            .and_then(|r| r.value32().map(|v| v.collect()))
            .unwrap_or_default()
    }

    pub fn text(&self, window: Window) -> String {
        let read = |name: Atom, kind: Atom| {
            let reply = self
                .link
                .get_property(false, window, name, kind, 0, 1024)
                .ok()?
                .reply()
                .ok()?;
            let text = String::from_utf8_lossy(&reply.value).into_owned();
            (!text.is_empty()).then_some(text)
        };
        read(self.names._NET_WM_NAME, self.names.UTF8_STRING)
            .or_else(|| read(AtomEnum::WM_NAME.into(), AtomEnum::ANY.into()))
            .unwrap_or_default()
    }

    /// The process that the server itself knows for a window.
    pub fn told(&self, window: Window) -> Option<u32> {
        let ask = ClientIdSpec {
            client: window,
            mask: ClientIdMask::LOCAL_CLIENT_PID,
        };
        let reply = self.link.res_query_client_ids(&[ask]).ok()?.reply().ok()?;
        reply.ids.first()?.value.first().copied()
    }

    pub fn process(&self, window: Window) -> Option<u32> {
        // The number that a program in a sandbox gives itself means nothing outside.
        self.exact
            .then(|| self.told(window))
            .flatten()
            .or_else(|| {
                self.numbers(window, self.names._NET_WM_PID)
                    .first()
                    .copied()
            })
            .filter(|id| *id != 0)
    }

    pub fn windows(&self) -> Vec<Window> {
        self.numbers(self.root, self.names._NET_CLIENT_LIST)
    }

    pub fn active(&self) -> Option<Window> {
        let list = self.numbers(self.root, self.names._NET_ACTIVE_WINDOW);
        list.first().copied().filter(|w| *w != 0)
    }

    /// Whether the window fills a display.
    pub fn full(&self, window: Window) -> bool {
        let states = self.numbers(window, self.names._NET_WM_STATE);
        if states.contains(&self.names._NET_WM_STATE_FULLSCREEN) {
            return true;
        }
        let place = || {
            let size = self.link.get_geometry(window).ok()?.reply().ok()?;
            let at = self
                .link
                .translate_coordinates(window, self.root, 0, 0)
                .ok()?
                .reply()
                .ok()?;
            let displays = self
                .link
                .randr_get_monitors(self.root, true)
                .ok()?
                .reply()
                .ok()?;
            Some(displays.monitors.iter().any(|m| {
                (m.x, m.y, m.width, m.height) == (at.dst_x, at.dst_y, size.width, size.height)
            }))
        };
        place().unwrap_or(false)
    }

    pub fn send(&self, to: Window, about: Window, kind: Atom, data: [u32; 5], mask: EventMask) {
        let event = ClientMessageEvent::new(32, about, kind, data);
        let _ = self.link.send_event(false, to, mask, event);
        let _ = self.link.flush();
    }
}

pub fn server() -> Option<&'static Server> {
    static SERVER: OnceLock<Option<Server>> = OnceLock::new();
    SERVER.get_or_init(Server::open).as_ref()
}

pub fn here() -> bool {
    server().is_some()
}

/// One window of a program.
pub struct Pane {
    pub window: u32,
    pub process: u32,
    pub hidden: bool,
}

pub fn panes() -> Vec<Pane> {
    let Some(x) = server() else {
        return Vec::new();
    };
    let list = x.windows().into_iter();
    list.filter_map(|window| {
        Some(Pane {
            window,
            process: x.process(window)?,
            hidden: x
                .numbers(window, x.names._NET_WM_STATE)
                .contains(&x.names._NET_WM_STATE_HIDDEN),
        })
    })
    .collect()
}

/// The window in front with its process, and whether it fills a display.
pub fn front() -> Option<(u32, u32, bool)> {
    let x = server()?;
    let window = x.active()?;
    Some((window, x.process(window)?, x.full(window)))
}

/// The title of the window in front, and of all windows.
pub fn titles() -> Option<(String, Vec<String>)> {
    let x = server()?;
    let front = x.active().map(|w| x.text(w)).unwrap_or_default();
    Some((front, x.windows().into_iter().map(|w| x.text(w)).collect()))
}

/// Asks the desktop to bring a window to the front.
pub fn raise(window: u32) -> bool {
    let Some(x) = server() else { return false };
    // Two stands for a pager or a dock, which may always do this.
    x.send(
        x.root,
        window,
        x.names._NET_ACTIVE_WINDOW,
        [2, 0, 0, 0, 0],
        EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
    );
    x.link.sync().is_ok()
}

pub fn desktop_pointer() -> Option<(i32, i32)> {
    let x = server()?;
    let p = x.link.query_pointer(x.root).ok()?.reply().ok()?;
    Some((p.root_x.into(), p.root_y.into()))
}

pub fn put_pointer(at: (i32, i32)) {
    if let Some(x) = server() {
        let (a, b) = (at.0 as i16, at.1 as i16);
        let _ = x.link.warp_pointer(x11rb::NONE, x.root, 0, 0, 0, 0, a, b);
        let _ = x.link.flush();
    }
}

/// Seconds without an answer after which an app hangs. Windows waits as long.
pub const PATIENCE: Duration = Duration::from_secs(5);

/// Asks every window whether it still listens, the way desktops do it.
pub struct Asker {
    pub server: Option<Server>,
    /// The oldest question that a window did not answer.
    pub open: HashMap<Window, Instant>,
    pub count: u32,
}

impl Asker {
    pub fn open() -> Self {
        // Answers go to everyone who watches the root window, so this has a line of its own.
        let server = Server::open().filter(|x| {
            let watch = ChangeWindowAttributesAux::new().event_mask(EventMask::SUBSTRUCTURE_NOTIFY);
            x.link
                .change_window_attributes(x.root, &watch)
                .is_ok_and(|c| c.check().is_ok())
        });
        Self {
            server,
            open: HashMap::new(),
            count: 0,
        }
    }

    /// The windows that have not answered for a while.
    pub fn silent(&mut self, windows: &[Window]) -> Vec<Window> {
        let Some(x) = &self.server else {
            return Vec::new();
        };
        while let Ok(Some(event)) = x.link.poll_for_event() {
            if let Event::ClientMessage(e) = event
                && e.type_ == x.names.WM_PROTOCOLS
            {
                let data = e.data.as_data32();
                if data[0] == x.names._NET_WM_PING {
                    self.open.remove(&data[2]);
                }
            }
        }
        self.open.retain(|w, _| windows.contains(w));
        self.count = self.count.wrapping_add(1).max(1);
        for w in windows {
            let listens = x.numbers(*w, x.names.WM_PROTOCOLS);
            if !listens.contains(&x.names._NET_WM_PING) {
                continue;
            }
            self.open.entry(*w).or_insert_with(Instant::now);
            let data = [x.names._NET_WM_PING, self.count, *w, 0, 0];
            x.send(*w, *w, x.names.WM_PROTOCOLS, data, EventMask::NO_EVENT);
        }
        let late = self.open.iter().filter(|(_, t)| t.elapsed() > PATIENCE);
        late.map(|(w, _)| *w).collect()
    }
}

/// Counts the pictures that windows show.
pub struct Counter {
    pub server: Server,
    /// The process of each window that is counted, with the number of the order.
    pub windows: Mutex<HashMap<Window, (u32, u32)>>,
}

impl Counter {
    pub fn open() -> Option<Self> {
        let server = Server::open()?;
        server
            .link
            .extension_information(present::X11_EXTENSION_NAME)
            .ok()??;
        let version = server.link.present_query_version(1, 0).ok()?;
        version.reply().ok()?;
        Some(Self {
            server,
            windows: Mutex::default(),
        })
    }

    /// Counts this window and the ones inside it, where some games draw.
    pub fn add(&self, window: Window, process: u32) {
        let x = &self.server;
        let mut found = vec![window];
        let mut at = 0;
        while at < found.len() && found.len() < 32 {
            if let Some(tree) = x
                .link
                .query_tree(found[at])
                .ok()
                .and_then(|c| c.reply().ok())
            {
                found.extend(tree.children)
            }
            at += 1
        }
        let mut all = self.windows.lock().unwrap();
        for w in found {
            if all.contains_key(&w) {
                continue;
            }
            let Ok(order) = x.link.generate_id() else {
                continue;
            };
            let what = present::EventMask::COMPLETE_NOTIFY;
            if x.link
                .present_select_input(order, w, what)
                .is_ok_and(|c| c.check().is_ok())
            {
                all.insert(w, (process, order));
            }
        }
    }

    /// Stops counting windows whose process `keep` does not want.
    pub fn retain(&self, keep: impl Fn(u32) -> bool) {
        let x = &self.server;
        self.windows.lock().unwrap().retain(|w, (process, order)| {
            let stays = keep(*process);
            if !stays {
                let none = present::EventMask::NO_EVENT;
                let _ = x.link.present_select_input(*order, *w, none);
            }
            stays
        });
        let _ = x.link.flush();
    }

    /// The pictures since the last call: the process, and when it was shown in microseconds.
    pub fn read(&self, mut each: impl FnMut(u32, u64)) -> bool {
        loop {
            match self.server.link.poll_for_event() {
                Ok(Some(Event::PresentCompleteNotify(e))) => {
                    let shown = e.kind == present::CompleteKind::PIXMAP
                        && e.mode != present::CompleteMode::SKIP;
                    let windows = self.windows.lock().unwrap();
                    if let Some((process, _)) = windows.get(&e.window).filter(|_| shown) {
                        each(*process, e.ust)
                    }
                }
                Ok(Some(_)) => {}
                Ok(None) => return true,
                Err(_) => return false,
            }
        }
    }
}

#[cfg(test)]
mod tests;
