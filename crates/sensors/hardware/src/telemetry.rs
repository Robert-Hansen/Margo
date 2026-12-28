pub use margo_platform::telemetry::run;

use margo_platform::language;
#[cfg(any(windows, test))]
use margo_platform::t;

#[cfg(windows)]
use audio::*;
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
#[cfg(windows)]
use windows::{
    Win32::{
        Devices::FunctionDiscovery::PKEY_Device_FriendlyName,
        Media::Audio::{Endpoints::IAudioEndpointVolume, *},
        System::Com::{StructuredStorage::*, *},
    },
    core::{Interface, PWSTR, Result},
};

#[derive(Clone, Default)]
pub struct Climate {
    pub temp: i32,
    pub code: i32,
    pub wind: i32,
    pub low: i32,
    pub high: i32,
    pub rise: String,
    pub set: String,
    pub hourly: Vec<(String, i32, i32)>,
    /// How many seconds the clock of the place is ahead of UTC. None where it is that of this
    /// computer.
    pub offset: Option<i32>,
}

impl Climate {
    /// The time where the weather is.
    pub fn clock<T: chrono::TimeZone>(&self, now: chrono::DateTime<T>) -> chrono::NaiveDateTime {
        match self.offset {
            Some(ahead) => now.naive_utc() + chrono::Duration::seconds(ahead.into()),
            None => now.naive_local(),
        }
    }

    /// Whether the sun is down there at a time such as 07:12.
    pub fn night(&self, time: &str) -> bool {
        !(self.rise.as_str()..self.set.as_str()).contains(&time)
    }
}

#[derive(Clone, Default)]
pub struct Channel {
    pub id: String,
    pub name: String,
    pub level: f32,
    pub muted: bool,
}

/// What was looked at already. Before that, an empty list says nothing.
#[derive(Clone, Copy, Default)]
pub struct Looked {
    pub drives: bool,
    pub graphics: bool,
    pub sound: bool,
}

#[derive(Clone, Default)]
pub struct Data {
    pub city: String,
    pub hardware: Vec<crate::devices::Sensor>,
    pub remote: Vec<String>,
    pub gpu_metrics: Vec<crate::devices::Sensor>,
    pub drives: Vec<(String, u64, u64)>,
    pub looked: Looked,
    pub rates: Option<[f64; 2]>,
    pub power: Option<(u8, u8, u32)>,
    pub air: Option<[f64; 3]>,
    /// Temperature and load of the main graphics card. Not every card tells both.
    pub gpu: [Option<f32>; 2],
    pub weather: Option<Climate>,
    /// When the weather and the air were read, and whether the last question had no answer.
    pub sky_at: [Option<i64>; 2],
    pub silent: [bool; 2],
    pub channels: Vec<Channel>,
    pub audio_error: Option<&'static str>,
}

/// The same with made up apps and places, for the pictures in the documentation.
#[cfg(debug_assertions)]
pub fn sampled(mut data: Data) -> Data {
    data.city = "Copenhagen".into();
    data.audio_error = None;
    data.rates = Some([4.1e6, 0.5e6]);
    data.weather = Some(Climate {
        temp: 6,
        code: 2,
        wind: 14,
        low: 3,
        high: 8,
        rise: "06:10".into(),
        set: "20:30".into(),
        hourly: (0..6)
            .map(|i| (format!("{:02}:00", 12 + i), 6 - i / 2, 2))
            .collect(),
        offset: None,
    });
    data.gpu = [Some(54.), Some(38.)];
    for (key, value) in [("gpu-temp", 54.), ("gpu-load", 38.)] {
        if let Some(sensor) = data.gpu_metrics.iter_mut().find(|m| m.key == key) {
            sensor.value = Some(value)
        }
    }
    data.channels = [
        ("Output:1", "Speakers", 0.62),
        ("Input:1", "Microphone", 0.8),
        ("music", "Music", 0.74),
        ("browser", "Browser", 0.45),
        ("game", "Game", 0.9),
        ("chat", "Voice chat", 0.66),
    ]
    .map(|(id, name, level)| Channel {
        id: id.into(),
        name: name.into(),
        level,
        muted: false,
    })
    .into();
    data
}

