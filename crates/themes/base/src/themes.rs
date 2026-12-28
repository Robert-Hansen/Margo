//! Display themes. Every screen can have its own: a background, a palette, a card and its own
//! drawing for the sensors and the clock. A screen without one keeps the look from Appearance.
//!
//! Each theme is a crate of its own with a [`Design`], and `margo-themes-gallery` lists them.
pub mod draw;
mod glide;
pub mod motion;
pub mod painted;
pub mod sensors;
pub mod sky;

pub use glide::Glide;
pub use motion::moving;
pub use sensors::{Reading, Stamp, Values};
pub use sky::Sky;

use super::*;
use draw::Rail;
use rune::{LineCap, Shape, canvas};
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::f32::consts::{PI, TAU};

/// One of the installed themes.
#[derive(Clone, Copy)]
pub struct Theme(pub &'static dyn Design);

impl PartialEq for Theme {
    fn eq(&self, other: &Self) -> bool {
        self.name() == other.name()
    }
}

impl Eq for Theme {}

impl std::hash::Hash for Theme {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.name().hash(state)
    }
}

impl std::fmt::Debug for Theme {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

static INSTALLED: std::sync::OnceLock<&'static [Theme]> = std::sync::OnceLock::new();

/// The app hands over its themes when it starts. Everything in between knows only what a theme
/// can do, so a change to one of them builds quickly.
pub fn install(list: &'static [Theme]) {
    let _ = INSTALLED.set(list);
}

/// All themes, in the order of the gallery.
pub fn all() -> &'static [Theme] {
    INSTALLED
        .get()
        .expect("`margo_themes_gallery::install` comes first")
}

/// How a theme looks. What it leaves out is drawn in the plain way.
pub trait Design: Sync {
    /// Its name in the gallery and in saved files.
    fn name(&self) -> &'static str;

    /// Names it had before, which saved files may still hold.
    fn old_names(&self) -> &'static [&'static str] {
        &[]
    }

    /// The colour that stands for it in the main window.
    fn sign(&self) -> u32;
    /// Ground, text and accent.
    fn colors(&self) -> [u32; 3];
    /// The second line of a chart.
    fn second(&self, scene: Scene) -> Color;
    /// What lies behind the widgets. `areas` are their places in the 48 by 12 grid.
    fn backdrop(&self, base: El, w: f32, h: f32, areas: &[[f32; 4]]) -> El;

    /// The first of these fonts that is installed is used. Windows 11 always has the last one.
    fn fonts(&self) -> &'static [&'static str] {
        &[]
    }

    /// Where the clock, the sensors, the player and the mixer lie in its picture.
    fn sample(&self) -> [[i32; 4]; 4] {
        [
            [0, 0, 15, 12],
            [15, 0, 18, 12],
            [33, 0, 15, 6],
            [33, 6, 15, 6],
        ]
    }

    /// The heaviest weight that still looks good in its font.
    fn boldest(&self) -> f32 {
        f32::MAX
    }

    /// Whether its letters lean.
    fn slanted(&self) -> bool {
        false
    }

    /// Whether its corners are sharp.
    fn square(&self) -> bool {
        false
    }

    /// The space between widgets, in cells. Below zero they grow into the margin.
    fn gap(&self) -> f32 {
        0.
    }

    /// The colours at the time of day of `scene.sky`.
    fn under(&self, scene: Scene) -> Scene {
        scene
    }

    /// The colours of the `i`th widget at a place in the grid: left, top, width and height.
    fn at(&self, scene: Scene, _kind: usize, _i: usize, _place: [f32; 4]) -> Scene {
        scene
    }

    /// Another colour for one of its drawings, for a theme that shares them.
    fn dye(&self, _scene: Scene, rgb: u32) -> Color {
        hex(rgb)
    }

    /// The grey `l`. Dark greys are surfaces, light ones are text.
    fn shade(&self, scene: Scene, l: f32) -> Color {
        scene.grey(l, scene.fore.g > scene.ground.g)
    }

    /// Whether tiles that bring their own look, such as folders, need the card.
    fn boxed(&self, _scene: Scene) -> bool {
        false
    }

    /// What a widget lies on. `u` is the size of the display against 2560 pixels.
    fn card(&self, _scene: Scene, base: El, _w: f32, _h: f32, _u: f32) -> El {
        base
    }

    fn sensors(&self, v: Values, list: &[Reading], w: f32, h: f32, u: f32) -> El {
        let c = now().map_or(ink(1.), |scene| scene.fore);
        let drawn = sensors::grid(list, w, h, 1.9, |i, r, w, h| {
            sensors::meter(v, i, r, w, h, c)
        });
        card(w, h, u, drawn)
    }

    /// A clock that is more than large numbers.
    fn clock(&self, _stamp: &Stamp, _w: f32, _h: f32) -> Option<El> {
        None
    }

    /// The bar of a volume.
    fn slider(&self, _rail: &Rail) -> Option<Shape> {
        None
    }

    /// A key of the player with the colour of its icon.
    fn key(&self, _d: f32, _primary: bool) -> Option<(El, Color)> {
        None
    }

    /// The picture beside the player, its width, and whether it stands on the left. `played`
    /// goes from 0 to 1.
    fn picture(&self, _w: f32, _h: f32, _played: f32, _plays: bool) -> Option<(El, f32, bool)> {
        None
    }
}

