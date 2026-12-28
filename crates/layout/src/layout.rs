mod stack;
pub mod touch;
mod turn;

pub use stack::*;
pub use turn::*;

use super::*;

// Coordinates are independent of Windows DPI and the size of the controller. This is the grid
// of a wide display. `grid` turns it for one that stands upright.
pub const COLS: i32 = 48;
pub const ROWS: i32 = 12;

pub fn base_limits(kind: usize) -> [i32; 4] {
    match kind {
        kinds::CLOCK => [6, 3, 18, 12],
        kinds::PROCESSOR | kinds::MEMORY | kinds::TRANSPORT => [7, 4, 14, 12],
        kinds::VOLUME => [12, 4, 24, 9],
        kinds::FOCUS => [7, 5, 12, 12],
        kinds::CALENDAR | kinds::LAUNCH => [8, 4, 14, 12],
        kinds::SYSTEM => [6, 4, 12, 12],
        kinds::SENSORS | kinds::SENSOR_VALUES => [8, 4, 22, 12],
        kinds::CLOCK_FACE => [8, 4, 22, 12],
        kinds::WEATHER => [10, 4, 24, 10],
        kinds::MIXER => [12, 9, 24, 12],
        kinds::SENSOR_LIST => [8, 4, 16, 12],
        kinds::CHRONOGRAPH => [7, 5, 14, 10],
        kinds::COIN => [7, 5, 12, 12],
        kinds::AIR => [8, 4, 14, 10],
        kinds::TOUCHPAD => [10, 6, 32, 12],
        kinds::KEYBOARD => [14, 6, 40, 12],
        kinds::IMAGE | kinds::SLIDESHOW => [6, 4, 48, 12],
        kinds::NOTIFICATIONS => [6, 4, 10, 9],
        kinds::DAYLIGHT => [6, 4, 14, 12],
        kinds::WORLD_CLOCK..=kinds::COUNTER | kinds::SWITCH_AUDIO..=kinds::UPTIME => [6, 3, 14, 10],
        kinds::DICE => [4, 3, 10, 10],
        kinds::MUTE | kinds::SCREEN_JUMP => [6, 3, 10, 9],
        kinds::THREADS..=kinds::WEEK | kinds::SCOREBOARD..=kinds::WATER | kinds::DRIVES => {
            [7, 4, 16, 10]
        }
        kinds::BINARY_CLOCK | kinds::TEMPO | kinds::REST | kinds::BATTERY => [6, 4, 12, 10],
        kinds::NETWORK => [4, 3, 10, 9],
        kinds::STOCK..=kinds::DEADLINE => [6, 4, 18, 10],
        kinds::FOLDER => [4, 4, 24, 9],
        kinds::RESOURCE_TRENDS..=kinds::CUSTOM_CHART => [8, 4, 24, 12],
        kinds::NOW_PLAYING => [8, 4, 18, 8],
        kinds::MUSIC => [4, 3, 12, 8],
        voice::KIND => [6, 4, 24, 12],
        folder::MACRO => [3, 3, 10, 12],
        calendar::KIND => [6, 4, 20, 12],
        timers::KIND => [6, 4, 28, 12],
        clipboard::KIND => [6, 4, 18, 12],
        game::KIND => [6, 4, 14, 12],
        ytm::lines::KIND => [8, 3, 48, 12],
        links::OBS | links::LIGHTS => [6, 4, 24, 12],
        battery::KIND => [6, 4, 20, 12],
        tasks::LIST => [16, 6, 48, 12],
        tasks::DETAILS => [20, 6, 48, 12],
        tasks::SHARE => [14, 5, 48, 12],
        tasks::BLOCKS => [16, 6, 48, 12],
        tasks::BUSIEST | tasks::ONE | tasks::HELP => [7, 6, 14, 12],
        tasks::ICONS => [6, 4, 24, 12],
        kinds::TWITCH_LIVE => [6, 4, 32, 12],
        kinds::TWITCH_CHAT => [9, 3, 40, 12],
        kinds::TWITCH_CHANNEL => [5, 4, 18, 8],
        kinds::TWITCH_STREAM => [8, 5, 24, 12],
        kinds::TWITCH_EVENTS => [7, 4, 24, 12],
        kinds::TWITCH_ASK => [9, 9, 24, 12],
        kinds::TWITCH_ADS => [8, 5, 18, 9],
        kinds::TWITCH_RAID => [6, 4, 32, 12],
        kinds::UNIFI_INTERNET => [6, 4, 24, 12],
        kinds::UNIFI_EQUIPMENT => [6, 5, 32, 12],
        kinds::UNIFI_NEW => [6, 4, 24, 12],
        kinds::UNIFI_GUEST => [6, 4, 24, 12],
        kinds::UNIFI_PORTS => [8, 4, 48, 12],
        kinds::UNIFI_BELL => [6, 4, 32, 12],
        kinds::UNIFI_CAMERAS => [5, 4, 48, 12],
        kinds::UNIFI_HOME | kinds::UNIFI_ROOMS => [6, 4, 32, 12],
        kinds::UNIFI_DEVICES => [7, 4, 40, 12],
        kinds::RAIN | kinds::POWER | kinds::LAG | kinds::DAY | kinds::OWN => [6, 4, 48, 12],
        kinds::AGENTS | kinds::MESSAGES => [7, 5, 48, 12],
        kinds::HOUSE => [6, 4, 48, 12],
        kinds::RACE => [6, 6, 48, 12],
        _ => [0; 4],
    }
}

