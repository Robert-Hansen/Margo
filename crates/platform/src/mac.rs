//! What macOS tells through its own functions: sound devices, the window in front and the
//! pointer.
use crate::t;
use std::ffi::{CStr, c_char, c_void};

pub type Ref = *const c_void;

#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// Left, top, width and height.
#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Area {
    pub at: Point,
    pub size: Point,
}

#[repr(C)]
pub struct Address {
    pub what: u32,
    pub scope: u32,
    pub part: u32,
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFRelease(what: Ref);
    fn CFArrayGetCount(list: Ref) -> isize;
    fn CFArrayGetValueAtIndex(list: Ref, i: isize) -> Ref;
    fn CFDictionaryGetValue(from: Ref, key: Ref) -> Ref;
    fn CFNumberGetValue(number: Ref, kind: isize, to: *mut c_void) -> u8;
    fn CFStringGetCString(text: Ref, to: *mut c_char, size: isize, encoding: u32) -> u8;
    static kCFBooleanTrue: Ref;

    fn CFDictionaryCreate(
        about: Ref,
        keys: *const Ref,
        values: *const Ref,
        count: isize,
        key_rules: Ref,
        value_rules: Ref,
    ) -> Ref;
}
#[link(name = "CoreAudio", kind = "framework")]
unsafe extern "C" {
    fn AudioObjectGetPropertyDataSize(
        object: u32,
        what: *const Address,
        extra: u32,
        about: Ref,
        size: *mut u32,
    ) -> i32;

    fn AudioObjectGetPropertyData(
        object: u32,
        what: *const Address,
        extra: u32,
        about: Ref,
        size: *mut u32,
        to: *mut c_void,
    ) -> i32;

    fn AudioObjectSetPropertyData(
        object: u32,
        what: *const Address,
        extra: u32,
        about: Ref,
        size: u32,
        from: Ref,
    ) -> i32;
}
#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    static kAXTrustedCheckOptionPrompt: Ref;
    fn AXIsProcessTrustedWithOptions(options: Ref) -> u8;
    static kCGWindowLayer: Ref;
    static kCGWindowOwnerPID: Ref;
    static kCGWindowBounds: Ref;
    fn CGWindowListCopyWindowInfo(which: u32, from: u32) -> Ref;
    fn CGRectMakeWithDictionaryRepresentation(from: Ref, to: *mut Area) -> bool;
    fn CGGetActiveDisplayList(most: u32, to: *mut u32, count: *mut u32) -> i32;
    fn CGDisplayBounds(display: u32) -> Area;
    fn CGEventCreate(source: Ref) -> Ref;
    fn CGEventGetLocation(event: Ref) -> Point;
    fn CGWarpMouseCursorPosition(at: Point) -> i32;
    fn CGAssociateMouseAndMouseCursorPosition(on: u32) -> i32;
}
unsafe extern "C" {
    fn proc_pidpath(process: i32, to: *mut c_void, size: u32) -> i32;
}
// ---- Sound devices ----

/// The object that stands for all of the sound system.
pub const SOUND: u32 = 1;

pub const fn code(name: &[u8; 4]) -> u32 {
    u32::from_be_bytes(*name)
}

pub fn address(what: &[u8; 4], scope: &[u8; 4]) -> Address {
    Address {
        what: code(what),
        scope: code(scope),
        part: 0,
    }
}

pub fn size(object: u32, what: &Address) -> u32 {
    let mut size = 0;
    // SAFETY: `what` and `size` live through the call, and the size is of the type it writes.
    let done =
        unsafe { AudioObjectGetPropertyDataSize(object, what, 0, std::ptr::null(), &mut size) };
    if done == 0 { size } else { 0 }
}