/// The themes in use, by the number in `Deck::names`, which stays with a screen when it moves.
pub type Looks = BTreeMap<usize, Theme>;

impl Theme {
    pub fn name(self) -> &'static str {
        self.design().name()
    }

    pub fn design(self) -> &'static dyn Design {
        self.0
    }

    pub fn parse(name: &str) -> Option<Self> {
        let fits = |t: &Theme| t.name() == name || t.0.old_names().contains(&name);
        all().iter().copied().find(fits)
    }

    /// Its name in commands and tests, such as `night-market`.
    pub fn slug(self) -> String {
        self.name().to_lowercase().replace(' ', "-")
    }

    /// The theme with this slug, for pictures and tests.
    pub fn called(slug: &str) -> Self {
        let mut list = all().iter().copied();
        list.find(|t| t.slug() == slug)
            .unwrap_or_else(|| panic!("no theme is called {slug}"))
    }

    /// The colour that stands for it in the main window.
    pub fn sign(self) -> Color {
        hex(self.design().sign())
    }

    /// The font of the theme, if one of them is installed.
    pub fn family(self) -> Option<rune::Family> {
        thread_local! {static FOUND:RefCell<BTreeMap<&'static str,Option<rune::Family>>> =
        const {RefCell::new(BTreeMap::new())};}
        FOUND.with_borrow_mut(|found| {
            *found.entry(self.name()).or_insert_with(|| {
                self.design()
                    .fonts()
                    .iter()
                    .map(|name| studio::resolve(name))
                    .find(|name| !name.is_empty())
                    .map(|name| rune::Family::intern(&name))
            })
        })
    }
}

/// The time that a theme shows. Pictures for the documentation choose their own.
pub fn clock() -> chrono::DateTime<Local> {
    let now = Local::now();
    #[cfg(debug_assertions)]
    if let Some(hour) = std::env::var("MARGO_HOUR")
        .ok()
        .and_then(|t| t.parse::<f32>().ok())
    {
        let seconds = (hour * 3600.) as u32 % 86_400;
        let time = chrono::NaiveTime::from_num_seconds_from_midnight_opt(seconds, 0);
        return time.and_then(|t| now.with_time(t).single()).unwrap_or(now);
    }
    now
}

pub fn title(theme: Option<Theme>) -> &'static str {
    theme.map_or("Original", Theme::name)
}

pub fn hex(rgb: u32) -> Color {
    Color::srgb(rgb)
}

/// A colour of a drawing, or the one that takes its place in a theme that shares it.
pub fn dye(rgb: u32) -> Color {
    now().map_or(hex(rgb), |scene| scene.theme.design().dye(scene, rgb))
}

pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let mut c = a;
    c.r += (b.r - a.r) * t;
    c.g += (b.g - a.g) * t;
    c.b += (b.b - a.b) * t;
    c.a += (b.a - a.a) * t;
    c
}

/// The theme that is being drawn, with the colours of the widget at hand.
#[derive(Clone, Copy)]
pub struct Scene {
    pub theme: Theme,
    pub ground: Color,
    pub fore: Color,
    pub accent: Color,
    /// Blocks gives every widget the next colour.
    pub turn: usize,
    /// The widget lies across the line where the background changes.
    pub across: bool,
    /// The display stands upright.
    pub tall: bool,
    pub sky: Sky,
}

impl Scene {
    pub fn new(theme: Theme) -> Self {
        let [ground, fore, accent] = theme.design().colors().map(hex);
        Self {
            theme,
            ground,
            fore,
            accent,
            turn: 0,
            across: false,
            tall: false,
            sky: Sky::DUSK,
        }
    }

    /// The same theme at the time of day of `sky`.
    pub fn under(mut self, sky: Sky) -> Self {
        self.sky = sky;
        self.theme.design().under(self)
    }