pub type Layouts = Vec<Vec<Widget>>;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Widget {
    pub look: studio::Look,
    pub id: u64,
    pub kind: usize,
    pub style: u8,
    pub mode: u8,
    pub spacing: u8,
    pub animation: u8,
    pub face: u8,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    /// Whether it lies on the grid of a display that stands upright.
    pub tall: bool,
    /// Its place on the other grid, once it had one.
    pub away: Option<[i32; 4]>,
    pub stack: Stack,
}

impl Widget {
    /// Its place in cells of the wide grid: x, y, width and height. On a tall one it is as far
    /// along and across, so that a theme need not know the difference.
    pub fn cells(self) -> [f32; 4] {
        let (cols, rows) = grid(self.tall);
        let (a, b) = (COLS as f32 / cols as f32, ROWS as f32 / rows as f32);
        [
            self.x as f32 * a,
            self.y as f32 * b,
            self.w as f32 * a,
            self.h as f32 * b,
        ]
    }
}

pub fn rect(kind: usize, x: i32, y: i32, w: i32, h: i32) -> Widget {
    Widget {
        look: Default::default(),
        id: 0,
        kind,
        style: 0,
        mode: 0,
        spacing: 0,
        animation: 0,
        face: u8::from(kind == kinds::CUSTOM_CHART),
        x,
        y,
        w,
        h,
        tall: false,
        away: None,
        stack: Stack::default(),
    }
}