pub fn numbers(object: u32, what: &Address) -> Vec<u32> {
    let mut bytes = size(object, what);
    let mut list = vec![0u32; bytes as usize / 4];
    // SAFETY: `bytes` is what the list has room for, so no more is written.
    let done = unsafe {
        AudioObjectGetPropertyData(
            object,
            what,
            0,
            std::ptr::null(),
            &mut bytes,
            list.as_mut_ptr().cast(),
        )
    };
    list.truncate(if done == 0 { bytes as usize / 4 } else { 0 });
    list
}

pub fn choice(input: bool) -> Address {
    address(if input { b"dIn " } else { b"dOut" }, b"glob")
}

pub fn device(input: bool) -> Option<u32> {
    let list = numbers(SOUND, &choice(input));
    list.first().copied().filter(|d| *d != 0)
}

/// The name of the device that plays or records now.
pub fn device_name(input: bool) -> Option<String> {
    let mut text: Ref = std::ptr::null();
    let mut bytes = size_of::<Ref>() as u32;
    // SAFETY: There is room for one text, which belongs to us and is freed once. `room` ends
    // in zero, also when nothing was written.
    unsafe {
        let done = AudioObjectGetPropertyData(
            device(input)?,
            &address(b"lnam", b"glob"),
            0,
            std::ptr::null(),
            &mut bytes,
            (&raw mut text).cast(),
        );
        if done != 0 || text.is_null() {
            return None;
        }
        let mut room = [0; 256];
        let read = CFStringGetCString(text, room.as_mut_ptr(), 256, 0x0800_0100);
        CFRelease(text);
        let name = CStr::from_ptr(room.as_ptr()).to_string_lossy().into_owned();
        (read != 0 && !name.is_empty()).then_some(name)
    }
}

/// Plays or records through the next device.
pub fn next_device(input: bool, forward: bool) -> Result<(), &'static str> {
    let streams = address(b"stm#", if input { b"inpt" } else { b"outp" });
    let mut all = numbers(SOUND, &address(b"dev#", b"glob"));
    all.retain(|d| size(*d, &streams) > 0);
    if all.len() < 2 {
        return Err(t!("mixer-only-one-device"));
    }
    let now = device(input);
    let at = all.iter().position(|d| Some(*d) == now).unwrap_or(0);
    let step = if forward { 1 } else { all.len() - 1 };
    let next = all[(at + step) % all.len()];
    // SAFETY: `next` is the four bytes that this choice consists of.
    let done = unsafe {
        AudioObjectSetPropertyData(
            SOUND,
            &choice(input),
            0,
            std::ptr::null(),
            4,
            (&raw const next).cast(),
        )
    };
    (done == 0).then_some(()).ok_or(t!("mixer-switch-failed"))
}

// ---- The window in front ----

pub fn displays() -> Vec<Area> {
    let (mut list, mut count) = ([0u32; 16], 0);
    // SAFETY: The list has room for the 16 displays asked for, and `count` is how many were
    // written.
    unsafe {
        if CGGetActiveDisplayList(16, list.as_mut_ptr(), &mut count) != 0 {
            return Vec::new();
        }
        let list = &list[..count as usize];
        list.iter().map(|d| CGDisplayBounds(*d)).collect()
    }
}

/// A window fills a display also when it stays below the camera of a MacBook.
pub fn fills(window: Area, display: Area) -> bool {
    let top = window.at.y - display.at.y;
    let foot = |a: Area| a.at.y + a.size.y;
    window.at.x == display.at.x
        && window.size.x == display.size.x
        && (0. ..=40.).contains(&top)
        && foot(window) == foot(display)
}