    /// As light as `plain`, which is a grey, in the hue of the ground. On black it is the
    /// hue of the accent.
    pub fn tinted(self, plain: Color) -> Color {
        let light = |c: Color| 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
        let top = |c: Color| c.r.max(c.g).max(c.b);
        let from = if top(self.ground) > 0.001 {
            self.ground
        } else {
            self.accent
        };
        let k = 1. / top(from);
        let mut hue = from;
        [hue.r, hue.g, hue.b] = [from.r, from.g, from.b].map(|v| 0.12 + 0.88 * v * k);
        let k = light(plain) / light(hue);
        [hue.r, hue.g, hue.b] = [hue.r, hue.g, hue.b].map(|v| (v * k).min(1.));
        hue
    }

    /// For the second line of a chart.
    pub fn second(self) -> Color {
        self.theme.design().second(self)
    }

    /// The same theme for a widget of the board, by its place in the 48 by 12 grid.
    pub fn at(mut self, kind: usize, i: usize, place: [f32; 4]) -> Self {
        let [_, y, _, h] = place;
        self.turn = i;
        self.across = y < 6. && y + h > 6.;
        self.theme.design().at(self, kind, i, place)
    }

    /// The grey `l` between ground and text. On a `dark` ground the surfaces get its hue.
    pub fn grey(self, l: f32, dark: bool) -> Color {
        let t = if l < 0.2 {
            0.
        } else if l < 0.6 {
            // The same step looks bigger on a dark ground.
            (l - 0.2) * if dark { 0.6 } else { 1.1 }
        } else {
            (0.78 + (l - 0.6) * 0.7).min(1.)
        };
        let plain = mix(self.ground, self.fore, t);
        if l > 0.2 && l < 0.6 && dark {
            self.tinted(plain)
        } else {
            plain
        }
    }
}

thread_local! {
    pub static NOW: Cell<Option<Scene>> = const { Cell::new(None) };
    /// Previews draw a screen in a theme it does not have yet.
    pub static TRY: Cell<Option<Option<Theme>>> = const { Cell::new(None) };
    pub static REST: Cell<bool> = const { Cell::new(false) };
}

pub fn now() -> Option<Scene> {
    NOW.get()
}

pub fn within<T>(scene: Option<Scene>, draw: impl FnOnce() -> T) -> T {
    let old = NOW.replace(scene);
    let result = draw();
    NOW.set(old);
    result
}

/// Handles and outlines on top of a screen belong to the window, not to the theme.
pub fn outside<T>(draw: impl FnOnce() -> T) -> T {
    within(None, draw)
}

pub fn trying<T>(theme: Option<Theme>, draw: impl FnOnce() -> T) -> T {
    let old = TRY.replace(Some(theme));
    let result = draw();
    TRY.set(old);
    result
}

/// Its place in the list, for something that only counts. Zero is the original look.
pub fn number(theme: Option<Theme>) -> usize {
    all()
        .iter()
        .position(|t| Some(*t) == theme)
        .map_or(0, |i| i + 1)
}

pub fn numbered(i: usize) -> Option<Theme> {
    all().get(i.checked_sub(1)?).copied()
}

/// The grey `l` in the colours of the theme. Dark greys are surfaces, light ones are text.
pub fn shade(l: f32) -> Option<Color> {
    now().map(|scene| scene.theme.design().shade(scene, l))
}

/// From quiet at 0 to the full accent at 1.
pub fn step(v: f32) -> Option<Color> {
    let scene = now()?;
    Some(mix(scene.ground, scene.accent, 0.45 + 0.55 * v))
}

/// The text on a filled button. On the accent it is what can be read there best.
pub fn over(fill: Color) -> Color {
    on_accent(fill)
        .filter(|_| accent() == Some(fill))
        .unwrap_or_else(|| ink(1.))
}

/// The two ends of the glass that a folder lies on.
pub fn glass_ends() -> Option<[Color; 2]> {
    Some([shade(0.55)?.alpha(0.42), shade(0.34)?.alpha(0.58)])
}

pub fn accent() -> Option<Color> {
    now().map(|scene| scene.accent)
}

/// What lies behind the widgets of the theme.
pub fn ground() -> Option<Color> {
    now().map(|scene| scene.ground)
}

