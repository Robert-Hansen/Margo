#[cfg(target_os = "macos")]
pub use crate::mac::desktop_pointer;
#[cfg(target_os = "macos")]
pub use crate::mac::put_pointer;
#[cfg(target_os = "linux")]
pub use crate::x11::desktop_pointer;
#[cfg(target_os = "linux")]
pub use crate::x11::put_pointer;

use super::{profiles::Apps, t};
use std::collections::BTreeMap;
use std::process::Command;

impl Apps {
    #[cfg(windows)]
    pub fn read(titles: bool) -> Option<Self> {
        use windows::Win32::{
            Foundation::{CloseHandle, HWND, LPARAM},
            System::Diagnostics::ToolHelp::*,
            UI::WindowsAndMessaging::*,
        };

        unsafe extern "system" fn title(w: HWND, p: LPARAM) -> windows_core::BOOL {
            // EnumWindows calls this synchronously with the unique titles vector below.
            // SAFETY: `EnumWindows` below calls this at once with its own list, which
            // nobody else uses meanwhile.
            unsafe {
                let mut pid = 0;
                GetWindowThreadProcessId(w, Some(&mut pid));
                if pid != std::process::id() && IsWindowVisible(w).as_bool() {
                    let mut buf = [0u16; 1024];
                    let n = GetWindowTextW(w, &mut buf);
                    if n > 0 {
                        (*(p.0 as *mut Vec<String>))
                            .push(String::from_utf16_lossy(&buf[..n as usize]));
                    }
                }
            }
            true.into()
        }

        let mut apps = Self::default();
        let mut names = BTreeMap::new();
        // The snapshot is read-only and closed before enumerating window titles.
        // SAFETY: Every buffer goes with its length, and `entry` knows its size. The
        // snapshot is closed here, and `titles` outlives `EnumWindows`.
        unsafe {
            let mut pid = 0;
            let focused = GetForegroundWindow();
            GetWindowThreadProcessId(focused, Some(&mut pid));
            if titles && pid != std::process::id() {
                let mut buf = [0u16; 1024];
                let len = GetWindowTextW(focused, &mut buf);
                apps.focused_title = String::from_utf16_lossy(&buf[..len as usize])
            }
            let handle = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).ok()?;
            let mut entry = PROCESSENTRY32W {
                dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
                ..Default::default()
            };
            let mut more = Process32FirstW(handle, &mut entry);
            while more.is_ok() {
                let end = entry
                    .szExeFile
                    .iter()
                    .position(|&x| x == 0)
                    .unwrap_or(entry.szExeFile.len());
                let name = String::from_utf16_lossy(&entry.szExeFile[..end]);
                if entry.th32ProcessID == pid {
                    apps.focused = name.clone()
                }
                if entry.th32ProcessID != std::process::id() && !name.is_empty() {
                    names.insert(name.to_lowercase(), name);
                }
                more = Process32NextW(handle, &mut entry);
            }
            let _ = CloseHandle(handle);
            if names.is_empty() {
                return None;
            }
            if titles {
                EnumWindows(
                    Some(title),
                    LPARAM(std::ptr::from_mut::<Vec<String>>(&mut apps.titles) as isize),
                )
                .ok()?;
            }
        }
        apps.names = names.into_values().collect();
        Some(apps)
    }

    #[cfg(not(windows))]
    pub fn read(titles: bool) -> Option<Self> {
        let mut system = sysinfo::System::new();
        system.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
        let mut names = BTreeMap::new();
        for (pid, p) in system.processes() {
            if pid.as_u32() == std::process::id() {
                continue;
            }
            let n = file(p);
            if !n.is_empty() {
                names.insert(n.to_lowercase(), n);
            }
        }
        let mut apps = Self {
            names: names.into_values().collect(),
            ..Default::default()
        };
        #[cfg(target_os = "macos")]
        let pid = crate::mac::front().map(|f| f.0);
        #[cfg(not(target_os = "macos"))]
        let pid = crate::x11::front().map(|f| f.1);
        if let Some(p) = pid.and_then(|pid| system.process(sysinfo::Pid::from_u32(pid))) {
            apps.focused = file(p)
        }
        if titles {
            #[cfg(target_os = "macos")]
            {
                apps.focused_title=output("osascript",&["-l","JavaScript","-e",r"ObjC.import('CoreGraphics');ObjC.import('AppKit');let pid=$.NSWorkspace.sharedWorkspace.frontmostApplication.processIdentifier;let w=ObjC.deepUnwrap($.CGWindowListCopyWindowInfo(17,0)).find(w=>w.kCGWindowOwnerPID===pid&&w.kCGWindowLayer===0);w?w.kCGWindowName||'':''"]).trim().to_owned();
                apps.titles=output("osascript",&["-l","JavaScript","-e",r"ObjC.import('CoreGraphics'); ObjC.deepUnwrap($.CGWindowListCopyWindowInfo(17,0)).filter(w=>w.kCGWindowLayer===0).map(w=>w.kCGWindowName||'').join('\n')"]).lines().map(str::to_owned).collect();
            }
            #[cfg(not(target_os = "macos"))]
            {
                (apps.focused_title, apps.titles) = crate::x11::titles().unwrap_or_default();
            }
        }
        Some(apps)
    }
}

