use std::path::Path;
#[cfg(windows)]
use std::path::PathBuf;

#[cfg(not(windows))]
pub fn app_icon(_: &Path) -> Option<rune::Pixels> {
    None
}

#[cfg(windows)]
pub fn app_icon(path: &Path) -> Option<rune::Pixels> {
    use std::{cell::RefCell, collections::HashMap};

    thread_local! {static ICONS:RefCell<HashMap<PathBuf,Option<rune::Pixels>>>=RefCell::new(HashMap::new());}
    ICONS.with(|cache| {
        let mut cache = cache.borrow_mut();
        if cache.len() > 128 {
            cache.clear()
        }
        cache
            .entry(path.to_owned())
            .or_insert_with(|| extract(path))
            .clone()
    })
}

#[cfg(windows)]
pub fn extract(path: &Path) -> Option<rune::Pixels> {
    use std::os::windows::ffi::OsStrExt;
    use windows::Win32::UI::{Shell::ExtractIconExW, WindowsAndMessaging::*};

    let wide: Vec<_> = path.as_os_str().encode_wide().chain([0]).collect();
    let mut handle = HICON::default();
    // Extract the first large icon without starting the application.
    // SAFETY: The path ends in zero and outlives the call. There is room for the one icon
    // asked for, and `pixels_of` frees it.
    unsafe {
        if ExtractIconExW(
            windows_core::PCWSTR(wide.as_ptr()),
            0,
            Some(&mut handle),
            None,
            1,
        ) != 1
        {
            return None;
        }
        pixels_of(handle)
    }
}

/// The icon of a program, large enough to stay sharp on the display.
#[cfg(windows)]
pub fn sharp_icon(path: &Path) -> Option<rune::Pixels> {
    use std::os::windows::ffi::OsStrExt;
    use windows::Win32::UI::WindowsAndMessaging::*;

    let mut wide = [0u16; 260];
    let text: Vec<_> = path.as_os_str().encode_wide().collect();
    if text.is_empty() {
        return None;
    }
    // Longer paths only work the other way.
    if text.len() < wide.len() {
        wide[..text.len()].copy_from_slice(&text);
        let mut icons = [HICON::default()];
        // SAFETY: The path is as long as the call wants it, and there is room for one
        // icon.
        let found = unsafe { PrivateExtractIconsW(&wide, 0, 128, 128, Some(&mut icons), None, 0) };
        if found == 1
            && !icons[0].is_invalid()
            // SAFETY: The icon is alive, and nobody uses it after this.
            && let Some(pixels) = unsafe { pixels_of(icons[0]) }
        {
            return Some(pixels);
        }
    }
    extract(path)
}

/// Copies the picture of an icon, and frees the icon.
///
/// # Safety
///
/// The icon must be alive and not used afterwards.
#[cfg(windows)]
pub unsafe fn pixels_of(
    handle: windows::Win32::UI::WindowsAndMessaging::HICON,
) -> Option<rune::Pixels> {
    use windows::Win32::{Graphics::Gdi::*, UI::WindowsAndMessaging::*};

    let mut info = ICONINFO::default();
    // GetIconInfo returns owned bitmaps, independent of the icon handle.
    // SAFETY: The caller gives an icon that is alive. The bitmaps belong to us and are freed
    // below, and `data` has room for every line of four bytes for each pixel.
    unsafe {
        let ok = GetIconInfo(handle, &mut info);
        let _ = DestroyIcon(handle);
        ok.ok()?;
        let mut bitmap = BITMAP::default();
        let size = std::mem::size_of::<BITMAP>() as i32;
        let mut pixels = None;
        if !info.hbmColor.is_invalid()
            && GetObjectW(
                info.hbmColor.into(),
                size,
                Some(std::ptr::from_mut::<BITMAP>(&mut bitmap).cast()),
            ) == size
        {
            let (w, h) = (bitmap.bmWidth, bitmap.bmHeight);
            if (1..=512).contains(&w) && (1..=512).contains(&h) {
                let mut data = vec![0u8; (w * h * 4) as usize];
                let mut dib = BITMAPINFO::default();
                dib.bmiHeader = BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h,
                    biPlanes: 1,
                    biBitCount: 32,
                    ..Default::default()
                };
                let dc = GetDC(None);
                let lines = GetDIBits(
                    dc,
                    info.hbmColor,
                    0,
                    h as u32,
                    Some(data.as_mut_ptr().cast()),
                    &mut dib,
                    DIB_RGB_COLORS,
                );
                ReleaseDC(None, dc);
                if lines == h && data.as_chunks::<4>().0.iter().any(|p| p[3] != 0) {
                    for p in data.as_chunks_mut::<4>().0 {
                        p.swap(0, 2)
                    }
                    pixels = Some(rune::Pixels::from_rgba(w as u32, h as u32, data))
                }
            }
        }
        for b in [info.hbmMask, info.hbmColor] {
            if !b.is_invalid() {
                let _ = DeleteObject(b.into());
            }
        }
        pixels
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn folder_application_icon() {
        let system = PathBuf::from(std::env::var_os("SystemRoot").unwrap());
        assert!(extract(&system.join("explorer.exe")).is_some());
    }
}