pub type Feed = Arc<Mutex<Data>>;

pub enum Change {
    Level(String, Option<f32>),
    Cycle { input: bool, forward: bool },
}

/// Traffic inside the computer passes the real connection as well, or not at all.
pub fn real(network: &str) -> bool {
    const INSIDE: [&str; 11] = [
        "lo", "docker", "veth", "br-", "virbr", "tun", "utun", "tap", "awdl", "llw", "bridge",
    ];
    cfg!(windows) || !INSIDE.iter().any(|p| network.starts_with(p))
}

/// Linux and macOS list parts of themselves next to the drives of the user.
pub fn wanted(place: &str) -> bool {
    const PARTS: [&str; 9] = [
        "/System/",
        "/private/",
        "/snap",
        "/var/",
        "/boot",
        "/run/",
        "/dev",
        "/sys",
        "/etc/",
    ];
    // Sticks and external drives are below /run/media on some systems.
    cfg!(windows) || place.starts_with("/run/media/") || !PARTS.iter().any(|p| place.starts_with(p))
}

/// A thread that a tool can tell from the others.
pub fn named(name: &str, job: impl FnOnce() + Send + 'static) {
    let _ = thread::Builder::new().name(name.into()).spawn(job);
}

/// Logs when a service stops answering, and when it answers again.
fn follow(service: &str, failing: &mut bool, answers: bool) {
    if std::mem::replace(failing, !answers) != answers {
        return;
    }
    if answers {
        margo_log::info("weather", format!("The {service} service answers again"))
    } else {
        let text = format!("The {service} service does not answer");
        margo_log::warning("weather", text)
    }
}

/// Logs a problem with the sound, once until it is another one or gone.
pub(crate) fn tell(told: &mut Option<&'static str>, error: Option<&'static str>) {
    if std::mem::replace(told, error) != error
        && let Some(error) = error
    {
        let text = language::source(error);
        margo_log::warning("sensors", text.as_deref().unwrap_or("A sound problem"))
    }
}

/// Old weather is better than none, up to here.
const STALE: i64 = 3 * 3600;

/// Shows a new answer. When there is none, the last one stays for a while.
fn keep<T>(shown: &mut Option<T>, new: Option<T>, since: &mut Option<i64>, now: i64) {
    if new.is_some() {
        *shown = new;
        *since = Some(now)
    } else if since.is_none_or(|at| now - at > STALE) {
        *shown = None
    }
}

/// Seconds since 1970. Unlike the waiting of a thread, this goes on while the computer sleeps.
fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |t| t.as_secs() as i64)
}

/// Waits this long, and then until somebody can see what this reads.
fn rest(seconds: u64, wanted: &AtomicBool, feed: &Feed, forget: fn(&mut Data)) {
    thread::sleep(Duration::from_secs(seconds));
    if !wanted.load(Ordering::Relaxed) {
        // Later, these would look like new values.
        forget(&mut feed.lock().unwrap());
        while !wanted.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_secs(1))
        }
    }
}

/// How often a monitoring program may miss a question before its sensors are gone: a minute.
const MISSES: u32 = 12;

/// How long a problem with the sound shows.
#[cfg(windows)]
const SHOWN: Duration = Duration::from_secs(5);

/// The sensors stay in the lists, without a value.
fn blank(sensors: &mut [crate::devices::Sensor]) {
    for sensor in sensors {
        sensor.value = None
    }
}