/// The file of a program, as rules name it.
#[cfg(not(windows))]
fn file(p: &sysinfo::Process) -> String {
    let file = p.exe().and_then(|path| path.file_name());
    let file = file.unwrap_or_else(|| p.name()).to_string_lossy();
    #[cfg(target_os = "linux")]
    if let Some(inside) = crate::front::inside_wine(p.pid().as_u32(), &file) {
        return inside;
    }
    file.into_owned()
}

#[cfg(target_os = "linux")]
pub fn wayland() -> bool {
    std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty())
}

/// Whether Margo can read and move the pointer. Wayland keeps it to itself.
pub fn moves_pointer() -> bool {
    #[cfg(target_os = "linux")]
    return !wayland() && crate::x11::here();
    #[cfg(not(target_os = "linux"))]
    true
}

/// Where the pointer is on the desktop.
#[cfg(windows)]
pub fn desktop_pointer() -> Option<(i32, i32)> {
    let mut p = windows::Win32::Foundation::POINT::default();
    // SAFETY: `p` is alive and has the right type.
    unsafe { windows::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut p) }.ok()?;
    Some((p.x, p.y))
}

#[cfg(windows)]
pub fn put_pointer((x, y): (i32, i32)) {
    // SAFETY: It takes numbers and touches no memory.
    unsafe {
        let _ = windows::Win32::UI::WindowsAndMessaging::SetCursorPos(x, y);
    }
}

/// Whether a program can be started by its name.
#[cfg(target_os = "linux")]
pub fn has(program: &str) -> bool {
    std::env::var_os("PATH")
        .is_some_and(|all| std::env::split_paths(&all).any(|p| p.join(program).is_file()))
}

/// Run a program to its end, whatever it says.
#[cfg(not(windows))]
pub fn done(program: &str, args: &[&str]) {
    let _ = Command::new(program).args(args).output();
}

/// The first of these that is installed. Every Linux desktop brings programs of its own.
#[cfg(target_os = "linux")]
pub fn first(programs: &[&[&str]]) -> std::io::Result<std::process::Child> {
    let found = programs.iter().find(|p| has(p[0]));
    let found = found.ok_or(std::io::ErrorKind::NotFound)?;
    Command::new(found[0]).args(&found[1..]).spawn()
}

/// A small program of the system whose answer is read. It writes UTF-8 and plain numbers,
/// whatever the language is. Started from Finder there is no language at all.
#[cfg(not(windows))]
pub fn helper(program: &str) -> Command {
    let language = if cfg!(target_os = "macos") {
        "en_US.UTF-8"
    } else {
        "C.UTF-8"
    };
    let mut command = Command::new(program);
    command.env("LC_ALL", language);
    command
}

