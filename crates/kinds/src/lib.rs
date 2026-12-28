//! The number of each widget. Saved screens have these numbers in them, so they never change.

macro_rules! kinds {
    ($($name:ident = $number:literal,)*) => {
        $(pub const $name: usize = $number;)*

        /// Every widget, in the order of the numbers.
        pub const ALL: &[(&str, usize)] = &[$((stringify!($name), $number)),*];
    };
}

kinds! {
    CLOCK = 0,
    PROCESSOR = 1,
    MEMORY = 2,
    VOLUME = 3,
    TRANSPORT = 4,
    FOCUS = 5,
    CALENDAR = 6,
    LAUNCH = 7,
    SYSTEM = 8,
    EMPTY = 9,
    SENSORS = 10,
    SENSOR_VALUES = 11,
    CLOCK_FACE = 12,
    WEATHER = 13,
    MIXER = 14,
    SENSOR_LIST = 15,
    CHRONOGRAPH = 16,
    COIN = 17,
    AIR = 18,
    TOUCHPAD = 19,
    KEYBOARD = 20,
    IMAGE = 21,
    SLIDESHOW = 22,
    NOTIFICATIONS = 23,
    DAYLIGHT = 24,
    WORLD_CLOCK = 25,
    PROGRESS = 26,
    COUNTDOWN = 27,
    COUNTER = 28,
    DICE = 29,
    MUTE = 30,
    SWITCH_AUDIO = 31,
    WIND = 32,
    UPTIME = 33,
    SCREEN_JUMP = 34,
    THREADS = 35,
    RESOURCES = 36,
    ACTIVITY = 37,
    TEMPERATURE = 38,
    WEEK = 39,
    BINARY_CLOCK = 40,
    SCOREBOARD = 41,
    WATER = 42,
    TEMPO = 43,
    REST = 44,
    DRIVES = 45,
    NETWORK = 46,
    BATTERY = 47,
    STOCK = 48,
    CRYPTO = 49,
    EXCHANGE = 50,
    RSS = 51,
    REPOSITORY = 52,
    CI = 53,
    RELEASES = 54,
    PULLS = 55,
    NPM = 56,
    CHECKLIST = 57,
    NOTE = 58,
    DEADLINE = 59,
    FOLDER = 60,
    RESOURCE_TRENDS = 61,
    TRAFFIC = 62,
    DRIVE_COMPARISON = 63,
    TOP_THREADS = 64,
    THREAD_SPREAD = 65,
    LOAD_TIMELINE = 66,
    LOAD_RANGE = 67,
    LOAD_HISTOGRAM = 68,
    LOAD_CORRELATION = 69,
    MEMORY_SPLIT = 70,
    TRAFFIC_SPLIT = 71,
    SPEED_PEAKS = 72,
    THERMAL = 73,
    MIXER_LEVELS = 74,
    GPU_HEAT = 75,
    CUSTOM_CHART = 76,
    NOW_PLAYING = 77,
    MUSIC = 78,
    DISCORD = 79,
    MACRO = 80,
    EVENTS = 81,
    TIMERS = 82,
    CLIPBOARD = 83,
    GAME = 84,
    LYRICS = 85,
    OBS = 86,
    LIGHTS = 87,
    BATTERIES = 88,
    OPEN_APPS = 89,
    APP_DETAILS = 90,
    SHARES = 91,
    MEMORY_BLOCKS = 92,
    BUSIEST = 93,
    ONE_APP = 94,
    STUCK = 95,
    APP_ICONS = 96,
    TWITCH_LIVE = 97,
    TWITCH_CHAT = 98,
    TWITCH_CHANNEL = 99,
    TWITCH_STREAM = 100,
    TWITCH_EVENTS = 101,
    TWITCH_ASK = 102,
    TWITCH_ADS = 103,
    TWITCH_RAID = 104,
    UNIFI_INTERNET = 105,
    UNIFI_EQUIPMENT = 106,
    UNIFI_NEW = 107,
    UNIFI_GUEST = 108,
    UNIFI_PORTS = 109,
    UNIFI_BELL = 110,
    UNIFI_CAMERAS = 111,
    UNIFI_HOME = 112,
    UNIFI_ROOMS = 113,
    UNIFI_DEVICES = 114,
    RAIN = 115,
    AGENTS = 116,
    POWER = 117,
    HOUSE = 118,
    MESSAGES = 119,
    LAG = 120,
    RACE = 121,
    DAY = 122,
    OWN = 123,
}

/// The widget with a name such as `now-playing`.
pub fn named(name: &str) -> Option<usize> {
    let name = name.replace('-', "_").to_uppercase();
    ALL.iter().find(|(n, _)| *n == name).map(|(_, k)| *k)
}

/// A clock of any style.
pub fn is_clock(kind: usize) -> bool {
    matches!(kind, CLOCK | CLOCK_FACE)
}

/// Shows the sensors that the person chose.
pub fn is_sensors(kind: usize) -> bool {
    matches!(kind, SENSORS | SENSOR_VALUES)
}

/// Shows a file of the person: a picture, a video or a folder with pictures.
pub fn is_picture(kind: usize) -> bool {
    matches!(kind, IMAGE | SLIDESHOW)
}

/// Shows something from Twitch.
pub fn is_twitch(kind: usize) -> bool {
    matches!(kind, TWITCH_LIVE..=TWITCH_RAID)
}

/// Shows something from a UniFi console.
pub fn is_unifi(kind: usize) -> bool {
    matches!(kind, UNIFI_INTERNET..=UNIFI_DEVICES)
}

/// Can be drawn as any chart.
pub fn is_chart(kind: usize) -> bool {
    matches!(kind, THREADS..=TEMPERATURE | RESOURCE_TRENDS..=CUSTOM_CHART)
}

/// Can show the graphics card or a sensor of Libre Hardware Monitor.
pub fn reads_sensors(kind: usize) -> bool {
    is_sensors(kind) || is_chart(kind) || matches!(kind, SENSOR_LIST | GAME)
}

/// Counts something, which stays when Margo closes.
pub fn is_counter(kind: usize) -> bool {
    matches!(kind, COUNTER | COIN | DICE | SCOREBOARD..=REST)
}

/// Can have settings that no other widget of its kind shares.
pub fn has_settings(kind: usize) -> bool {
    is_sensors(kind)
        || matches!(
            kind,
            SENSOR_LIST | THREADS..=TEMPERATURE | DRIVES..=CUSTOM_CHART | MACRO..
        )
}

/// Holds something of its own, so that a copy needs an id of its own too.
pub fn is_own(kind: usize) -> bool {
    is_picture(kind) || is_counter(kind) || has_settings(kind)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_follow_each_other() {
        assert!(ALL.iter().enumerate().all(|(i, (_, kind))| i == *kind));
    }

    #[test]
    fn names_are_found_as_scripts_write_them() {
        assert_eq!(named("now-playing"), Some(NOW_PLAYING));
        assert_eq!(named("ci"), Some(CI));
        assert_eq!(named("nothing"), None);
    }
}