impl Widget {
    // Each face has a grid envelope and a usable aspect range. Width/height
    // ratios are in hundredths of a grid cell (a cell is 53.33 x 60 px).
    pub fn face_limits(self) -> Option<([i32; 4], i32, i32)> {
        if kinds::is_sensors(self.kind) {
            return match devices::sensor_mask(self.mode).count_ones() {
                1 => Some(([4, 4, 12, 12], 90, 150)),
                3 => Some(([12, 4, 33, 12], 200, 450)),
                4 => Some(([16, 4, 44, 12], 266, 600)),
                _ => None,
            };
        }
        if kinds::is_chart(self.kind) {
            return panel::limits(self.face);
        }
        let face = match self.kind {
            kinds::CLOCK | kinds::CLOCK_FACE => self.style,
            kinds::CALENDAR | kinds::WEATHER | kinds::MIXER | kinds::MUSIC => self.mode,
            _ => self.face,
        };
        Some(match (self.kind, face) {
            (kinds::MUSIC, 1) => ([4, 3, 24, 12], 100, 600),
            (kinds::MUSIC, _) => ([4, 3, 12, 8], 100, 200),
            (kinds::CLOCK | kinds::CLOCK_FACE, 3) => ([3, 4, 12, 12], 65, 110),
            (kinds::CLOCK | kinds::CLOCK_FACE, 1) => ([4, 3, 14, 12], 100, 133),
            (kinds::CLOCK | kinds::CLOCK_FACE, 2) => ([6, 3, 20, 9], 165, 286),
            (kinds::CLOCK, _) => ([6, 3, 18, 10], 145, 275),
            (kinds::CLOCK_FACE, _) => ([8, 4, 22, 10], 133, 300),
            (kinds::CALENDAR, 1) => ([6, 4, 14, 12], 105, 160),
            (kinds::CALENDAR, _) => ([8, 4, 14, 7], 165, 250),
            (kinds::WEATHER, 1) => ([9, 3, 24, 10], 195, 300),
            (kinds::MIXER, 1) => ([12, 4, 24, 8], 185, 350),
            (kinds::MIXER, 2) => ([10, 4, 20, 12], 105, 300),
            (kinds::WORLD_CLOCK, 1) => ([4, 3, 14, 10], 95, 255),
            (kinds::WORLD_CLOCK, 2) => ([6, 3, 16, 8], 150, 275),
            (kinds::WORLD_CLOCK, _) => ([6, 3, 14, 8], 135, 220),
            (kinds::PROGRESS, 1) => ([3, 3, 12, 10], 95, 135),
            (kinds::DRIVES | kinds::BATTERY, 1) => ([4, 4, 12, 10], 95, 135),
            (kinds::PROGRESS | kinds::DRIVES | kinds::BATTERY, 2) => ([6, 3, 16, 8], 150, 235),
            (kinds::PROGRESS, _) => ([6, 3, 14, 8], 135, 215),
            (kinds::DRIVES, _) => ([7, 4, 16, 9], 130, 200),
            (kinds::BATTERY, _) => ([6, 4, 12, 8], 120, 185),
            (kinds::COUNTDOWN | kinds::UPTIME, 1) => ([6, 3, 14, 8], 135, 205),
            (kinds::COUNTDOWN | kinds::UPTIME, 2) => ([4, 3, 10, 9], 95, 145),
            (kinds::COUNTDOWN | kinds::UPTIME, _) => ([6, 3, 14, 7], 150, 245),
            (kinds::WATER, 1 | 3) => ([6, 4, 12, 12], 100, 150),
            (kinds::WATER, 2) => ([6, 4, 16, 12], 100, 220),
            (kinds::WATER, _) => ([7, 4, 14, 10], 115, 175),
            (kinds::NETWORK, 1) => ([4, 3, 16, 7], 180, 290),
            (kinds::NETWORK, 2) => ([4, 3, 20, 9], 150, 260),
            (kinds::NETWORK, _) => ([4, 3, 10, 9], 85, 135),
            (
                kinds::STOCK..=kinds::EXCHANGE
                | kinds::REPOSITORY..=kinds::RELEASES
                | kinds::NPM
                | kinds::DEADLINE,
                1,
            ) => ([5, 3, 14, 9], 115, 190),
            (
                kinds::STOCK..=kinds::EXCHANGE
                | kinds::REPOSITORY..=kinds::RELEASES
                | kinds::NPM
                | kinds::DEADLINE,
                2,
            ) => ([6, 2, 20, 6], 210, 350),
            (
                kinds::STOCK..=kinds::EXCHANGE
                | kinds::REPOSITORY..=kinds::RELEASES
                | kinds::NPM
                | kinds::DEADLINE,
                _,
            ) => ([6, 4, 18, 10], 120, 205),
            _ => return None,
        })
    }

    pub fn bounds(self) -> [i32; 4] {
        if self.stacked() {
            let [a, b, c, d] = self.inner().bounds();
            let most = grid(self.tall).0;
            return [(a + RAIL).min(most), b, (c + RAIL).min(most), d];
        }
        let limits = self
            .face_limits()
            .map_or_else(|| base_limits(self.kind), |rule| rule.0);
        if !self.tall {
            return limits;
        }
        let mut limits = upright(limits);
        if self.kind == tasks::DETAILS {
            // The app goes below the list.
            limits[1] = ROWS
        }
        limits
    }

    pub fn max_width(self) -> i32 {
        let [min, _, max, _] = self.bounds();
        if self.stacked() {
            return (self.inner().max_width() + RAIL).min(max);
        }
        if let Some((_, _, ratio)) = self.face_limits() {
            return ((self.h * ratio + 50) / 100).clamp(min, max);
        }
        let width = match self.kind {
            kinds::COIN | kinds::NOTIFICATIONS | kinds::MUTE | kinds::SCREEN_JUMP => {
                (self.h * 3) / 2
            }
            kinds::DICE => self.h * 4 / 3,
            kinds::PROCESSOR
            | kinds::MEMORY
            | kinds::TRANSPORT..=kinds::SYSTEM
            | kinds::SENSOR_LIST
            | kinds::CHRONOGRAPH
            | kinds::AIR
            | kinds::DAYLIGHT..=kinds::COUNTER
            | kinds::SWITCH_AUDIO..=kinds::UPTIME
            | kinds::REST
            | kinds::BATTERY => self.h * 5 / 3,
            kinds::THREADS..=kinds::WEEK
            | kinds::SCOREBOARD..=kinds::TEMPO
            | kinds::DRIVES
            | kinds::STOCK..=kinds::DEADLINE => self.h * 2,
            kinds::BINARY_CLOCK | kinds::NETWORK => self.h * 4 / 3,
            kinds::CLOCK | kinds::SENSORS..=kinds::CLOCK_FACE => self.h * 3,
            kinds::RESOURCE_TRENDS..=kinds::CUSTOM_CHART => self.h * 4,
            kinds::NOW_PLAYING => self.h * 3,
            folder::MACRO => self.h * 2,
            game::KIND => self.h * 2,
            _ => max,
        };
        width.clamp(min, max)
    }