#[cfg(not(windows))]
pub fn output(app: &str, args: &[&str]) -> String {
    helper(app)
        .args(args)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

// Rune requests taskbar exclusion. Some Windows docks also enumerate visible top-level
// windows directly, so mark only our output as a native tool window, before first show.
#[cfg(windows)]
pub fn utility_window() -> bool {
    use windows::Win32::{
        Foundation::{HWND, LPARAM},
        UI::WindowsAndMessaging::*,
    };

    unsafe extern "system" fn visit(hwnd: HWND, p: LPARAM) -> windows_core::BOOL {
        // SAFETY: `EnumWindows` below calls this at once with its own `bool`. The values
        // for the window have the size that is given.
        unsafe {
            let mut pid = 0;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            if pid != std::process::id() {
                return true.into();
            }
            let mut buf = [0u16; 64];
            let n = GetWindowTextW(hwnd, &mut buf);
            let title = String::from_utf16_lossy(&buf[..n as usize]);
            if title == "Margo" {
                use windows::Win32::Graphics::Dwm::{
                    DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute,
                };

                // Leave fullscreen outputs square. Older Windows versions ignore this preference.
                let corners = DWMWCP_ROUND;
                let _ = DwmSetWindowAttribute(
                    hwnd,
                    DWMWA_WINDOW_CORNER_PREFERENCE,
                    std::ptr::from_ref(&corners).cast(),
                    std::mem::size_of_val(&corners) as u32,
                );
                return true.into();
            }
            let main = title == super::OUTPUT_NAME;
            if !main && !title.starts_with(super::identify::PREFIX) {
                return true.into();
            }
            let old = GetWindowLongW(hwnd, GWL_EXSTYLE);
            let flags = (old | WS_EX_TOOLWINDOW.0 as i32) & !(WS_EX_APPWINDOW.0 as i32);
            if flags != old {
                SetWindowLongW(hwnd, GWL_EXSTYLE, flags);
                let _ = SetWindowPos(
                    hwnd,
                    None,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
                );
            }
            // EnumWindows calls us synchronously while the result remains live.
            if main {
                *(p.0 as *mut bool) = GetWindowLongW(hwnd, GWL_EXSTYLE) == flags;
            }
            true.into()
        }
    }

    let mut applied = false;
    // SAFETY: `applied` outlives the call, which is done with `visit` when it returns.
    unsafe {
        let _ = EnumWindows(
            Some(visit),
            LPARAM(std::ptr::from_mut::<bool>(&mut applied) as isize),
        );
    }
    applied
}

/// Gives the open window another icon from the resources of the program.
#[cfg(windows)]
pub fn window_icon(id: u16) {
    use windows::Win32::{
        Foundation::{HWND, LPARAM, WPARAM},
        System::LibraryLoader::GetModuleHandleW,
        UI::WindowsAndMessaging::*,
    };

    unsafe extern "system" fn visit(window: HWND, id: LPARAM) -> windows_core::BOOL {
        // SAFETY: `id` is the number of an icon, which Windows takes in place of a name.
        unsafe {
            let mut pid = 0;
            GetWindowThreadProcessId(window, Some(&mut pid));
            if pid == std::process::id()
                && let Ok(module) = GetModuleHandleW(None)
            {
                for (kind, size) in [(ICON_SMALL, 32), (ICON_BIG, 64)] {
                    let name = windows_core::PCWSTR(id.0 as usize as *const u16);
                    // Shared icons are kept and freed by Windows.
                    let icon =
                        LoadImageW(Some(module.into()), name, IMAGE_ICON, size, size, LR_SHARED);
                    if let Ok(icon) = icon {
                        SendMessageW(
                            window,
                            WM_SETICON,
                            Some(WPARAM(kind as usize)),
                            Some(LPARAM(icon.0 as isize)),
                        );
                    }
                }
            }
            true.into()
        }
    }

    // SAFETY: `visit` only gets a number.
    unsafe {
        let _ = EnumWindows(Some(visit), LPARAM(id as isize));
    }
}

#[cfg(not(windows))]
pub fn utility_window() -> bool {
    true
}

pub fn launch(name: &str) -> std::io::Result<std::process::Child> {
    #[cfg(windows)]
    let mut cmd = Command::new(match name {
        "Notes" => "notepad.exe",
        "Calc" => "calc.exe",
        _ => "explorer.exe",
    });
    #[cfg(target_os = "macos")]
    let mut cmd = {
        let mut c = Command::new("open");
        c.args([
            "-a",
            match name {
                "Notes" => "Notes",
                "Calc" => "Calculator",
                _ => "Finder",
            },
        ]);
        c
    };
    #[cfg(target_os = "linux")]
    return match name {
        "Notes" => first(&[
            &["gnome-text-editor"],
            &["gedit"],
            &["kate"],
            &["kwrite"],
            &["mousepad"],
            &["xed"],
        ]),
        "Calc" => first(&[
            &["gnome-calculator"],
            &["kcalc"],
            &["galculator"],
            &["mate-calc"],
            &["qalculate-gtk"],
        ]),
        _ => Command::new("xdg-open")
            .arg(std::env::var_os("HOME").unwrap_or_default())
            .spawn(),
    };
    #[cfg(not(target_os = "linux"))]
    cmd.spawn()
}

pub fn sound_settings() {
    #[cfg(windows)]
    let _ = Command::new("explorer.exe")
        .arg("ms-settings:sound")
        .spawn();
    #[cfg(target_os = "macos")]
    let _ = Command::new("open")
        .arg("x-apple.systempreferences:com.apple.Sound-Settings.extension")
        .spawn();
    #[cfg(target_os = "linux")]
    let _ = first(&[
        &["gnome-control-center", "sound"],
        &["systemsettings", "kcm_pulseaudio"],
        &["pavucontrol"],
    ]);
}

/// Where Windows says whether programs may read notifications.
pub fn notification_settings() {
    #[cfg(windows)]
    let _ = Command::new("explorer.exe")
        .arg("ms-settings:privacy-notifications")
        .spawn();
}

/// Opens a program by the name that Windows has for it in the Start menu.
#[cfg(windows)]
pub fn open_app(id: &str) {
    use windows::{
        Win32::UI::{Shell::*, WindowsAndMessaging::SW_SHOWNORMAL},
        core::{HSTRING, PCWSTR},
    };

    if cfg!(any(test, feature = "testing")) || id.is_empty() {
        return;
    }
    let file = HSTRING::from(format!("shell:AppsFolder\\{id}"));
    let mut ask = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        // A program that is gone must not bring up a window about it.
        fMask: SEE_MASK_FLAG_NO_UI,
        lpFile: PCWSTR(file.as_ptr()),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    // SAFETY: The text ends in zero and outlives the call, and the size is that of the request.
    if unsafe { ShellExecuteExW(&mut ask) }.is_err() {
        margo_log::warning("app", "The program of a message did not open")
    }
}

/// Only Windows has names for them.
#[cfg(not(windows))]
pub fn open_app(_: &str) {}

#[cfg(windows)]
pub fn monitor_details(device_path: bool) -> BTreeMap<String, String> {
    use windows::Win32::Devices::Display::*;

    let mut models = BTreeMap::new();
    let (mut paths, mut modes) = (0, 0);
    // Resolve each GDI source through its active target, not enumeration order or resolution.
    // SAFETY: Both counts are alive and have the right type.
    if unsafe { GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut paths, &mut modes) }
        .is_err()
    {
        return models;
    }
    let mut links = vec![DISPLAYCONFIG_PATH_INFO::default(); paths as usize];
    let mut info = vec![DISPLAYCONFIG_MODE_INFO::default(); modes as usize];
    // SAFETY: Both lists have the lengths that are given with them.
    if unsafe {
        QueryDisplayConfig(
            QDC_ONLY_ACTIVE_PATHS,
            &mut paths,
            links.as_mut_ptr(),
            &mut modes,
            info.as_mut_ptr(),
            None,
        )
    }
    .is_err()
    {
        return models;
    }
    let decode = |buf: &[u16]| {
        String::from_utf16_lossy(buf.split(|&v| v == 0).next().unwrap_or_default())
            .trim()
            .to_owned()
    };
    for path in links.iter().take(paths as usize) {
        let mut src = DISPLAYCONFIG_SOURCE_DEVICE_NAME::default();
        src.header = DISPLAYCONFIG_DEVICE_INFO_HEADER {
            r#type: DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME,
            size: std::mem::size_of_val(&src) as u32,
            adapterId: path.sourceInfo.adapterId,
            id: path.sourceInfo.id,
        };
        let mut dst = DISPLAYCONFIG_TARGET_DEVICE_NAME::default();
        dst.header = DISPLAYCONFIG_DEVICE_INFO_HEADER {
            r#type: DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME,
            size: std::mem::size_of_val(&dst) as u32,
            adapterId: path.targetInfo.adapterId,
            id: path.targetInfo.id,
        };
        // SAFETY: Both packet headers are the first field of the correctly sized native
        // structure.
        if unsafe { DisplayConfigGetDeviceInfo(&mut src.header) } != 0
            // SAFETY: As above.
            || unsafe { DisplayConfigGetDeviceInfo(&mut dst.header) } != 0
        {
            continue;
        }
        let model = if device_path {
            decode(&dst.monitorDevicePath)
        } else {
            decode(&dst.monitorFriendlyDeviceName)
        };
        if !model.is_empty() {
            let name = models
                .entry(decode(&src.viewGdiDeviceName).to_ascii_uppercase())
                .or_insert_with(String::new);
            if !name.is_empty() {
                name.push_str(" / ")
            }
            name.push_str(&model);
        }
    }
    models
}

