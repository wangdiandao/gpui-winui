//! `AppWindow`: window operations that GPUI's `Window` does not expose.
//!
//! WinUI's `Microsoft.UI.Windowing.AppWindow` and `OverlappedPresenter` move,
//! resize, hide, and show a window, keep it on top, change its caption buttons,
//! border, and title bar, limit its size, and set its icon. GPUI covers the
//! title, client size, minimize, maximize, full screen, and closing; the functions
//! here cover the rest through the native window handle. They act on Windows and
//! do nothing elsewhere. Sizes and positions are in physical pixels, as in
//! `AppWindow`.

use gpui::Window;

/// A rectangle in physical screen pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PixelRect {
    /// Left edge.
    pub x: i32,
    /// Top edge.
    pub y: i32,
    /// Width.
    pub width: i32,
    /// Height.
    pub height: i32,
}

/// `AppWindow` and `OverlappedPresenter` operations on a GPUI window.
pub struct AppWindow;

impl AppWindow {
    /// `AppWindow.Move`: moves the window's top-left corner.
    pub fn move_to(window: &Window, x: i32, y: i32) {
        imp::move_to(window, x, y);
    }

    /// `AppWindow.Resize`: sets the window size, including its frame.
    pub fn resize(window: &Window, width: i32, height: i32) {
        imp::resize(window, width, height);
    }

    /// `AppWindow.Position` and `AppWindow.Size`: the window rectangle, including
    /// its frame.
    pub fn rect(window: &Window) -> PixelRect {
        imp::rect(window)
    }

    /// The width and height the frame adds to the client area.
    pub fn frame_extent(window: &Window) -> (i32, i32) {
        imp::frame_extent(window)
    }

    /// `DisplayArea.WorkArea` of the display nearest to the window.
    pub fn work_area(window: &Window) -> PixelRect {
        imp::work_area(window)
    }

    /// `AppWindow.Hide` (`false`) and `AppWindow.Show` (`true`).
    pub fn set_visible(window: &Window, visible: bool) {
        imp::set_visible(window, visible);
    }

    /// `OverlappedPresenter.Restore`.
    pub fn restore(window: &Window) {
        imp::restore(window);
    }

    /// `OverlappedPresenter.IsAlwaysOnTop`.
    pub fn set_always_on_top(window: &Window, on_top: bool) {
        imp::set_always_on_top(window, on_top);
    }

    /// `OverlappedPresenter.IsMaximizable`.
    pub fn set_maximizable(window: &Window, maximizable: bool) {
        imp::set_style(window, imp::MAXIMIZE_BOX, maximizable);
    }

    /// `OverlappedPresenter.IsMinimizable`.
    pub fn set_minimizable(window: &Window, minimizable: bool) {
        imp::set_style(window, imp::MINIMIZE_BOX, minimizable);
    }

    /// `OverlappedPresenter.IsResizable`.
    pub fn set_resizable(window: &Window, resizable: bool) {
        imp::set_style(window, imp::THICK_FRAME, resizable);
    }

    /// `OverlappedPresenter.SetBorderAndTitleBar`. A title bar needs a border.
    pub fn set_border_and_title_bar(window: &Window, has_border: bool, has_title_bar: bool) {
        imp::set_style(window, imp::DIALOG_FRAME, has_title_bar);
        imp::set_style(window, imp::BORDER, has_border || has_title_bar);
        if !has_border {
            imp::set_style(window, imp::THICK_FRAME, false);
        }
    }

    /// `OverlappedPresenter.PreferredMinimumWidth` and `PreferredMinimumHeight`.
    pub fn set_preferred_minimum_size(window: &Window, size: Option<(i32, i32)>) {
        imp::set_limits(window, |limits| limits.min = size);
    }

    /// `OverlappedPresenter.PreferredMaximumWidth` and `PreferredMaximumHeight`.
    pub fn set_preferred_maximum_size(window: &Window, size: Option<(i32, i32)>) {
        imp::set_limits(window, |limits| limits.max = size);
    }

    /// `AppWindow.SetIcon`: the title bar and taskbar icon, from an `.ico` file.
    pub fn set_icon(window: &Window, path: &std::path::Path) {
        imp::set_icon(window, path);
    }
}

/// Size limits applied to `WM_GETMINMAXINFO`.
#[derive(Clone, Copy, Default)]
#[cfg_attr(not(windows), allow(dead_code))]
struct Limits {
    min: Option<(i32, i32)>,
    max: Option<(i32, i32)>,
}

#[cfg(windows)]
mod imp {
    use std::{
        collections::HashMap,
        sync::{LazyLock, Mutex},
    };