    pub fn max_height(self) -> i32 {
        if self.stacked() {
            return self.inner().max_height();
        }
        let [_, min, _, max] = self.bounds();
        if let Some((_, ratio, _)) = self.face_limits() {
            return ((self.w * 100 + ratio / 2) / ratio).clamp(min, max);
        }
        match self.kind {
            kinds::VOLUME
            | kinds::SENSORS
            | kinds::SENSOR_VALUES
            | kinds::WEATHER
            | kinds::KEYBOARD
            | kinds::THREADS..=kinds::WEEK
            | kinds::SCOREBOARD..=kinds::TEMPO
            | kinds::DRIVES
            | kinds::STOCK..=kinds::DEADLINE => (self.w * 3 / 4).clamp(min, max),
            kinds::NETWORK => (self.w * 3 / 2).clamp(min, max),
            folder::MACRO => (self.w * 4 / 3).clamp(min, max),
            calendar::KIND | timers::KIND | clipboard::KIND => (self.w * 2).clamp(min, max),
            kinds::MIXER
            | kinds::TOUCHPAD
            | kinds::IMAGE
            | kinds::SLIDESHOW
            | kinds::RESOURCE_TRENDS..=kinds::CUSTOM_CHART
            | tasks::LIST..=tasks::ICONS => max,
            _ => self.w.clamp(min, max),
        }
    }

    pub fn place(&mut self, x: i32, y: i32) {
        (self.x, self.y) = (x, y)
    }

    pub fn constrain(&mut self) {
        self.h = self.h.min(self.max_height());
        self.w = self.w.min(self.max_width());
    }

    pub fn legal(self) -> bool {
        let [a, b, _, _] = self.bounds();
        let d = self.max_height();
        (a..=self.max_width()).contains(&self.w) && (b..=d).contains(&self.h)
    }

    pub fn overlaps(self, b: Self) -> bool {
        !self.stack.behind
            && !b.stack.behind
            && self.x < b.x + b.w
            && b.x < self.x + self.w
            && self.y < b.y + b.h
            && b.y < self.y + self.h
    }

    pub fn fits(self, list: &[Self], skip: Option<usize>) -> bool {
        self.kind < DETAILS.len()
            && self.kind != kinds::EMPTY
            && self.x >= 0
            && self.y >= 0
            && self.legal()
            && self.x + self.w <= grid(self.tall).0
            && self.y + self.h <= grid(self.tall).1
            && !list
                .iter()
                .enumerate()
                .any(|(i, b)| Some(i) != skip && self.overlaps(*b))
    }

    pub fn folder_columns(self) -> usize {
        (self.w as usize).div_ceil(3).clamp(3, 8)
    }

    pub fn pixels(self, w: f32, h: f32) -> [f32; 4] {
        let (cols, rows) = grid(self.tall);
        let (a, b) = (w / cols as f32, h / rows as f32);
        let g = if self.tall { b } else { a } * 0.17;
        [
            self.x as f32 * a + g,
            self.y as f32 * b + g,
            self.w as f32 * a - 2. * g,
            self.h as f32 * b - 2. * g,
        ]
    }

    /// Its size on the display that sizes are made for.
    pub fn size(self) -> [f32; 2] {
        let (w, h) = shape(self.tall);
        let [_, _, w, h] = self.pixels(w, h);
        [w, h]
    }
}

pub fn preset(page: usize, slots: &[usize; 12], dashboard: bool) -> Vec<Widget> {
    if page >= 3 {
        return Vec::new();
    }
    if page == 0 && dashboard {
        return vec![
            rect(kinds::SENSORS, 0, 0, 16, 6),
            rect(kinds::SENSOR_VALUES, 0, 6, 16, 6),
            rect(kinds::CLOCK_FACE, 16, 0, 16, 6),
            rect(kinds::WEATHER, 16, 6, 16, 6),
            rect(kinds::MIXER, 32, 0, 16, 12),
        ];
    }
    (0..4)
        .filter_map(|i| {
            let k = slots[page * 4 + i];
            (k != kinds::EMPTY).then_some(rect(k, i as i32 * 12, 0, 12, 12))
        })
        .map(|mut r| {
            r.constrain();
            r
        })
        .collect()
}