pub fn start() -> (Feed, mpsc::Sender<Change>) {
    let feed = Feed::default();
    let stats = feed.clone();
    named("network", move || {
        #[cfg(windows)]
        use windows::Win32::System::Power::*;

        #[cfg(not(windows))]
        let mut turn = 0u32;
        let mut networks = sysinfo::Networks::new_with_refreshed_list();
        let mut last = std::time::Instant::now();
        loop {
            #[cfg(windows)]
            {
                let mut power = SYSTEM_POWER_STATUS::default();
                // SAFETY: `power` is alive and has the right type.
                let status = unsafe { GetSystemPowerStatus(&mut power) }.ok().map(|()| {
                    (
                        power.ACLineStatus,
                        power.BatteryLifePercent,
                        power.BatteryLifeTime,
                    )
                });
                {
                    stats.lock().unwrap().power = status;
                }
            }
            #[cfg(not(windows))]
            {
                if turn.is_multiple_of(20) {
                    let power = crate::unix::power();
                    stats.lock().unwrap().power = power
                }
                turn = turn.wrapping_add(1)
            }
            thread::sleep(Duration::from_secs(1));
            networks.refresh(true);
            let seconds = last.elapsed().as_secs_f64().max(0.001);
            last = std::time::Instant::now();
            let mut rates = [0., 0.];
            for (_, n) in networks.iter().filter(|(name, _)| real(name)) {
                rates[0] += n.received() as f64 / seconds;
                rates[1] += n.transmitted() as f64 / seconds;
            }
            stats.lock().unwrap().rates = Some(rates);
        }
    });
    let disks = feed.clone();
    named("drives", move || {
        loop {
            let list = sysinfo::Disks::new_with_refreshed_list();
            let mut drives: Vec<_> = list
                .iter()
                .filter(|d| d.total_space() > 0 && wanted(&d.mount_point().to_string_lossy()))
                .map(|d| {
                    (
                        d.mount_point().display().to_string(),
                        d.available_space(),
                        d.total_space(),
                    )
                })
                .collect();
            let network = crate::devices::mapped();
            let remote = network.iter().map(|d| d.0.clone()).collect::<Vec<_>>();
            drives.retain(|d| !remote.contains(&d.0));
            drives.sort();
            drives.extend(network);
            {
                let mut data = disks.lock().unwrap();
                data.drives = drives;
                data.remote = remote;
                data.looked.drives = true
            }
            // How full a drive is changes slowly, so the last numbers stay.
            rest(30, &crate::DRIVES, &disks, |_| ());
        }
    });
    let gpu = feed.clone();
    let hardware = feed.clone();
    named("hardware", move || {
        let mut missed = MISSES;
        loop {
            let readings = crate::devices::monitor(missed);
            let gone = readings.is_empty();
            missed = if gone { missed.saturating_add(1) } else { 0 };
            {
                let mut data = hardware.lock().unwrap();
                if gone && missed <= MISSES {
                    // It may only be starting again.
                    blank(&mut data.hardware)
                } else {
                    data.hardware = readings
                }
            }
            let delay = if missed <= MISSES { 5 } else { 60 };
            rest(delay, &crate::MONITOR, &hardware, |data| {
                blank(&mut data.hardware)
            });
        }
    });
    named("graphics card", move || {
        let mut cards = crate::graphics::Reader::open();
        loop {
            let metrics = cards.read();
            let get = |key: &str| metrics.iter().find(|m| m.key == key).and_then(|v| v.value);
            let current = ["gpu-temp", "gpu-load"].map(get);
            let any = !metrics.is_empty();
            {
                let mut data = gpu.lock().unwrap();
                data.gpu = current;
                data.gpu_metrics = metrics;
                data.looked.graphics = true
            }
            rest(if any { 3 } else { 60 }, &crate::SEEN, &gpu, |data| {
                data.gpu = [None; 2];
                blank(&mut data.gpu_metrics)
            });
        }
    });
    let sky = feed.clone();
    named("weather", move || {
        let mut failing = [false; 2];
        let mut shown = None;
        loop {
            let place = location();
            if let Some((name, lat, lon)) = &place {
                if shown != place {
                    let mut data = sky.lock().unwrap();
                    data.city = name.clone();
                    data.weather = None;
                    data.air = None;
                    data.sky_at = [None; 2];
                    data.silent = [false; 2];
                    shown = place.clone()
                }
                let reading = weather(*lat, *lon);
                follow("weather", &mut failing[0], reading.is_some());
                let wait = if reading.is_some() { 900 } else { 90 };
                {
                    let data = &mut *sky.lock().unwrap();
                    data.silent[0] = reading.is_none();
                    keep(&mut data.weather, reading, &mut data.sky_at[0], now())
                }
                let air = air_quality(*lat, *lon);
                follow("air quality", &mut failing[1], air.is_some());
                {
                    let data = &mut *sky.lock().unwrap();
                    data.silent[1] = air.is_none();
                    keep(&mut data.air, air, &mut data.sky_at[1], now())
                }
                let asked = now();
                // The clock may also be set back.
                while (asked..asked + wait).contains(&now()) && location() == place {
                    thread::sleep(Duration::from_secs(1))
                }
            } else {
                thread::sleep(Duration::from_secs(1))
            }
        }
    });
    let (send, recv) = mpsc::channel();
    #[cfg(windows)]
    {
        let sound = feed.clone();
        named("sound", move || {
            // Keep COM objects and their lifetime entirely on the audio thread.
            let Some(_com) = Com::start() else {
                sound.lock().unwrap().looked.sound = true;
                return;
            };
            let mut devices = read_audio().unwrap_or_default();
            let mut told = None;
            let mut failed: Option<std::time::Instant> = None;
            loop {
                {
                    let mut data = sound.lock().unwrap();
                    data.channels = devices.iter().map(|(c, _)| c.clone()).collect();
                    data.looked.sound = true;
                    if failed.is_some_and(|at| at.elapsed() >= SHOWN) {
                        failed = None;
                        data.audio_error = None
                    }
                }
                match recv.recv_timeout(Duration::from_secs(2)) {
                    Ok(Change::Level(id, value)) => {
                        if let Some((c, v)) = devices.iter_mut().find(|(c, _)| c.id == id) {
                            let error = v.set(value, !c.muted).err();
                            if error.is_none() {
                                if let Some(level) = value {
                                    c.level = level
                                } else {
                                    c.muted = !c.muted
                                }
                            }
                            let error = error.map(|_| t!("mixer-volume-unavailable"));
                            tell(&mut told, error);
                            failed = error.map(|_| std::time::Instant::now());
                            sound.lock().unwrap().audio_error = error;
                        }
                    }
                    Ok(Change::Cycle { input, forward }) => {
                        let outcome = cycle(input, forward);
                        devices = read_audio().unwrap_or_default();
                        let error = match outcome {
                            Ok(true) => None,
                            Ok(false) => Some(t!("mixer-only-one-device")),
                            Err(_) => Some(t!("mixer-switch-failed")),
                        };
                        tell(&mut told, error);
                        failed = error.map(|_| std::time::Instant::now());
                        sound.lock().unwrap().audio_error = error;
                    }
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    Err(mpsc::RecvTimeoutError::Timeout) => {
                        devices = read_audio().unwrap_or_default()
                    }
                }
            }
        });
    }
    #[cfg(not(windows))]
    {
        let sound = feed.clone();
        named("sound", move || crate::unix::sound(sound, recv));
    }
    (feed, send)
}

