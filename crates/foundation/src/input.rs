use gpui::{App, Axis, FocusHandle, Window};
use gpui_winui_theme::Direction;

/// Returns whether the calling UI thread currently owns native pointer capture.
///
/// On Windows, queries Win32 `GetCapture()`; on other platforms returns `false`.
pub fn has_pointer_capture() -> bool {
    #[cfg(target_os = "windows")]
    {
        crate::root::windows_platform::has_win32_pointer_capture()
    }
    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

/// Moves focus within a roving focus group (`RadioButtons`, `NavigationView`, `CommandBar`,
/// `TabView`, `SelectorBar`, `ListView`), skipping disabled items and wrapping.
///
/// Handles axis arrows (`left`/`right` or `up`/`down` mirrored in RTL) plus `home` and `end`.
pub fn move_roving_focus(
    items: &[(&FocusHandle, bool)],
    key: &str,
    axis: Axis,
    direction: Direction,
    window: &mut Window,
    cx: &mut App,
) -> Option<usize> {
    match key {
        "home" => {
            return items.iter().enumerate().find_map(|(ix, (focus, enabled))| {
                enabled.then(|| {
                    focus.focus(window, cx);
                    ix
                })
            });
        }
        "end" => {
            return items
                .iter()
                .enumerate()
                .rev()
                .find_map(|(ix, (focus, enabled))| {
                    enabled.then(|| {
                        focus.focus(window, cx);
                        ix
                    })
                });
        }
        _ => {}
    }
    let backward = match key {
        "left" if axis == Axis::Horizontal => direction == Direction::Ltr,
        "right" if axis == Axis::Horizontal => direction == Direction::Rtl,
        "up" if axis == Axis::Vertical => true,
        "down" if axis == Axis::Vertical => false,
        _ => return None,
    };
    let len = items.len();
    if len == 0 {
        return None;
    }
    let current = items.iter().position(|(focus, _)| focus.is_focused(window));
    let start = current.unwrap_or(if backward { 0 } else { len.saturating_sub(1) });
    (1..=len).find_map(|offset| {
        let ix = if backward {
            (start + len - offset) % len
        } else {
            (start + offset) % len
        };
        let (focus, enabled) = items[ix];
        enabled.then(|| {
            focus.focus(window, cx);
            ix
        })
    })
}

/// Watches an active GPUI drag or pointer capture for unexpected native Win32 capture loss.
///
/// Retain the guard for the drag lifetime and drop it on completion or cancellation.
pub struct DragCapture {
    #[cfg(target_os = "windows")]
    _watch: Option<gpui::Task<()>>,
}

impl DragCapture {
    /// Watches an active GPUI drag and invokes `on_lost` once if native Win32 capture drops.
    pub fn watch(
        window: &Window,
        cx: &App,
        on_lost: impl FnOnce(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self::watch_capture(
            window,
            cx,
            |_, cx| cx.has_active_drag(),
            move |window, cx| {
                window.release_pointer();
                cx.stop_active_drag(window);
                on_lost(window, cx);
            },
        )
    }

    /// Watches a direct `Window::capture_pointer` gesture and invokes `on_lost` on capture loss.
    pub fn watch_pointer(
        window: &Window,
        cx: &App,
        on_lost: impl FnOnce(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self::watch_capture(
            window,
            cx,
            |window, _| window.captured_hitbox().is_some(),
            move |window, cx| {
                window.release_pointer();
                on_lost(window, cx);
            },
        )
    }

    fn watch_capture(
        window: &Window,
        cx: &App,
        is_active: fn(&Window, &App) -> bool,
        on_lost: impl FnOnce(&mut Window, &mut App) + 'static,
    ) -> Self {
        #[cfg(target_os = "windows")]
        {
            use std::time::Duration;
            use windows::Win32::UI::Input::KeyboardAndMouse::GetCapture;

            // SAFETY: Thread-local Win32 query on the window UI thread.
            let capture = unsafe { GetCapture() };
            let watch = (!capture.is_invalid()).then(|| {
                let executor = cx.background_executor().clone();
                let mut on_lost = Some(on_lost);
                window.spawn(cx, async move |cx| {
                    loop {
                        executor.timer(Duration::from_millis(16)).await;
                        let keep_watching = cx.update(|window, cx| {
                            if !is_active(window, cx) {
                                return false;
                            }
                            if unsafe { GetCapture() } == capture {
                                return true;
                            }
                            if let Some(on_lost) = on_lost.take() {
                                on_lost(window, cx);
                            }
                            false
                        });
                        if !keep_watching.unwrap_or(false) {
                            break;
                        }
                    }
                })
            });
            Self { _watch: watch }
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = (window, cx, is_active, on_lost);
            Self {}
        }
    }

    /// Cancels the active GPUI drag and releases pointer capture.
    pub fn cancel(self, window: &mut Window, cx: &mut App) {
        window.release_pointer();
        cx.stop_active_drag(window);
    }
}