/// Files hold the wide grid, and the places on the tall one once a display stood upright.
pub fn encode(layouts: &Layouts, out: &mut Vec<u8>) {
    let mut layouts = layouts.clone();
    for list in &mut layouts {
        turn_list(list, false)
    }
    let stacked = layouts.iter().flatten().any(|r| r.stacked());
    let turned = stacked || layouts.iter().flatten().any(|r| r.away.is_some());
    let looks = turned
        || layouts
            .iter()
            .flatten()
            .any(|r| r.look != studio::Look::default());
    out.extend(if stacked {
        b"GRID8"
    } else if turned {
        b"GRID7"
    } else if looks {
        b"GRID6"
    } else {
        b"GRID5"
    });
    out.extend((layouts.len() as u32).to_le_bytes());
    for list in &layouts {
        out.push(list.len() as u8);
        for r in list {
            out.extend([
                r.kind as u8,
                r.x as u8,
                r.y as u8,
                r.w as u8,
                r.h as u8,
                r.style,
                r.mode,
                r.spacing | (r.animation << 2) | (r.face << 4),
            ]);
            out.extend(r.id.to_le_bytes());
            if looks {
                r.look.encode(out)
            }
            if turned {
                out.extend(r.away.unwrap_or_default().map(|n| n as u8))
            }
            if stacked {
                out.push(r.stack.encode())
            }
        }
    }
}

pub fn decode(bytes: &[u8]) -> Option<Layouts> {
    let stacked = bytes.starts_with(b"GRID8");
    let turned = stacked || bytes.starts_with(b"GRID7");
    let looks = turned || bytes.starts_with(b"GRID6");
    let dynamic = looks || bytes.starts_with(b"GRID5");
    let ids = dynamic || bytes.starts_with(b"GRID4");
    let mut legacy_id = 0;
    let custom = ids || bytes.starts_with(b"GRID3");
    let styled = custom || bytes.starts_with(b"GRID2");
    let mut data = bytes
        .strip_prefix(if stacked {
            b"GRID8"
        } else if turned {
            b"GRID7"
        } else if looks {
            b"GRID6"
        } else if dynamic {
            b"GRID5"
        } else if ids {
            b"GRID4"
        } else if custom {
            b"GRID3"
        } else if styled {
            b"GRID2"
        } else {
            b"GRID1"
        })?
        .iter()
        .copied();
    let count = if dynamic {
        let n =
            u32::from_le_bytes([data.next()?, data.next()?, data.next()?, data.next()?]) as usize;
        if n == 0 || n > data.len() {
            return None;
        }
        n
    } else {
        3
    };
    let mut layouts = vec![Vec::new(); count];
    for list in &mut layouts {
        for _ in 0..data.next()? {
            let mut r = rect(
                data.next()? as usize,
                data.next()?.into(),
                data.next()?.into(),
                data.next()?.into(),
                data.next()?.into(),
            );
            if styled {
                r.style = data
                    .next()?
                    .min(if kinds::is_clock(r.kind) { 3 } else { 2 });
            }
            if custom {
                r.mode = data.next()?.min(match r.kind {
                    kinds::SENSORS | kinds::SENSOR_VALUES => devices::ALL_SENSORS,
                    kinds::KEYBOARD => 4,
                    kinds::DICE => 5,
                    // Three goals and drinks, with or without the daily reset.
                    kinds::WATER => 17,
                    _ => 2,
                });
                let flags = data.next()?;
                r.spacing = (flags & 3).min(2);
                r.animation = (flags >> 2) & 3;
                if dynamic && kinds::is_chart(r.kind) {
                    let code = flags >> 4;
                    r.face = if panel::limits(code).is_some() {
                        code
                    } else {
                        0
                    };
                } else if dynamic && let Some(names) = faces::names(r.kind) {
                    r.face = ((flags >> 4) & 3).min(names.len() as u8 - 1);
                }
            }
            if ids {
                let mut b = [0; 8];
                for n in &mut b {
                    *n = data.next()?
                }
                r.id = u64::from_le_bytes(b);
                if looks {
                    r.look = studio::Look::decode(&mut data)?;
                }
            } else if kinds::is_picture(r.kind) {
                legacy_id += 1;
                r.id = legacy_id;
            }
            if turned {
                let away = [data.next()?, data.next()?, data.next()?, data.next()?];
                r.away = (away[2] > 0).then(|| away.map(i32::from));
                if stacked {
                    r.stack = Stack::decode(data.next()?)
                }
                // More may fit on the tall grid than the limits of the wide one allow.
                if !readable(r, list) {
                    return None;
                }
            } else {
                r.constrain();
                if !r.fits(list, None) {
                    return None;
                }
            }
            list.push(r)
        }
        settle(list)
    }
    Some(layouts)
}