pub type Location = (String, f64, f64);

pub fn location() -> Option<Location> {
    serde_json::from_slice(&std::fs::read("weather-location.json").ok()?).ok()
}

pub fn set_location(location: Location) -> bool {
    if !(-90.0..=90.0).contains(&location.1) || !(-180.0..=180.0).contains(&location.2) {
        return false;
    }
    std::fs::write(
        "weather-location.json",
        serde_json::to_vec(&location).unwrap(),
    )
    .is_ok()
}

pub fn air_quality(lat: f64, lon: f64) -> Option<[f64; 3]> {
    let reply = run(
        "curl.exe",
        &[
            "-fsS",
            "--max-time",
            "8",
            &format!(
                "https://air-quality-api.open-meteo.com/v1/air-quality?latitude={lat}&longitude={lon}&current=european_aqi,pm2_5,pm10"
            ),
        ],
    )?;
    let v: serde_json::Value = serde_json::from_str(&reply).ok()?;
    let c = &v["current"];
    Some([
        c["european_aqi"].as_f64()?,
        c["pm2_5"].as_f64()?,
        c["pm10"].as_f64()?,
    ])
}

pub fn weather(lat: f64, lon: f64) -> Option<Climate> {
    let json = run(
        "curl.exe",
        &[
            "-fsS",
            "--max-time",
            "8",
            &format!(
                "https://api.open-meteo.com/v1/forecast?latitude={lat}&longitude={lon}&current=temperature_2m,weather_code,wind_speed_10m&daily=temperature_2m_max,temperature_2m_min,sunrise,sunset&timezone=auto&forecast_days=2&hourly=temperature_2m,weather_code"
            ),
        ],
    )?;
    let v: serde_json::Value = serde_json::from_str(&json).ok()?;
    let c = &v["current"];
    let d = &v["daily"];
    let h = &v["hourly"];
    let now = c["time"].as_str()?;
    let hourly = h["time"]
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
        .filter_map(|(i, time)| {
            let time = time.as_str()?;
            if time <= now {
                return None;
            }
            Some((
                time.get(11..13)?.into(),
                h["temperature_2m"][i].as_f64()?.round() as i32,
                h["weather_code"][i].as_i64()? as i32,
            ))
        })
        .take(6)
        .collect();
    Some(Climate {
        hourly,
        temp: c["temperature_2m"].as_f64()?.round() as i32,
        code: c["weather_code"].as_i64()? as i32,
        wind: c["wind_speed_10m"].as_f64()?.round() as i32,
        low: d["temperature_2m_min"][0].as_f64()?.round() as i32,
        high: d["temperature_2m_max"][0].as_f64()?.round() as i32,
        rise: d["sunrise"][0].as_str()?.get(11..16)?.into(),
        set: d["sunset"][0].as_str()?.get(11..16)?.into(),
        offset: v["utc_offset_seconds"].as_i64().map(|n| n as i32),
    })
}