pub fn contrast(a: Color, b: Color) -> f32 {
    let light = |c: Color| 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
    let (a, b) = (light(a), light(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Whether a colour set on a widget can be seen in this theme. White on a white background
/// gives way to the colour of the theme.
pub fn shows(c: Color) -> bool {
    now().is_none_or(|scene| contrast(c, scene.ground) > 2.)
}

/// For an icon on a filled button.
pub fn on_accent(fill: Color) -> Option<Color> {
    let scene = now()?;
    let (a, b) = (scene.fore, scene.ground);
    Some(if contrast(a, fill) >= contrast(b, fill) {
        a
    } else {
        b
    })
}

/// Whether `c` is a text colour of the theme, which a widget's own text colour replaces.
pub fn is_text(c: Color) -> Option<bool> {
    let scene = now()?;
    let far = (c.r - scene.fore.r).abs() + (c.g - scene.fore.g).abs() + (c.b - scene.fore.b).abs();
    Some(c.a > 0.99 && far < 1.)
}

/// The weight closest to the wanted one that looks good in the font of the theme.
pub fn weight(wanted: f32) -> f32 {
    now().map_or(wanted, |scene| wanted.min(scene.theme.design().boldest()))
}

/// Small pictures of a screen stand still.
pub fn at_rest<T>(draw: impl FnOnce() -> T) -> T {
    let old = REST.replace(true);
    let result = draw();
    REST.set(old);
    result
}

pub fn family() -> Option<rune::Family> {
    now()?.theme.family()
}

/// Whether tiles that bring their own look, such as folders, need the card of the theme.
pub fn boxed() -> bool {
    now().is_some_and(|scene| scene.theme.design().boxed(scene))
}

/// Whether the letters of the theme lean.
pub fn slanted() -> bool {
    now().is_some_and(|scene| scene.theme.design().slanted())
}

pub fn square() -> bool {
    now().is_some_and(|scene| scene.theme.design().square())
}

/// `areas` are the places of the widgets in the 48 by 12 grid.
pub fn backdrop(w: f32, h: f32, areas: &[[f32; 4]]) -> Option<El> {
    let base = el().absolute(0., 0.).size(w, h).inert();
    Some(now()?.theme.design().backdrop(base, w, h, areas))
}

/// What a widget lies on. `u` is the size of the display against 2560 pixels.
pub fn card(w: f32, h: f32, u: f32, content: El) -> El {
    let base = el().size(w, h).center();
    let base = match now() {
        Some(scene) => scene.theme.design().card(scene, base, w, h, u),
        None => base,
    };
    base.child(content)
}

/// A volume bar in the style of the theme. `x` is the middle of the handle, `level` 0 to 1.
pub fn slider(w: f32, h: f32, bar: f32, x: f32, level: f32, c: Color) -> Option<El> {
    let rail = Rail {
        w,
        bar,
        x,
        y: h / 2.,
        end: w - bar / 2.,
        level,
        c,
    };
    let shape = now()?.theme.design().slider(&rail)?;
    Some(canvas(shape).absolute(0., 0.).size(w, h))
}

/// A key of the player with the color of its icon.
pub fn key(d: f32, primary: bool) -> Option<(El, Color)> {
    now()?.theme.design().key(d, primary)
}

/// The picture beside the player and its width, `played` from 0 to 1, and whether it stands
/// on the left. The reels turn while something plays.
pub fn picture(w: f32, h: f32, played: f32, plays: bool) -> Option<(El, f32, bool)> {
    let design = now()?.theme.design();
    if w < h * 1.75 {
        return None;
    }
    design.picture(w, h, played, plays)
}

// ---- Saving

/// The themes in the order of the screens, before the names of the screens. Older versions
/// skip what they do not know.
pub fn write(bytes: &mut Vec<u8>, looks: &Looks, names: &[usize]) {
    let list: Vec<&str> = names
        .iter()
        .map(|n| looks.get(n).map_or("", |t| t.name()))
        .collect();
    let start = bytes.len();
    serde_json::to_writer(&mut *bytes, &list).expect("strings serialize into a byte buffer");
    bytes.extend(((bytes.len() - start) as u32).to_le_bytes());
    bytes.extend(b"THEM");
}

pub fn read(bytes: &[u8], names: &[usize]) -> Looks {
    // Take a part with its length and mark off the end.
    fn part<'a>(data: &'a [u8], mark: &[u8]) -> Option<(&'a [u8], &'a [u8])> {
        let data = data.strip_suffix(mark)?;
        let (rest, len) = data.split_at_checked(data.len().checked_sub(4)?)?;
        let size = u32::from_le_bytes(len.try_into().ok()?) as usize;
        rest.split_at_checked(rest.len().checked_sub(size)?)
    }

    let load = || {
        let end = bytes.len().checked_sub(4 * names.len() + 4)?;
        let (rest, _) = part(bytes.get(..end)?, b"TITL")?;
        let (_, json) = part(rest, b"THEM")?;
        let list: Vec<String> = serde_json::from_slice(json).ok()?;
        Some(from_list(&list, names))
    };
    load().unwrap_or_default()
}

pub fn from_list(list: &[String], names: &[usize]) -> Looks {
    names
        .iter()
        .zip(list)
        .filter_map(|(&n, name)| Some((n, Theme::parse(name)?)))
        .collect()
}

// ---- The page in Preferences

/// The theme that is picked in the gallery and the screens that are ticked.
#[derive(Clone, Default)]
pub struct Draft {
    pub pick: Option<Theme>,
    pub ticks: BTreeSet<usize>,
    /// How far the screens are scrolled.
    pub offset: f32,
}
