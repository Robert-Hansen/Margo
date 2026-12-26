//! Battery levels of wireless devices, as far as the system knows them: most Bluetooth
//! devices, Xbox controllers and the battery of this computer.
use super::*;
use std::sync::Mutex;

pub const KIND: usize = kinds::BATTERIES;
pub const EVERY: Duration = Duration::from_secs(60);

#[derive(Clone, PartialEq, Debug)]
pub enum Charge {
    Percent(u8),
    /// Controllers only report a rough level from 0 to 3.
    Rough(u8),
    Wired,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Device {
    pub name: String,
    pub charge: Charge,
}

#[derive(Default)]
pub struct Found {
    pub list: Option<Vec<Device>>,
    pub looked: Option<Instant>,
}

pub static FOUND: Mutex<Found> = Mutex::new(Found {
    list: None,
    looked: None,
});

/// Drops what Windows adds to the name for one part of a device.
pub fn tidy(name: &str) -> String {
    let name = name.trim();
    for end in [
        " Hands-Free AG Audio",
        " Hands-Free AG",
        " Hands-Free",
        " Stereo",
        " Avrcp Transport",
    ] {
        if let Some(short) = name.strip_suffix(end) {
            return short.trim().into();
        }
    }
    name.into()
}

/// One line for each device, although Windows may list several parts of it.
pub fn merge(parts: Vec<(String, String, u8)>) -> Vec<Device> {
    let mut seen: Vec<(String, Device)> = Vec::new();
    for (place, name, level) in parts {
        let device = Device {
            name: tidy(&name),
            charge: Charge::Percent(level),
        };
        if device.name.is_empty() || level > 100 {
            continue;
        }
        match seen.iter_mut().find(|s| s.0 == place) {
            // The shortest name is the one without an addition.
            Some((_, old)) if device.name.len() < old.name.len() => *old = device,
            Some(_) => {}
            None => seen.push((place, device)),
        }
    }
    seen.into_iter().map(|s| s.1).collect()
}

#[cfg(not(windows))]
pub fn look() -> Vec<Device> {
    let found = crate::unix::devices().into_iter().enumerate();
    // Two devices of the same kind stay two.
    merge(
        found
            .map(|(i, (name, level))| (i.to_string(), name, level))
            .collect(),
    )
}

#[cfg(windows)]
pub fn look() -> Vec<Device> {
    let mut all = merge(parts());
    all.sort_by_key(|d| d.name.to_lowercase());
    all.extend(controllers());
    all
}

#[cfg(windows)]
pub fn parts() -> Vec<(String, String, u8)> {
    use windows::{
        Win32::{Devices::DeviceAndDriverInstallation::*, Foundation::DEVPROPKEY},
        core::{GUID, PCWSTR},
    };

    const fn key(set: u128, pid: u32) -> DEVPROPKEY {
        DEVPROPKEY {
            fmtid: GUID::from_u128(set),
            pid,
        }
    }

    const LEVEL: DEVPROPKEY = key(0x104EA319_6EE2_4701_BD47_8DDBF425BBE5, 2);
    const FRIENDLY: DEVPROPKEY = key(0xA45C254E_DF1C_4EFD_8020_67D146A850E0, 14);
    const PLAIN: DEVPROPKEY = key(0xA45C254E_DF1C_4EFD_8020_67D146A850E0, 2);
    /// The same for all parts of one device.
    const PLACE: DEVPROPKEY = key(0x8C7ED206_3F8A_4827_B3AB_AE9E1FAEFC6C, 2);
    let mut found = Vec::new();
    // SAFETY: The list is alive until it is destroyed at the end, `info` knows its size, and
    // `data` goes with its length.
    unsafe {
        let Ok(set) =
            SetupDiGetClassDevsW(None, PCWSTR::null(), None, DIGCF_PRESENT | DIGCF_ALLCLASSES)
        else {
            return found;
        };
        let mut info = SP_DEVINFO_DATA {
            cbSize: std::mem::size_of::<SP_DEVINFO_DATA>() as u32,
            ..Default::default()
        };
        for i in 0..4096 {
            if SetupDiEnumDeviceInfo(set, i, &mut info).is_err() {
                break;
            }
            let read = |key: &DEVPROPKEY| {
                let mut data = [0u8; 512];
                let (mut kind, mut size) = (Default::default(), 0);
                SetupDiGetDevicePropertyW(
                    set,
                    &info,
                    key,
                    &mut kind,
                    Some(&mut data),
                    Some(&mut size),
                    0,
                )
                .ok()?;
                Some(data[..(size as usize).min(data.len())].to_vec())
            };
            let Some(&[level]) = read(&LEVEL).as_deref() else {
                continue;
            };
            let words = |data: Vec<u8>| {
                let wide: Vec<_> = data
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|b| u16::from_le_bytes([b[0], b[1]]))
                    .take_while(|c| *c != 0)
                    .collect();
                String::from_utf16_lossy(&wide)
            };
            let name = read(&FRIENDLY).or_else(|| read(&PLAIN)).map(words);
            let place = format!("{:?}", read(&PLACE));
            found.push((place, name.unwrap_or_default(), level))
        }
        let _ = SetupDiDestroyDeviceInfoList(set);
    }
    found
}

#[cfg(windows)]
pub fn controllers() -> Vec<Device> {
    use windows::Win32::UI::Input::XboxController::*;

    (0..4)
        .filter_map(|i| {
            let mut info = XINPUT_BATTERY_INFORMATION::default();
            // SAFETY: `info` is alive and has the right type.
            let ok = unsafe { XInputGetBatteryInformation(i, BATTERY_DEVTYPE_GAMEPAD, &mut info) };
            let charge = match info.BatteryType {
                BATTERY_TYPE_WIRED => Charge::Wired,
                BATTERY_TYPE_ALKALINE | BATTERY_TYPE_NIMH => {
                    Charge::Rough(info.BatteryLevel.0.min(3))
                }
                _ => return None,
            };
            (ok == 0).then(|| Device {
                name: t!("battery-controller", number = i + 1),
                charge,
            })
        })
        .collect()
}

pub fn sample() -> Vec<Device> {
    let controller = t!("battery-controller", number = 1);
    [
        (t!("battery-headset"), Charge::Percent(82)),
        (t!("battery-mouse"), Charge::Percent(17)),
        (controller.as_str(), Charge::Rough(2)),
    ]
    .map(|(name, charge)| Device {
        name: name.into(),
        charge,
    })
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_line_for_each_device() {
        let part = |place: &str, name: &str, level| (place.into(), name.into(), level);
        let all = merge(vec![
            part("1", "WH-1000 Hands-Free AG", 40),
            part("1", "WH-1000", 40),
            part("2", "Mouse", 90),
            part("3", "Broken", 255),
        ]);
        let names: Vec<_> = all.iter().map(|d| d.name.as_str()).collect();
        assert_eq!(names, ["WH-1000", "Mouse"]);
        assert_eq!(all[0].charge, Charge::Percent(40));
    }

    #[cfg(windows)]
    #[test]
    #[ignore = "lists the devices of this computer"]
    fn reads_this_computer() {
        let start = Instant::now();
        println!("{:?} in {:?}", look(), start.elapsed());
    }
}