#[cfg(windows)]
mod audio {
    use super::*;

    pub(super) enum Volume {
        Device(IAudioEndpointVolume),
        App(ISimpleAudioVolume),
    }

    /// COM on this thread. What is made after it goes away before it.
    pub(super) struct Com;

    impl Com {
        pub(super) fn start() -> Option<Self> {
            // SAFETY: Nothing on this thread has started it another way.
            let done = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
            done.is_ok().then_some(Self)
        }
    }

    impl Drop for Com {
        fn drop(&mut self) {
            // SAFETY: It was started once on this thread, and its objects are gone.
            unsafe { CoUninitialize() }
        }
    }

    impl Volume {
        pub(super) fn set(&self, value: Option<f32>, mute: bool) -> Result<()> {
            let ctx = std::ptr::null();
            // SAFETY: The control is alive, and the context may be null.
            unsafe {
                match (self, value) {
                    (Self::Device(v), Some(x)) => v.SetMasterVolumeLevelScalar(x, ctx),
                    (Self::Device(v), None) => v.SetMute(mute, ctx),
                    (Self::App(v), Some(x)) => v.SetMasterVolume(x, ctx),
                    (Self::App(v), None) => v.SetMute(mute, ctx),
                }
            }
        }
    }

    // All strings below are allocated by Core Audio or PropVariantToStringAlloc.
    unsafe fn owned(p: PWSTR) -> String {
        // SAFETY: The caller gives a text that Windows made for us. It is read before it
        // is freed, once.
        unsafe {
            let s = p.to_string().unwrap_or_default();
            CoTaskMemFree(Some(p.0.cast()));
            s
        }
    }

    thread_local! {
        /// The names of the apps by their sound session. Looking one up reads all processes.
        static NAMES: std::cell::RefCell<std::collections::HashMap<String, String>> =
            Default::default();
    }

    fn app_name(session: &str, pid: u32) -> Option<String> {
        if let Some(name) = NAMES.with_borrow(|all| all.get(session).cloned()) {
            return Some(name);
        }
        let pid = sysinfo::Pid::from_u32(pid);
        let mut sys = sysinfo::System::new();
        sys.refresh_processes_specifics(
            sysinfo::ProcessesToUpdate::Some(&[pid]),
            true,
            sysinfo::ProcessRefreshKind::nothing(),
        );
        let name = sys.process(pid)?.name().to_string_lossy();
        let name = name.trim_end_matches(".exe").to_string();
        NAMES.with_borrow_mut(|all| all.insert(session.into(), name.clone()));
        Some(name)
    }