/// The process of the window in front, and whether it fills a display.
pub fn front() -> Option<(u32, bool)> {
    // What is on screen, without the desktop.
    // SAFETY: It takes numbers only, and the answer is checked.
    let list = unsafe { CGWindowListCopyWindowInfo(17, 0) };
    if list.is_null() {
        return None;
    }
    let mut found = None;
    // SAFETY: The list is alive until it is freed at the end, and so is all that is read from
    // it. Nothing is read from a null.
    unsafe {
        for i in 0..CFArrayGetCount(list) {
            let window = CFArrayGetValueAtIndex(list, i);
            let number = |key: Ref| {
                let (value, mut n) = (CFDictionaryGetValue(window, key), 0i32);
                let read = !value.is_null() && CFNumberGetValue(value, 3, (&raw mut n).cast()) != 0;
                read.then_some(n)
            };
            // Menus and the Dock are on other layers.
            if number(kCGWindowLayer) != Some(0) {
                continue;
            }
            let mut place = Area::default();
            let bounds = CFDictionaryGetValue(window, kCGWindowBounds);
            let known =
                !bounds.is_null() && CGRectMakeWithDictionaryRepresentation(bounds, &mut place);
            let full = known && displays().into_iter().any(|d| fills(place, d));
            found = number(kCGWindowOwnerPID).map(|id| (id as u32, full));
            break;
        }
        CFRelease(list)
    }
    found
}

pub fn program(process: u32) -> Option<std::path::PathBuf> {
    let mut room = [0u8; 4096];
    // SAFETY: The size is that of `room`.
    let length = unsafe { proc_pidpath(process as i32, room.as_mut_ptr().cast(), 4096) };
    let path = room.get(..usize::try_from(length).ok()?)?;
    (!path.is_empty()).then(|| String::from_utf8_lossy(path).into_owned().into())
}

/// Whether a program with this name is open.
pub fn runs(name: &str) -> bool {
    crate::unix::platform_ok("pgrep", &["-x", name])
}

// ---- Permission ----

/// Whether the user lets Margo press keys and move the pointer. With `ask`, macOS shows its own
/// question when not.
pub fn trusted(ask: bool) -> bool {
    let none: Ref = std::ptr::null();
    // SAFETY: Key and value belong to the system and are never freed, so the dictionary needs no
    // rules to keep them. It is ours, is checked and is freed once. No options are fine too.
    unsafe {
        if !ask {
            return AXIsProcessTrustedWithOptions(none) != 0;
        }
        let (key, yes) = (kAXTrustedCheckOptionPrompt, kCFBooleanTrue);
        let options = CFDictionaryCreate(none, &key, &yes, 1, none, none);
        let trusted = AXIsProcessTrustedWithOptions(options) != 0;
        if !options.is_null() {
            CFRelease(options)
        }
        trusted
    }
}

// ---- Pointer ----

pub fn desktop_pointer() -> Option<(i32, i32)> {
    exact_pointer().map(|(x, y)| (x as i32, y as i32))
}

pub fn exact_pointer() -> Option<(f64, f64)> {
    // SAFETY: The event is checked, belongs to us and is freed once.
    unsafe {
        let event = CGEventCreate(std::ptr::null());
        if event.is_null() {
            return None;
        }
        let at = CGEventGetLocation(event);
        CFRelease(event);
        Some((at.x, at.y))
    }
}

pub fn put_pointer((x, y): (i32, i32)) {
    // SAFETY: Both take plain values.
    unsafe {
        CGWarpMouseCursorPosition(Point {
            x: x.into(),
            y: y.into(),
        });
        // Without this the mouse stands still for a moment.
        CGAssociateMouseAndMouseCursorPosition(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_windows() {
        let area = |x, y, w, h| Area {
            at: Point { x, y },
            size: Point { x: w, y: h },
        };
        let display = area(0., 0., 1512., 982.);
        assert!(fills(display, display));
        assert!(fills(area(0., 38., 1512., 944.), display));
        assert!(!fills(area(0., 38., 1512., 900.), display));
        assert!(!fills(area(10., 0., 1512., 982.), display));
    }

    #[test]
    fn asks_the_system() {
        // Build servers may have no sound and no screen, so only the way there is tested.
        let _ = (
            device_name(false),
            device_name(true),
            front(),
            desktop_pointer(),
            trusted(false),
            runs("Music"),
        );
        let own = program(std::process::id()).unwrap();
        assert_eq!(own, std::env::current_exe().unwrap());
    }
}
