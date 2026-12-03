//! Platform-specific window chrome helpers (Windows Win32 title query and syscommands).

use gpui::{SharedString, Window};

#[cfg(target_os = "windows")]
mod imp {
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::time::{Duration, Instant};

    use gpui::{SharedString, Window, WindowId};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows::Win32::{
        Foundation::{HWND, LPARAM, WPARAM},
        UI::WindowsAndMessaging::{
            GetWindowTextLengthW, GetWindowTextW, PostMessageW, SC_RESTORE, WM_CLOSE, WM_SYSCOMMAND,
        },
    };

    const TITLE_CACHE_TTL: Duration = Duration::from_millis(250);

    thread_local! {
        static TITLE_CACHE: RefCell<HashMap<WindowId, (Instant, Option<SharedString>)>> =
            RefCell::new(HashMap::new());
    }

    fn window_hwnd(window: &Window) -> Option<HWND> {
        let handle = HasWindowHandle::window_handle(window).ok()?;
        let RawWindowHandle::Win32(handle) = handle.as_raw() else {
            return None;
        };
        Some(HWND(handle.hwnd.get() as *mut _))
    }

    pub(crate) fn read_native_window_title(window: &Window) -> Option<SharedString> {
        let id = window.window_handle().window_id();
        let now = Instant::now();
        if let Some(cached) = TITLE_CACHE.with(|cache| {
            cache
                .borrow()
                .get(&id)
                .filter(|(ts, _)| now.saturating_duration_since(*ts) < TITLE_CACHE_TTL)
                .map(|(_, title)| title.clone())
        }) {
            return cached;
        }

        let title = window_hwnd(window).and_then(|hwnd| {
            // SAFETY: `hwnd` is a valid live window handle obtained from GPUI.
            let len = unsafe { GetWindowTextLengthW(hwnd) };
            if len <= 0 {
                return None;
            }
            let mut buf = vec![0u16; (len as usize) + 1];
            // SAFETY: `buf` is allocated with room for `len + 1` UTF-16 code units.
            let written = unsafe { GetWindowTextW(hwnd, &mut buf) };
            if written <= 0 {
                return None;
            }
            let text = String::from_utf16_lossy(&buf[..written as usize]);
            if text.is_empty() {
                None
            } else {
                Some(SharedString::from(text))
            }
        });

        TITLE_CACHE.with(|cache| {
            let mut map = cache.borrow_mut();
            if map.len() > 64 {
                map.clear();
            }
            map.insert(id, (now, title.clone()));
        });
        title
    }

    pub(crate) fn toggle_maximize_or_restore(window: &mut Window) {
        if window.is_maximized()
            && let Some(hwnd) = window_hwnd(window)
        {
            // SAFETY: Posting `WM_SYSCOMMAND` with `SC_RESTORE` to our live HWND is safe.
            unsafe {
                let _ = PostMessageW(
                    Some(hwnd),
                    WM_SYSCOMMAND,
                    WPARAM(SC_RESTORE as usize),
                    LPARAM(0),
                );
            }
            return;
        }
        window.zoom_window();
    }

    pub(crate) fn close_window(window: &mut Window) {
        if let Some(hwnd) = window_hwnd(window) {
            // SAFETY: Posting `WM_CLOSE` triggers the standard Win32 close path cleanly.
            let ok = unsafe { PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) }.is_ok();
            if ok {
                return;
            }
        }
        window.remove_window();
    }
}

#[cfg(not(target_os = "windows"))]
mod imp {
    use gpui::{SharedString, Window};

    pub(crate) fn read_native_window_title(_window: &Window) -> Option<SharedString> {
        None
    }

    pub(crate) fn toggle_maximize_or_restore(window: &mut Window) {
        window.zoom_window();
    }

    pub(crate) fn close_window(window: &mut Window) {
        window.remove_window();
    }
}

/// Reads the native OS window title (cached on Windows via `GetWindowTextW`).
pub(crate) fn read_native_window_title(window: &Window) -> Option<SharedString> {
    imp::read_native_window_title(window)
}

/// Maximizes or restores `window`, using `WM_SYSCOMMAND(SC_RESTORE)` on Windows when maximized.
pub(crate) fn toggle_maximize_or_restore(window: &mut Window) {
    imp::toggle_maximize_or_restore(window);
}

/// Closes `window`, routing through `WM_CLOSE` on Windows when a native HWND exists.
pub(crate) fn close_window(window: &mut Window) {
    imp::close_window(window);
}