    fn endpoint(d: &IMMDevice, role: &str) -> Result<(Channel, Volume)> {
        // SAFETY: This thread has COM running. Every text goes through `owned` once, and
        // `prop` is cleared once.
        unsafe {
            let v = d.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None)?;
            let mut prop = d
                .OpenPropertyStore(STGM_READ)?
                .GetValue(&PKEY_Device_FriendlyName)?;
            let name = PropVariantToStringAlloc(&prop).map_or_default(|p| owned(p));
            PropVariantClear(&mut prop)?;
            let channel = Channel {
                id: format!("{role}:{}", owned(d.GetId()?)),
                name,
                level: v.GetMasterVolumeLevelScalar()?,
                muted: v.GetMute()?.as_bool(),
            };
            Ok((channel, Volume::Device(v)))
        }
    }

    pub(super) fn read_audio() -> Result<Vec<(Channel, Volume)>> {
        let mut rows = vec![];
        // SAFETY: This thread has COM running, and every text goes through `owned` once.
        unsafe {
            let devices: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            for (flow, role) in [(eRender, "Output"), (eCapture, "Input")] {
                // One device that fails, or was just unplugged, must not hide the others.
                rows.extend(
                    devices
                        .GetDefaultAudioEndpoint(flow, eConsole)
                        .and_then(|d| endpoint(&d, role)),
                )
            }
            if let Ok(d) = devices.GetDefaultAudioEndpoint(eRender, eConsole)
                && let Ok(mgr) = d.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None)
                && let Ok(list) = mgr.GetSessionEnumerator()
            {
                for i in 0..list.GetCount()? {
                    let Ok(session) = list.GetSession(i) else {
                        continue;
                    };
                    let Ok(info) = session.cast::<IAudioSessionControl2>() else {
                        continue;
                    };
                    let Ok(v) = session.cast::<ISimpleAudioVolume>() else {
                        continue;
                    };
                    let Ok(instance) = info.GetSessionInstanceIdentifier() else {
                        continue;
                    };
                    let id = owned(instance);
                    let Ok(pid) = info.GetProcessId() else {
                        continue;
                    };
                    let name = if pid == 0 {
                        t!("mixer-system-sounds").into()
                    } else {
                        let Some(name) = app_name(&id, pid) else {
                            continue;
                        };
                        name
                    };
                    let (Ok(level), Ok(mute)) = (v.GetMasterVolume(), v.GetMute()) else {
                        continue;
                    };
                    rows.push((
                        Channel {
                            id,
                            name,
                            level,
                            muted: mute.as_bool(),
                        },
                        Volume::App(v),
                    ));
                }
            }
        }
        // Apps that are gone make room.
        NAMES.with_borrow_mut(|all| all.retain(|id, _| rows.iter().any(|(c, _)| c.id == *id)));
        Ok(rows)
    }

    // IPolicyConfig is an undocumented Windows interface. Use only its exact IID.
    // ABI reference: https://github.com/LizardByte/Sunshine/blob/master/src/platform/windows/PolicyConfig.h
    use windows::core::{GUID, HRESULT, IUnknown_Vtbl, PCWSTR};

    windows::core::imp::define_interface!(
        Policy,
        PolicyVtable,
        0xf8679f50_850a_41cf_9c72_430f290290c8
    );

    #[repr(C)]
    pub struct PolicyVtable {
        base: IUnknown_Vtbl,
        unused: [usize; 10],
        set_default: unsafe extern "system" fn(*mut std::ffi::c_void, PCWSTR, ERole) -> HRESULT,
    }

    fn policy() -> Result<Policy> {
        // SAFETY: This thread has COM running, and `Policy` describes the object of this
        // number.
        unsafe {
            CoCreateInstance(
                &GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9),
                None,
                CLSCTX_ALL,
            )
        }
    }

    fn endpoints(input: bool) -> Result<(Vec<String>, usize)> {
        // SAFETY: This thread has COM running. Every text goes through `owned` once.
        unsafe {
            let devices: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let flow = if input { eCapture } else { eRender };
            let current = owned(devices.GetDefaultAudioEndpoint(flow, eConsole)?.GetId()?);
            let list = devices.EnumAudioEndpoints(flow, DEVICE_STATE_ACTIVE)?;
            let mut ids = vec![];
            for i in 0..list.GetCount()? {
                ids.push(owned(list.Item(i)?.GetId()?))
            }
            let pos = ids
                .iter()
                .position(|id| *id == current)
                .ok_or_else(windows::core::Error::empty)?;
            Ok((ids, pos))
        }
    }

    pub(super) fn cycle(input: bool, forward: bool) -> Result<bool> {
        let (ids, pos) = endpoints(input)?;
        if ids.len() < 2 {
            return Ok(false);
        }
        let delta = if forward { 1 } else { ids.len() - 1 };
        let target = &ids[(pos + delta) % ids.len()];
        let wide: Vec<_> = target.encode_utf16().chain([0]).collect();
        let p = policy()?;
        for role in [eConsole, eMultimedia] {
            // The string stays alive through both synchronous calls. Never change eCommunications.
            // SAFETY: The text ends in zero and lives through the call, and the table
            // has this function in this place.
            unsafe { (p.vtable().set_default)(p.as_raw(), PCWSTR(wide.as_ptr()), role).ok()? }
        }
        Ok(true)
    }

    #[cfg(test)]
    mod tests {
        #[test]
        #[ignore = "requires local Windows audio endpoints"]
        fn enumerate_without_switching() {
            let _com = super::Com::start().unwrap();
            drop(super::policy().unwrap());
            for input in [false, true] {
                let (ids, current) = super::endpoints(input).unwrap();
                assert!(current < ids.len());
                println!("input={input} active devices={}", ids.len());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_has_its_own_clock() {
        let mut there = Climate {
            rise: "06:10".into(),
            set: "20:30".into(),
            ..Default::default()
        };
        let now = chrono::DateTime::from_timestamp(0, 0).unwrap();
        assert_eq!(there.clock(now).format("%H:%M").to_string(), "00:00");
        there.offset = Some(-5 * 3600);
        assert_eq!(there.clock(now).format("%H:%M").to_string(), "19:00");
        let night = ["06:09", "06:10", "20:29", "20:30"].map(|t| there.night(t));
        assert_eq!(night, [true, false, false, true]);
    }

    #[test]
    fn the_last_weather_stays_for_a_while() {
        let (mut shown, mut since) = (None, None);
        keep(&mut shown, None, &mut since, 0);
        assert_eq!(shown, None);
        keep(&mut shown, Some(1), &mut since, 100);
        keep(&mut shown, None, &mut since, 200);
        assert_eq!((shown, since), (Some(1), Some(100)));
        keep(&mut shown, Some(2), &mut since, 300);
        assert_eq!(shown, Some(2));
        keep(&mut shown, None, &mut since, 301 + STALE);
        assert_eq!(shown, None);
    }

    /// Each text as often as it was logged. The same again only counts, unless a line of another
    /// test came between.
    fn logged(part: &str) -> Vec<String> {
        let lines = margo_log::lines().into_iter();
        let lines = lines.filter(|l| l.part == part);
        lines.flat_map(|l| vec![l.text; l.times as usize]).collect()
    }

    #[test]
    fn a_service_is_logged_when_it_stops_or_answers_again() {
        let mut failing = false;
        for answers in [true, false, false, true, true, false] {
            follow("weather", &mut failing, answers)
        }
        let gone = "The weather service does not answer";
        let back = "The weather service answers again";
        assert_eq!(logged("weather"), [gone, back, gone]);
    }

    #[test]
    fn a_problem_with_the_sound_is_logged_once() {
        let mut told = None;
        let [volume, switch] = [t!("mixer-volume-unavailable"), t!("mixer-switch-failed")];
        for error in [Some(volume), Some(volume), Some(switch), None, Some(switch)] {
            tell(&mut told, error)
        }
        let expected = ["Volume unavailable", "Switch failed", "Switch failed"];
        assert_eq!(logged("sensors"), expected);
    }
}