pub enum DragSource {
    Resize,
    Placed([f32; 2]),
    Library {
        kind: usize,
        pointer: [f32; 2],
        grab: [f32; 2],
        size: [f32; 2],
    },
}

pub struct MovePreview {
    pub index: usize,
    pub source: DragSource,
    pub proposed: Option<Vec<Widget>>,
}

pub struct Landing {
    pub start: Instant,
    pub kind: usize,
    pub from: [f32; 4],
    pub to: [f32; 4],
    pub valid: bool,
}

/// Where the chosen widget goes. Without room on the open screen `Here` is the best other place.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Place {
    Here,
    Screen(usize),
    Instead(usize),
    /// In the same place as another one, in front of it.
    Beside(usize),
    New,
}

/// The widget and the size that are chosen in the library.
pub struct Choice {
    pub kind: usize,
    pub size: usize,
    pub place: Place,
}

impl Default for Choice {
    fn default() -> Self {
        Self {
            kind: kinds::CLOCK_FACE,
            size: 1,
            place: Place::Here,
        }
    }
}

/// Earlier layouts of each screen, the latest at the end.
pub type History = std::collections::HashMap<usize, Vec<Vec<Widget>>>;

#[derive(Default)]
pub struct Editor {
    pub touch: Option<touch::Draft>,
    pub landing: Option<Landing>,
    pub reposition: bool,
    pub styling: bool,
    pub sensor_blocked: bool,
    pub thresholds: thresholds::Editor,
    pub gauge_menus: [rune_kit::ComboboxState; 6],
    /// The names typed for the sensors of the selected widget.
    pub labels: [rune::TextEdit; devices::MAX_SENSORS],
    pub menu: Option<(Target, rune::PointerPress)>,
    pub bounds: [f32; 4],
    pub selected: usize,
    pub limit: &'static str,
    pub moving: Option<MovePreview>,
    pub output_preview: Option<MovePreview>,
    pub ghost: Option<(Widget, bool)>,
    pub undo: History,
    pub redo: History,
    /// The group in the window with all widgets, and the one under the screen.
    pub category: usize,
    pub shelf: usize,
    /// The tags that are on in the window with all widgets.
    pub tags: Vec<usize>,
    pub choice: Choice,
    /// The sensor whose settings are open, unless all are folded.
    pub sensor: usize,
    pub folded: bool,
    /// Whether the style shows each part of a sensor.
    pub parts: bool,
}

impl Editor {
    /// Starts again for other screens. The place of the screen in the window is only told when it
    /// changes, so it stays.
    pub fn renew(&mut self) {
        *self = Self {
            bounds: self.bounds,
            ..Self::default()
        }
    }

    pub fn live_preview(&self) -> Option<MovePreview> {
        let m = self.moving.as_ref()?;
        let [left, top, w, h] = self.bounds;
        let source = match m.source {
            DragSource::Resize => DragSource::Resize,
            // Send relative travel so a small editor maps to the full output display.
            DragSource::Placed([dx, dy]) if w > 0. && h > 0. => {
                DragSource::Placed([dx / w, dy / h])
            }
            DragSource::Library {
                kind,
                pointer: [x, y],
                grab,
                size,
            } if w > 0. && h > 0. && m.proposed.is_some() => DragSource::Library {
                kind,
                pointer: [(x - left) / w, (y - top) / h],
                grab,
                size,
            },
            _ => return None,
        };
        Some(MovePreview {
            index: m.index,
            source,
            proposed: m.proposed.clone(),
        })
    }

    pub fn mirroring(&self) -> bool {
        self.output_preview.is_some()
    }

    pub fn mirror_preview(&mut self, plan: Option<MovePreview>) {
        self.output_preview = plan;
    }

    pub fn close_menu(&mut self) {
        self.menu = None
    }

    pub fn can_undo(&self, p: usize) -> bool {
        self.undo.get(&p).is_some_and(|v| !v.is_empty())
    }

    pub fn can_redo(&self, p: usize) -> bool {
        self.redo.get(&p).is_some_and(|v| !v.is_empty())
    }

    /// A widget from the library is on its way to the screen.
    pub fn placing(&self) -> bool {
        self.moving
            .as_ref()
            .is_some_and(|m| matches!(m.source, DragSource::Library { .. }))
    }

    pub fn menu_open(&self) -> bool {
        self.menu.is_some()
            || self
                .gauge_menus
                .iter()
                .any(rune_kit::ComboboxState::is_open)
    }

    pub fn busy(&self) -> bool {
        self.menu.is_some()
            || self
                .gauge_menus
                .iter()
                .any(rune_kit::ComboboxState::is_open)
            || self.moving.is_some()
            || self.ghost.is_some()
            || self.reposition
    }