    use gpui::Window;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows::{
        Win32::{
            Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM},
            Graphics::Gdi::{
                GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
            },
            UI::WindowsAndMessaging::{
                CallWindowProcW, GWL_STYLE, GWLP_WNDPROC, GetClientRect, GetSystemMetrics,
                GetWindowLongPtrW, GetWindowRect, HICON, HWND_NOTOPMOST, HWND_TOPMOST, ICON_BIG,
                ICON_SMALL, IMAGE_ICON, LR_LOADFROMFILE, LoadImageW, MINMAXINFO, SM_CXICON,
                SM_CXSMICON, SM_CYICON, SM_CYSMICON, SW_HIDE, SW_RESTORE, SW_SHOW,
                SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
                SendMessageW, SetWindowLongPtrW, SetWindowPos, ShowWindow, WM_GETMINMAXINFO,
                WM_NCDESTROY, WM_SETICON, WNDPROC, WS_BORDER, WS_DLGFRAME, WS_MAXIMIZEBOX,
                WS_MINIMIZEBOX, WS_THICKFRAME,
            },
        },
        core::HSTRING,
    };

    use super::{Limits, PixelRect};

    pub(super) const MAXIMIZE_BOX: u32 = WS_MAXIMIZEBOX.0;
    pub(super) const MINIMIZE_BOX: u32 = WS_MINIMIZEBOX.0;
    pub(super) const THICK_FRAME: u32 = WS_THICKFRAME.0;
    pub(super) const DIALOG_FRAME: u32 = WS_DLGFRAME.0;
    pub(super) const BORDER: u32 = WS_BORDER.0;

    fn hwnd(window: &Window) -> Option<HWND> {
        match HasWindowHandle::window_handle(window).ok()?.as_raw() {
            RawWindowHandle::Win32(handle) => Some(HWND(handle.hwnd.get() as *mut _)),
            _ => None,
        }
    }

    pub(super) fn move_to(window: &Window, x: i32, y: i32) {
        if let Some(hwnd) = hwnd(window) {
            // SAFETY: `hwnd` is the live window of `window`.
            let _ = unsafe {
                SetWindowPos(
                    hwnd,
                    None,
                    x,
                    y,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                )
            };
        }
    }

    pub(super) fn resize(window: &Window, width: i32, height: i32) {
        if let Some(hwnd) = hwnd(window) {
            // SAFETY: as above.
            let _ = unsafe {
                SetWindowPos(
                    hwnd,
                    None,
                    0,
                    0,
                    width,
                    height,
                    SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
                )
            };
        }
    }

    fn pixel_rect(rect: RECT) -> PixelRect {
        PixelRect {
            x: rect.left,
            y: rect.top,
            width: rect.right - rect.left,
            height: rect.bottom - rect.top,
        }
    }

    pub(super) fn rect(window: &Window) -> PixelRect {
        let mut rect = RECT::default();
        if let Some(hwnd) = hwnd(window) {
            // SAFETY: `rect` outlives the call.
            let _ = unsafe { GetWindowRect(hwnd, &mut rect) };
        }
        pixel_rect(rect)
    }

    pub(super) fn frame_extent(window: &Window) -> (i32, i32) {
        let Some(hwnd) = hwnd(window) else {
            return (0, 0);
        };
        let outer = rect(window);
        let mut client = RECT::default();
        // SAFETY: `client` outlives the call.
        let _ = unsafe { GetClientRect(hwnd, &mut client) };
        (
            outer.width - (client.right - client.left),
            outer.height - (client.bottom - client.top),
        )
    }

    pub(super) fn work_area(window: &Window) -> PixelRect {
        let Some(hwnd) = hwnd(window) else {
            return PixelRect::default();
        };
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        // SAFETY: `info` is a correctly sized MONITORINFO that outlives the call.
        unsafe {
            let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
            let _ = GetMonitorInfoW(monitor, &mut info);
        }
        pixel_rect(info.rcWork)
    }

    pub(super) fn set_visible(window: &Window, visible: bool) {
        if let Some(hwnd) = hwnd(window) {
            // SAFETY: as above.
            let _ = unsafe { ShowWindow(hwnd, if visible { SW_SHOW } else { SW_HIDE }) };
        }
    }

    pub(super) fn restore(window: &Window) {
        if let Some(hwnd) = hwnd(window) {
            // SAFETY: as above.
            let _ = unsafe { ShowWindow(hwnd, SW_RESTORE) };
        }
    }

    pub(super) fn set_always_on_top(window: &Window, on_top: bool) {
        if let Some(hwnd) = hwnd(window) {
            let after = if on_top { HWND_TOPMOST } else { HWND_NOTOPMOST };
            // SAFETY: as above.
            let _ = unsafe {
                SetWindowPos(
                    hwnd,
                    Some(after),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                )
            };
        }
    }

    pub(super) fn set_style(window: &Window, bits: u32, on: bool) {
        let Some(hwnd) = hwnd(window) else {
            return;
        };
        // SAFETY: reads and writes the style of the live window, then lets the
        // system recompute the frame.
        unsafe {
            let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
            let style = if on { style | bits } else { style & !bits };
            SetWindowLongPtrW(hwnd, GWL_STYLE, style as isize);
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
    }

    /// The window procedure each limited window had, and its limits.
    static LIMITED: LazyLock<Mutex<HashMap<isize, (isize, Limits)>>> =
        LazyLock::new(Default::default);

    pub(super) fn set_limits(window: &Window, update: impl FnOnce(&mut Limits)) {
        let Some(hwnd) = hwnd(window) else {
            return;
        };
        let mut limited = LIMITED.lock().unwrap_or_else(|e| e.into_inner());
        let key = hwnd.0 as isize;
        let entry = limited.entry(key).or_insert_with(|| {
            // SAFETY: installs `limits_proc` in front of the window's procedure;
            // `limits_proc` forwards every message to it.
            let previous =
                unsafe { SetWindowLongPtrW(hwnd, GWLP_WNDPROC, limits_proc as *const () as isize) };
            (previous, Limits::default())
        });
        update(&mut entry.1);
    }

    unsafe extern "system" fn limits_proc(
        hwnd: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        let key = hwnd.0 as isize;
        let entry = {
            let mut limited = LIMITED.lock().unwrap_or_else(|e| e.into_inner());
            if message == WM_NCDESTROY {
                limited.remove(&key)
            } else {
                limited.get(&key).copied()
            }
        };
        let Some((previous, limits)) = entry else {
            return LRESULT(0);
        };
        // SAFETY: `previous` is the procedure this window had before.
        let previous: WNDPROC = unsafe { std::mem::transmute(previous) };
        let result = unsafe { CallWindowProcW(previous, hwnd, message, wparam, lparam) };
        if message == WM_GETMINMAXINFO {
            // SAFETY: `lparam` points to the MINMAXINFO of this message.
            let info = unsafe { &mut *(lparam.0 as *mut MINMAXINFO) };
            if let Some((width, height)) = limits.min {
                info.ptMinTrackSize.x = width;
                info.ptMinTrackSize.y = height;
            }
            if let Some((width, height)) = limits.max {
                info.ptMaxTrackSize.x = width;
                info.ptMaxTrackSize.y = height;
            }
            return LRESULT(0);
        }
        result
    }

    pub(super) fn set_icon(window: &Window, path: &std::path::Path) {
        let Some(hwnd) = hwnd(window) else {
            return;
        };
        let path = HSTRING::from(path.as_os_str());
        for (kind, cx, cy) in [
            (ICON_BIG, SM_CXICON, SM_CYICON),
            (ICON_SMALL, SM_CXSMICON, SM_CYSMICON),
        ] {
            // SAFETY: loads an icon from a file path and hands it to the window.
            unsafe {
                let Ok(icon) = LoadImageW(
                    None,
                    &path,
                    IMAGE_ICON,
                    GetSystemMetrics(cx),
                    GetSystemMetrics(cy),
                    LR_LOADFROMFILE,
                ) else {
                    continue;
                };
                SendMessageW(
                    hwnd,
                    WM_SETICON,
                    Some(WPARAM(kind as usize)),
                    Some(LPARAM(HICON(icon.0).0 as isize)),
                );
            }
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use gpui::Window;

    use super::{Limits, PixelRect};

    pub(super) const MAXIMIZE_BOX: u32 = 0;
    pub(super) const MINIMIZE_BOX: u32 = 0;
    pub(super) const THICK_FRAME: u32 = 0;
    pub(super) const DIALOG_FRAME: u32 = 0;
    pub(super) const BORDER: u32 = 0;

    pub(super) fn move_to(_: &Window, _: i32, _: i32) {}
    pub(super) fn resize(_: &Window, _: i32, _: i32) {}
    pub(super) fn rect(_: &Window) -> PixelRect {
        PixelRect::default()
    }
    pub(super) fn frame_extent(_: &Window) -> (i32, i32) {
        (0, 0)
    }
    pub(super) fn work_area(_: &Window) -> PixelRect {
        PixelRect::default()
    }
    pub(super) fn set_visible(_: &Window, _: bool) {}
    pub(super) fn restore(_: &Window) {}
    pub(super) fn set_always_on_top(_: &Window, _: bool) {}
    pub(super) fn set_style(_: &Window, _: u32, _: bool) {}
    pub(super) fn set_limits(_: &Window, _: impl FnOnce(&mut Limits)) {}
    pub(super) fn set_icon(_: &Window, _: &std::path::Path) {}
}