pub fn display_paths() -> BTreeMap<String, String> {
    #[cfg(windows)]
    return monitor_details(true);
    #[cfg(not(windows))]
    BTreeMap::new()
}

pub fn display_titles(displays: &[rune::Display]) -> Vec<String> {
    #[cfg(windows)]
    let models = monitor_details(false);
    #[cfg(not(windows))]
    let models = BTreeMap::new();
    displays
        .iter()
        .enumerate()
        .map(|(i, d)| display_title(i, d.name.as_deref(), &models))
        .collect()
}

pub fn display_title(index: usize, raw: Option<&str>, models: &BTreeMap<String, String>) -> String {
    let raw = raw.unwrap_or_default().trim();
    let key = raw.to_ascii_uppercase();
    let number = native_number(&key);
    let name = models
        .get(&key)
        .map_or(if number.is_some() { "" } else { raw }, String::as_str);
    let title = t!(
        "window-display-number",
        number = display_number(index, Some(raw))
    );
    if name.is_empty() {
        title
    } else {
        format!("{title} · {name}")
    }
}

pub fn display_number(i: usize, raw: Option<&str>) -> usize {
    native_number(&raw.unwrap_or_default().trim().to_ascii_uppercase()).unwrap_or(i + 1)
}

pub fn native_number(key: &str) -> Option<usize> {
    key.strip_prefix(r"\\.\DISPLAY")
        .and_then(|n| n.parse::<usize>().ok())
}