    pub fn shift_undo(&mut self, at: usize) {
        for list in [&mut self.undo, &mut self.redo] {
            *list = std::mem::take(list)
                .into_iter()
                .map(|(i, v)| (if i >= at { i + 1 } else { i }, v))
                .collect()
        }
    }

    pub fn move_undo(&mut self, from: usize, to: usize) {
        let place = |i: usize| {
            if i == from {
                to
            } else if i > from && i <= to {
                i - 1
            } else if i >= to && i < from {
                i + 1
            } else {
                i
            }
        };
        for list in [&mut self.undo, &mut self.redo] {
            *list = std::mem::take(list)
                .into_iter()
                .map(|(i, v)| (place(i), v))
                .collect()
        }
    }
}

pub fn fresh_id() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT: std::sync::OnceLock<AtomicU64> = std::sync::OnceLock::new();
    NEXT.get_or_init(|| {
        AtomicU64::new(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos() as u64,
        )
    })
    .fetch_add(1, Ordering::Relaxed)
}

pub const DETAILS: [&str; 124] = [
    id!("widgets-clock-about"),
    id!("widgets-processor-about"),
    id!("widgets-memory-about"),
    id!("widgets-volume-about"),
    id!("widgets-transport-about"),
    id!("widgets-focus-about"),
    id!("widgets-calendar-about"),
    id!("widgets-launch-about"),
    id!("widgets-system-about"),
    "",
    id!("widgets-sensors-about"),
    id!("widgets-sensor-values-about"),
    id!("widgets-clock-face-about"),
    id!("widgets-weather-about"),
    id!("widgets-mixer-about"),
    id!("widgets-sensor-list-about"),
    id!("widgets-chronograph-about"),
    id!("widgets-coin-about"),
    id!("widgets-air-about"),
    id!("widgets-touchpad-about"),
    id!("widgets-keyboard-about"),
    id!("widgets-image-about"),
    id!("widgets-slideshow-about"),
    id!("widgets-notifications-about"),
    id!("widgets-daylight-about"),
    id!("widgets-world-clock-about"),
    id!("widgets-progress-about"),
    id!("widgets-countdown-about"),
    id!("widgets-counter-about"),
    id!("widgets-dice-about"),
    id!("widgets-mute-about"),
    id!("widgets-switch-audio-about"),
    id!("widgets-wind-about"),
    id!("widgets-uptime-about"),
    id!("widgets-screen-jump-about"),
    id!("widgets-threads-about"),
    id!("widgets-resources-about"),
    id!("widgets-activity-about"),
    id!("widgets-temperature-about"),
    id!("widgets-week-about"),
    id!("widgets-binary-clock-about"),
    id!("widgets-scoreboard-about"),
    id!("widgets-water-about"),
    id!("widgets-tempo-about"),
    id!("widgets-rest-about"),
    id!("widgets-drives-about"),
    id!("widgets-network-about"),
    id!("widgets-battery-about"),
    id!("widgets-stock-about"),
    id!("widgets-crypto-about"),
    id!("widgets-exchange-about"),
    id!("widgets-rss-about"),
    id!("widgets-repository-about"),
    id!("widgets-ci-about"),
    id!("widgets-releases-about"),
    id!("widgets-pulls-about"),
    id!("widgets-npm-about"),
    id!("widgets-checklist-about"),
    id!("widgets-note-about"),
    id!("widgets-deadline-about"),
    id!("widgets-folder-about"),
    id!("widgets-resource-trends-about"),
    id!("widgets-traffic-about"),
    id!("widgets-drive-comparison-about"),
    id!("widgets-top-threads-about"),
    id!("widgets-thread-spread-about"),
    id!("widgets-load-timeline-about"),
    id!("widgets-load-range-about"),
    id!("widgets-load-histogram-about"),
    id!("widgets-load-correlation-about"),
    id!("widgets-memory-split-about"),
    id!("widgets-traffic-split-about"),
    id!("widgets-speed-peaks-about"),
    id!("widgets-thermal-about"),
    id!("widgets-mixer-levels-about"),
    id!("widgets-gpu-heat-about"),
    id!("widgets-custom-chart-about"),
    id!("widgets-now-playing-about"),
    id!("widgets-music-about"),
    id!("widgets-discord-about"),
    id!("widgets-macro-about"),
    id!("widgets-events-about"),
    id!("widgets-timers-about"),
    id!("widgets-clipboard-about"),
    id!("widgets-game-about"),
    id!("widgets-lyrics-about"),
    id!("widgets-obs-about"),
    id!("widgets-lights-about"),
    id!("widgets-batteries-about"),
    id!("widgets-open-apps-about"),
    id!("widgets-app-details-about"),
    id!("widgets-shares-about"),
    id!("widgets-memory-blocks-about"),
    id!("widgets-busiest-about"),
    id!("widgets-one-app-about"),
    id!("widgets-stuck-about"),
    id!("widgets-app-icons-about"),
    id!("widgets-twitch-live-about"),
    id!("widgets-twitch-chat-about"),
    id!("widgets-twitch-channel-about"),
    id!("widgets-twitch-stream-about"),
    id!("widgets-twitch-events-about"),
    id!("widgets-twitch-ask-about"),
    id!("widgets-twitch-ads-about"),
    id!("widgets-twitch-raid-about"),
    id!("widgets-unifi-internet-about"),
    id!("widgets-unifi-equipment-about"),
    id!("widgets-unifi-new-about"),
    id!("widgets-unifi-guest-about"),
    id!("widgets-unifi-ports-about"),
    id!("widgets-unifi-bell-about"),
    id!("widgets-unifi-cameras-about"),
    id!("widgets-unifi-home-about"),
    id!("widgets-unifi-rooms-about"),
    id!("widgets-unifi-devices-about"),
    id!("widgets-rain-about"),
    id!("widgets-agents-about"),
    id!("widgets-power-about"),
    id!("widgets-house-about"),
    id!("widgets-messages-about"),
    id!("widgets-lag-about"),
    id!("widgets-race-about"),
    id!("widgets-day-about"),
    id!("widgets-own-about"),
];

