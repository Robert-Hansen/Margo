//! The clipboard of the system, and the number of the widget that shows what was copied.
pub const KIND: usize = crate::kinds::CLIPBOARD;

/// Copies a text. In tests nothing happens, and it says that it worked.
pub fn write(text: &str) -> bool {
    cfg!(any(test, feature = "testing")) || system::write(text)
}

#[cfg(windows)]
pub use system::Open;

#[cfg(windows)]
mod system {
    use std::time::Duration;
    use windows::{
        Win32::{
            Foundation::{GlobalFree, HANDLE, HWND},
            System::{DataExchange::*, Memory::*},
            UI::WindowsAndMessaging::*,
        },
        core::{PCWSTR, w},
    };

    const TEXT: u32 = 13;

    /// The clipboard belongs to Margo until this is dropped.
    pub struct Open;

    impl Open {
        pub fn new(owner: Option<HWND>) -> Option<Self> {
            // Another program may hold it for a moment.
            (0..8).find_map(|n| {
                if n > 0 {
                    std::thread::sleep(Duration::from_millis(15))
                }
                // SAFETY: The owner is no window, or one that this thread made
                // and keeps until it is done.
                unsafe { OpenClipboard(owner) }.ok().map(|()| Self)
            })
        }
    }

    impl Drop for Open {
        fn drop(&mut self) {
            // SAFETY: `Open` only exists while this thread has the clipboard open.
            let _ = unsafe { CloseClipboard() };
        }
    }

    pub fn write(text: &str) -> bool {
        let data: Vec<u16> = text.encode_utf16().chain([0]).collect();
        // SAFETY: The block has room for all of `data`, and is locked while it is filled.
        // It is freed here unless the clipboard took it.
        unsafe {
            // Windows wants a window that owns the content.
            let Ok(owner) = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("STATIC"),
                PCWSTR::null(),
                WINDOW_STYLE(0),
                0,
                0,
                0,
                0,
                Some(HWND_MESSAGE),
                None,
                None,
                None,
            ) else {
                return false;
            };
            let done = (|| {
                let _open = Open::new(Some(owner))?;
                EmptyClipboard().ok()?;
                let block = GlobalAlloc(GMEM_MOVEABLE, data.len() * 2).ok()?;
                let at = GlobalLock(block).cast::<u16>();
                if at.is_null() {
                    let _ = GlobalFree(Some(block));
                    return None;
                }
                std::ptr::copy_nonoverlapping(data.as_ptr(), at, data.len());
                let _ = GlobalUnlock(block);
                if SetClipboardData(TEXT, Some(HANDLE(block.0))).is_err() {
                    let _ = GlobalFree(Some(block));
                    return None;
                }
                Some(())
            })();
            let _ = DestroyWindow(owner);
            done.is_some()
        }
    }
}

#[cfg(not(windows))]
mod system {
    pub use crate::unix::copy as write;
}
