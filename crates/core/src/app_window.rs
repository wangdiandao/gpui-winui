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
#[derive(Clone, Copy, Debug)]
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
        imp::set_resizable(window, resizable);
    }

    /// `OverlappedPresenter.SetBorderAndTitleBar`. A title bar needs a border. A
    /// window without a border cannot be resized with the pointer; adding the border
    /// again restores that.
    pub fn set_border_and_title_bar(window: &Window, has_border: bool, has_title_bar: bool) {
        imp::set_style(window, imp::DIALOG_FRAME, has_title_bar);
        imp::set_style(window, imp::BORDER, has_border || has_title_bar);
        imp::set_sizing_border(window, has_border);
    }

    /// `OverlappedPresenter.PreferredMinimumWidth` and `PreferredMinimumHeight`.
    pub fn set_preferred_minimum_size(window: &Window, size: Option<(i32, i32)>) {
        imp::set_limits(window, |limits| limits.min = size);
    }

    /// `OverlappedPresenter.PreferredMaximumWidth` and `PreferredMaximumHeight`.
    pub fn set_preferred_maximum_size(window: &Window, size: Option<(i32, i32)>) {
        imp::set_limits(window, |limits| limits.max = size);
    }

    /// `AppWindow.SetIcon`: the title bar and taskbar icon, from an `.ico` file. Does
    /// nothing if the file cannot be loaded.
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
        sync::{LazyLock, Mutex, OnceLock},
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
                CallWindowProcW, DefWindowProcW, DestroyIcon, GWL_STYLE, GWLP_WNDPROC,
                GetClientRect, GetSystemMetrics, GetWindowLongPtrW, GetWindowRect, HICON,
                HWND_NOTOPMOST, HWND_TOPMOST, ICON_BIG, ICON_SMALL, IMAGE_ICON, IsIconic, IsZoomed,
                LR_LOADFROMFILE, LoadImageW, MINMAXINFO, PostMessageW, RegisterWindowMessageW,
                SIZE_MAXIMIZED, SIZE_RESTORED, SM_CXICON, SM_CXSMICON, SM_CYICON, SM_CYSMICON,
                SW_HIDE, SW_RESTORE, SW_SHOW, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE,
                SWP_NOSIZE, SWP_NOZORDER, SendMessageW, SetWindowLongPtrW, SetWindowPos,
                ShowWindow, WM_GETMINMAXINFO, WM_NCDESTROY, WM_SETICON, WM_SIZE, WNDPROC,
                WS_BORDER, WS_DLGFRAME, WS_MAXIMIZEBOX, WS_MINIMIZEBOX, WS_THICKFRAME,
            },
        },
        core::{HSTRING, w},
    };

    use super::{Limits, PixelRect};

    pub(super) const MAXIMIZE_BOX: u32 = WS_MAXIMIZEBOX.0;
    pub(super) const MINIMIZE_BOX: u32 = WS_MINIMIZEBOX.0;
    const THICK_FRAME: u32 = WS_THICKFRAME.0;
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
            report_bounds(hwnd);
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
            report_bounds(hwnd);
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
            report_bounds(hwnd);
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
        report_bounds(hwnd);
    }

    pub(super) fn set_resizable(window: &Window, resizable: bool) {
        if let Some(hwnd) = hwnd(window) {
            with_state(hwnd, |state| state.restore_sizing_border = false);
        }
        set_style(window, THICK_FRAME, resizable);
    }

    /// Takes the sizing border away with the border, and gives it back with it.
    pub(super) fn set_sizing_border(window: &Window, has_border: bool) {
        let Some(hwnd) = hwnd(window) else {
            return;
        };
        if has_border {
            let restore = with_state(hwnd, |state| {
                std::mem::take(&mut state.restore_sizing_border)
            });
            if restore == Some(true) {
                set_style(window, THICK_FRAME, true);
            }
        } else {
            // SAFETY: as above.
            let style = unsafe { GetWindowLongPtrW(hwnd, GWL_STYLE) } as u32;
            if style & THICK_FRAME != 0 {
                with_state(hwnd, |state| state.restore_sizing_border = true);
                set_style(window, THICK_FRAME, false);
            }
        }
    }

    /// What this module keeps for a window it has changed.
    struct WindowState {
        /// The window procedure `window_proc` was installed in front of.
        previous: isize,
        limits: Limits,
        /// The large and small icon loaded for the window, or 0.
        icons: [isize; 2],
        /// Whether `set_sizing_border` took the sizing border away.
        restore_sizing_border: bool,
    }

    /// The state of each window `window_proc` is installed on. Never locked while a
    /// message is sent, because `window_proc` locks it.
    static WINDOWS: LazyLock<Mutex<HashMap<isize, WindowState>>> = LazyLock::new(Default::default);

    /// Runs `f` with the state of `hwnd`, installing `window_proc` the first time.
    fn with_state<R>(hwnd: HWND, f: impl FnOnce(&mut WindowState) -> R) -> Option<R> {
        use std::collections::hash_map::Entry;

        let mut windows = WINDOWS.lock().unwrap_or_else(|e| e.into_inner());
        let state = match windows.entry(hwnd.0 as isize) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => {
                // SAFETY: installs `window_proc` in front of the window's procedure;
                // `window_proc` forwards every message to it.
                let previous = unsafe {
                    SetWindowLongPtrW(hwnd, GWLP_WNDPROC, window_proc as *const () as isize)
                };
                if previous == 0 {
                    return None;
                }
                entry.insert(WindowState {
                    previous,
                    limits: Limits::default(),
                    icons: [0; 2],
                    restore_sizing_border: false,
                })
            }
        };
        Some(f(state))
    }

    pub(super) fn set_limits(window: &Window, update: impl FnOnce(&mut Limits)) {
        if let Some(hwnd) = hwnd(window) {
            with_state(hwnd, |state| update(&mut state.limits));
        }
    }

    /// The message `report_bounds` posts, or 0 if it could not be registered.
    fn report_bounds_message() -> u32 {
        static MESSAGE: OnceLock<u32> = OnceLock::new();
        // SAFETY: registers a constant string.
        *MESSAGE.get_or_init(|| unsafe { RegisterWindowMessageW(w!("gpui-winui.report-bounds")) })
    }

    /// Reports the bounds to GPUI again once the message loop runs.
    ///
    /// Windows sends `WM_SIZE` while the call that changes the bounds is running. The
    /// caller usually runs inside a GPUI update, where GPUI cannot handle a new size:
    /// it would drop it and keep laying the content out for the old one.
    fn report_bounds(hwnd: HWND) {
        let message = report_bounds_message();
        if message != 0 && with_state(hwnd, |_| ()).is_some() {
            // SAFETY: posts a message without pointers to the live window.
            let _ = unsafe { PostMessageW(Some(hwnd), message, WPARAM(0), LPARAM(0)) };
        }
    }

    unsafe extern "system" fn window_proc(
        hwnd: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        let key = hwnd.0 as isize;
        let (previous, limits, icons) = {
            let mut windows = WINDOWS.lock().unwrap_or_else(|e| e.into_inner());
            if message == WM_NCDESTROY {
                match windows.remove(&key) {
                    Some(state) => (state.previous, state.limits, state.icons),
                    None => (0, Limits::default(), [0; 2]),
                }
            } else {
                windows
                    .get(&key)
                    .map_or((0, Limits::default(), [0; 2]), |state| {
                        (state.previous, state.limits, [0; 2])
                    })
            }
        };
        if previous == 0 {
            // SAFETY: forwards the message unchanged.
            return unsafe { DefWindowProcW(hwnd, message, wparam, lparam) };
        }
        // SAFETY: `previous` is the procedure this window had before, and not null.
        let previous: WNDPROC = unsafe { std::mem::transmute(previous) };
        if message != 0 && message == report_bounds_message() {
            let mut client = RECT::default();
            // SAFETY: `client` outlives the call, and the forwarded `WM_SIZE` describes
            // the current client area.
            unsafe {
                if !IsIconic(hwnd).as_bool() && GetClientRect(hwnd, &mut client).is_ok() {
                    let kind = if IsZoomed(hwnd).as_bool() {
                        SIZE_MAXIMIZED
                    } else {
                        SIZE_RESTORED
                    };
                    let size = (client.right & 0xFFFF) | ((client.bottom & 0xFFFF) << 16);
                    let (kind, size) = (WPARAM(kind as usize), LPARAM(size as isize));
                    CallWindowProcW(previous, hwnd, WM_SIZE, kind, size);
                }
            }
            return LRESULT(0);
        }
        // SAFETY: forwards the message to the procedure it was meant for.
        let result = unsafe { CallWindowProcW(previous, hwnd, message, wparam, lparam) };
        for icon in icons {
            destroy_icon(icon);
        }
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

    /// Destroys an icon `set_icon` loaded that no window uses anymore.
    fn destroy_icon(icon: isize) {
        if icon != 0 {
            // SAFETY: `icon` came from `LoadImageW` without `LR_SHARED`.
            let _ = unsafe { DestroyIcon(HICON(icon as *mut _)) };
        }
    }

    pub(super) fn set_icon(window: &Window, path: &std::path::Path) {
        let Some(hwnd) = hwnd(window) else {
            return;
        };
        let path = HSTRING::from(path.as_os_str());
        for (slot, (kind, cx, cy)) in [
            (ICON_BIG, SM_CXICON, SM_CYICON),
            (ICON_SMALL, SM_CXSMICON, SM_CYSMICON),
        ]
        .into_iter()
        .enumerate()
        {
            // SAFETY: loads an icon from a file path.
            let Ok(icon) = (unsafe {
                LoadImageW(
                    None,
                    &path,
                    IMAGE_ICON,
                    GetSystemMetrics(cx),
                    GetSystemMetrics(cy),
                    LR_LOADFROMFILE,
                )
            }) else {
                continue;
            };
            let icon = icon.0 as isize;
            // The window does not own its icons, so the state keeps them to free them.
            let Some(replaced) = with_state(hwnd, |state| {
                std::mem::replace(&mut state.icons[slot], icon)
            }) else {
                destroy_icon(icon);
                return;
            };
            // SAFETY: hands a live icon to the live window.
            unsafe {
                let (kind, icon) = (WPARAM(kind as usize), LPARAM(icon));
                SendMessageW(hwnd, WM_SETICON, Some(kind), Some(icon));
            }
            destroy_icon(replaced);
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use gpui::Window;

    use super::{Limits, PixelRect};

    pub(super) const MAXIMIZE_BOX: u32 = 0;
    pub(super) const MINIMIZE_BOX: u32 = 0;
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
    pub(super) fn set_resizable(_: &Window, _: bool) {}
    pub(super) fn set_sizing_border(_: &Window, _: bool) {}
    pub(super) fn set_limits(_: &Window, _: impl FnOnce(&mut Limits)) {}
    pub(super) fn set_icon(_: &Window, _: &std::path::Path) {}
}