#[derive(Clone, Copy)]
pub enum Target {
    Screen(usize),
    Placed(usize),
    Library(usize),
}

#[cfg(any(test, feature = "testing"))]
pub fn exists(kind: usize) -> bool {
    kind != kinds::EMPTY && kind < DETAILS.len()
}

pub fn sized(kind: usize, w: i32, h: i32) -> Widget {
    Widget {
        id: fresh_id(),
        ..rect(kind, 0, 0, w, h)
    }
}

pub fn placed(kind: usize, x: i32, y: i32, w: i32, h: i32) -> Widget {
    Widget {
        id: fresh_id(),
        ..rect(kind, x, y, w, h)
    }
}

#[cfg(any(test, feature = "testing"))]
pub fn fits(list: &[Widget], i: usize) -> bool {
    list[i].fits(list, Some(i))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shrink_legacy_widgets_without_discarding_other_screens() {
        let old = vec![
            vec![rect(kinds::DICE, 0, 0, 24, 3)],
            vec![rect(kinds::IMAGE, 0, 0, 48, 12)],
        ];
        let mut bytes = Vec::new();
        encode(&old, &mut bytes);
        let restored = decode(&bytes).unwrap();
        assert_eq!(restored[0][0].w, 4);
        assert_eq!(restored[1], old[1]);
    }

    #[test]
    fn a_widget_is_called_what_its_text_is() {
        assert_eq!(kinds::ALL.len(), DETAILS.len());
        for (name, kind) in kinds::ALL.iter().filter(|(_, k)| *k != kinds::EMPTY) {
            let name = name.replace('_', "-").to_lowercase();
            assert_eq!(DETAILS[*kind], format!("widgets-{name}-about"));
        }
    }

    #[test]
    fn faces_round_trip_without_changing_other_options() {
        for kind in 0..DETAILS.len() {
            for face in 0..faces::names(kind).map_or(0, |names| names.len() as u8) {
                let mut r = rect(kind, 0, 0, 0, 0);
                r.face = face;
                [r.w, r.h, _, _] = r.bounds();
                r.spacing = 1;
                r.animation = 2;
                r.mode = if kind == kinds::WATER { 17 } else { 1 };
                let mut bytes = Vec::new();
                let lists = vec![vec![r]];
                encode(&lists, &mut bytes);
                assert_eq!(decode(&bytes), Some(lists));
            }
        }
    }

    #[test]
    fn chart_settings_round_trip() {
        let mut bytes = Vec::new();
        let mut configured = vec![vec![
            rect(kinds::RESOURCE_TRENDS, 0, 0, 8, 4),
            rect(kinds::TRAFFIC, 8, 0, 12, 6),
            rect(kinds::DRIVE_COMPARISON, 20, 0, 24, 10),
        ]];
        for kind in kinds::TOP_THREADS..=kinds::CUSTOM_CHART {
            configured.push(vec![rect(kind, 0, 0, 12, 6)]);
        }
        for r in configured.iter_mut().flatten() {
            r.mode = 2;
        }
        encode(&configured, &mut bytes);
        assert_eq!(decode(&bytes), Some(configured));
    }
}
