//! The window in front on Windows, and what its program is called.
use super::*;
use crate::*;
use std::sync::Mutex;
use windows::{
    Win32::{
        Foundation::{CloseHandle, HWND, LPARAM},
        Storage::FileSystem::*,
        System::Threading::*,
        UI::WindowsAndMessaging::*,
    },
    core::{BOOL, HSTRING, PWSTR},
};

/// Its windows belong to the desktop or to the lock screen.
const DESKTOP: [&str; 5] = [
    "Progman",
    "WorkerW",
    "Shell_TrayWnd",
    "XamlExplorerHostIslandWindow",
    "ForegroundStaging",
];
const LOCKED: [&str; 2] = ["lockapp.exe", "logonui.exe"];

/// The program of the window in front. Its name is only looked up when the window changes.
pub fn look() -> Seen {
    static LAST: Mutex<Option<((isize, u32), Seen)>> = Mutex::new(None);
    // SAFETY: It takes nothing and only answers a window.
    let window = unsafe { GetForegroundWindow() };
    let id = owner(window);
    let mut last = LAST.lock().unwrap();
    let here = (window.0 as isize, id);
    if let Some((at, seen)) = &*last
        && *at == here
    {
        return seen.clone();
    }
    let seen = program(window, id).map_or(Seen::Nothing, Seen::Program);
    // A window that just opens may know its program a moment later.
    *last = (seen != Seen::Nothing).then(|| (here, seen.clone()));
    seen
}

fn program(window: HWND, id: u32) -> Option<String> {
    let kind = class(window);
    if id == 0 || DESKTOP.contains(&kind.as_str()) {
        return None;
    }
    // Apps from the Store live inside a frame of Windows.
    let id = if kind == "ApplicationFrameWindow" {
        inside(window, id)?
    } else {
        id
    };
    let path = path(id);
    // Some games hide where they are, but the list of processes has their name.
    let file = match &path {
        Some(path) => path.rsplit('\\').next()?.to_lowercase(),
        None => profiles::Apps::read(false)?.focused.to_lowercase(),
    };
    if file.is_empty() || LOCKED.contains(&file.as_str()) {
        return None;
    }
    if file == "explorer.exe" {
        return Some(t!("tasks-file-explorer").into());
    }
    let known = alias(&file);
    let described = path.as_deref().filter(|_| known == file);
    let described = described.and_then(description);
    Some(title(&described.unwrap_or_default(), known))
}

/// Whether only some programs can be seen.
pub fn partly() -> bool {
    false
}

/// The program that a helper with windows belongs to.
pub fn alias(name: &str) -> &str {
    match name {
        "steamwebhelper.exe" => "steam.exe",
        name => name,
    }
}

pub fn class(window: HWND) -> String {
    let mut text = [0; 64];
    // SAFETY: Windows writes no more than the length of the buffer, which it is told.
    let n = unsafe { GetClassNameW(window, &mut text) };
    String::from_utf16_lossy(&text[..n.max(0) as usize])
}

pub fn owner(window: HWND) -> u32 {
    let mut id = 0;
    // SAFETY: `id` is alive, and Windows checks the window.
    unsafe { GetWindowThreadProcessId(window, Some(&mut id)) };
    id
}

pub fn inside(window: HWND, frame: u32) -> Option<u32> {
    unsafe extern "system" fn visit(child: HWND, p: LPARAM) -> BOOL {
        // SAFETY: `EnumChildWindows` below calls this at once with its own numbers, which
        // nobody else uses meanwhile.
        let found = unsafe { &mut *(p.0 as *mut [u32; 2]) };
        let id = owner(child);
        if id != found[0] {
            found[1] = id
        }
        (found[1] == 0).into()
    }

    let mut found = [frame, 0];
    // SAFETY: `found` outlives the call, which is done with `visit` when it returns.
    unsafe {
        let _ = EnumChildWindows(
            Some(window),
            Some(visit),
            LPARAM(std::ptr::from_mut::<[u32; 2]>(&mut found) as isize),
        );
    }
    (found[1] != 0).then_some(found[1])
}

pub fn path(id: u32) -> Option<String> {
    // SAFETY: The handle is checked and closed once. `text` goes with its length.
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id).ok()?;
        let mut text = [0u16; 1024];
        let mut size = text.len() as u32;
        let read = QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(text.as_mut_ptr()),
            &mut size,
        );
        let _ = CloseHandle(process);
        read.ok()?;
        Some(String::from_utf16_lossy(&text[..size as usize]))
    }
}

/// What the maker calls the program.
pub fn description(path: &str) -> Option<String> {
    let file = HSTRING::from(path);
    // SAFETY: Windows only reads the name of the file.
    let size = unsafe { GetFileVersionInfoSizeW(&file, None) };
    if size == 0 {
        return None;
    }
    let mut data = vec![0u8; size as usize];
    // SAFETY: `data` is as large as Windows asked for.
    unsafe { GetFileVersionInfoW(&file, None, size, data.as_mut_ptr().cast()) }.ok()?;
    // Windows answers with a place inside `data`, so it is read from there and never beyond.
    let ask = |key: &str| {
        let (mut at, mut size) = (std::ptr::null_mut(), 0);
        let key = HSTRING::from(key);
        // SAFETY: `data` is what Windows wrote above, and the rest outlives the call.
        let found = unsafe { VerQueryValueW(data.as_ptr().cast(), &key, &mut at, &mut size) };
        let from = (at as usize).checked_sub(data.as_ptr() as usize)?;
        let rest = data.get(from..)?;
        (found.as_bool() && size > 0).then_some((rest, size as usize))
    };
    let (bytes, size) = ask("\\VarFileInfo\\Translation")?;
    let &[a, b, c, d, ..] = bytes.get(..size)? else {
        return None;
    };
    let (tongue, signs) = (u16::from_le_bytes([a, b]), u16::from_le_bytes([c, d]));
    // The size of a text counts its signs, which have two bytes each.
    let (bytes, size) = ask(&format!(
        "\\StringFileInfo\\{tongue:04x}{signs:04x}\\FileDescription"
    ))?;
    let wide = bytes.get(..size * 2)?.as_chunks::<2>().0;
    let wide: Vec<_> = wide.iter().map(|c| u16::from_le_bytes(*c)).collect();
    let text = String::from_utf16_lossy(&wide);
    Some(text.trim_end_matches('\0').trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn programs_say_what_they_are_called() {
        let root = std::env::var("SystemRoot").unwrap();
        let name = description(&format!("{root}\\explorer.exe")).unwrap();
        assert!(!name.is_empty() && !name.contains('\0'));
        // A file without a name, and none at all.
        assert_eq!(description(&format!("{root}\\win.ini")), None);
        assert_eq!(description("nothing.exe"), None);
    }
}