/// Open a web page in the browser of the user.
pub fn open_link(url: &str) {
    if cfg!(any(test, feature = "testing")) || !url.starts_with("https://") {
        return;
    }
    // SAFETY: Every text ends in zero and outlives the call.
    #[cfg(windows)]
    unsafe {
        use windows::{
            Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
            core::{HSTRING, PCWSTR, w},
        };

        let url = HSTRING::from(url);
        ShellExecuteW(
            None,
            w!("open"),
            &url,
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
    #[cfg(not(windows))]
    {
        let program = if cfg!(target_os = "macos") {
            "open"
        } else {
            "xdg-open"
        };
        let _ = std::process::Command::new(program).arg(url).spawn();
    }
}

/// Where the pointer is: on the whole desktop, and in points inside the window in use.
pub fn pointer() -> Option<([f32; 2], [f32; 2])> {
    // SAFETY: `p` is alive, and Windows checks the window.
    #[cfg(windows)]
    unsafe {
        use windows::Win32::{
            Foundation::POINT, Graphics::Gdi::ScreenToClient, UI::HiDpi::GetDpiForWindow,
            UI::WindowsAndMessaging::*,
        };

        let mut p = POINT::default();
        GetCursorPos(&mut p).ok()?;
        let all = [p.x as f32, p.y as f32];
        let window = GetForegroundWindow();
        let dpi = GetDpiForWindow(window);
        if dpi == 0 || !ScreenToClient(window, &mut p).as_bool() {
            return None;
        }
        let k = 96. / dpi as f32;
        Some((all, [p.x as f32 * k, p.y as f32 * k]))
    }
    #[cfg(not(windows))]
    None
}

/// Whether one of this app's windows is the one in use.
pub fn in_front() -> bool {
    // SAFETY: `process` is alive, and Windows checks the window.
    #[cfg(windows)]
    unsafe {
        use windows::Win32::UI::WindowsAndMessaging::{
            GetForegroundWindow, GetWindowThreadProcessId,
        };

        let mut process = 0;
        GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut process));
        process == std::process::id()
    }
    #[cfg(not(windows))]
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn monitor_title_uses_matching_target() {
        let names = BTreeMap::from([(r"\\.\DISPLAY3".to_owned(), "Studio Monitor".to_owned())]);
        assert_eq!(
            display_title(0, Some(r"\\.\DISPLAY3"), &names),
            "Display 3 · Studio Monitor"
        );
        assert_eq!(
            display_title(1, Some("Wide Monitor"), &names),
            "Display 2 · Wide Monitor"
        );
        assert_eq!(display_title(2, None, &names), "Display 3");
        assert_eq!(display_title(2, Some(r"\\.\DISPLAY4"), &names), "Display 4");
    }
}
