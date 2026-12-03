use std::{cell::RefCell, rc::Rc};

use gpui::{App, Subscription, Window, WindowAppearance};
use gpui_winui_theme::{
    AccentPalette, Argb, ColorRole, ColorScheme, HighContrastPalette, ThemeMode, WinUiTheme,
};

use crate::root::{
    apply_window_backdrop, refresh_inherited_window_backdrops, set_window_winui_theme,
    set_winui_theme, window_winui_theme,
};

/// The source and value of the application's reduced-motion preference.
///
/// Owned by GPUI WinUI so downstream applications do not couple to `gpui-base` types.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub enum ReduceMotionPreference {
    /// Follow the operating system's reduced-motion setting.
    #[default]
    System,
    /// Reduce motion regardless of the operating system preference.
    Reduce,
    /// Allow motion regardless of the operating system preference.
    Allow,
}

impl ReduceMotionPreference {
    pub(crate) const fn to_base(self) -> gpui_base::ReduceMotionPreference {
        match self {
            Self::System => gpui_base::ReduceMotionPreference::System,
            Self::Reduce => gpui_base::ReduceMotionPreference::Reduce,
            Self::Allow => gpui_base::ReduceMotionPreference::Allow,
        }
    }
}

/// Selects the application's reduced-motion preference.
///
/// Delegates to `gpui_base::set_reduce_motion_preference`. Under GPUI's test scheduler,
/// explicit choices apply without querying the host OS.
pub fn set_reduce_motion_preference(preference: ReduceMotionPreference, cx: &mut App) {
    gpui_base::set_reduce_motion_preference(preference.to_base(), cx);
}

/// Re-reads the operating system's reduced-motion preference into `App::reduce_motion`.
pub fn sync_system_reduce_motion(cx: &mut App) {
    gpui_base::apply_system_reduce_motion(cx);
}

/// Converts a Win32 `COLORREF` (`0x00BBGGRR`) into an opaque [`Argb`].
pub const fn argb_from_win32_colorref(colorref: u32) -> Argb {
    let red = (colorref & 0xFF) as u8;
    let green = ((colorref >> 8) & 0xFF) as u8;
    let blue = ((colorref >> 16) & 0xFF) as u8;
    Argb::from_rgb(red, green, blue)
}

/// Constructs a [`HighContrastPalette`] from the eight Win32 `GetSysColor` `COLORREF` values:
/// `[COLOR_WINDOW, COLOR_WINDOWTEXT, COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT, COLOR_BTNFACE,
/// COLOR_BTNTEXT, COLOR_GRAYTEXT, COLOR_HOTLIGHT]`.
pub const fn high_contrast_palette_from_win32_colorrefs(colors: [u32; 8]) -> HighContrastPalette {
    HighContrastPalette {
        window: argb_from_win32_colorref(colors[0]),
        window_text: argb_from_win32_colorref(colors[1]),
        highlight: argb_from_win32_colorref(colors[2]),
        highlight_text: argb_from_win32_colorref(colors[3]),
        button_face: argb_from_win32_colorref(colors[4]),
        button_text: argb_from_win32_colorref(colors[5]),
        gray_text: argb_from_win32_colorref(colors[6]),
        hotlight: argb_from_win32_colorref(colors[7]),
    }
}

/// Clamps a raw OS text scale factor to WinUI's supported `1.0..=2.0` range.
///
/// Non-finite values (`NaN`, `±inf`) fall back to `1.0`.
pub fn clamp_text_scale(scale: f64) -> f32 {
    if !scale.is_finite() {
        return 1.0;
    }
    (scale as f32).clamp(1.0, 2.0)
}

/// Returns whether Windows High Contrast mode is currently enabled on the host OS.
///
/// Always returns `false` on non-Windows platforms.
pub fn system_high_contrast() -> bool {
    #[cfg(target_os = "windows")]
    {
        super::windows_platform::is_high_contrast_enabled()
    }
    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

/// Reads the live 8-color Windows High Contrast `SystemColor` palette.
///
/// On Windows when High Contrast mode is active, reads `COLOR_WINDOW`, `COLOR_WINDOWTEXT`,
/// `COLOR_HIGHLIGHT`, `COLOR_HIGHLIGHTTEXT`, `COLOR_BTNFACE`, `COLOR_BTNTEXT`, `COLOR_GRAYTEXT`,
/// and `COLOR_HOTLIGHT` via Win32 `GetSysColor`. Falls back to [`HighContrastPalette::AQUATIC`]
/// when High Contrast is inactive or on non-Windows platforms.
pub fn system_high_contrast_palette() -> HighContrastPalette {
    #[cfg(target_os = "windows")]
    {
        super::windows_platform::read_system_high_contrast_palette()
            .unwrap_or(HighContrastPalette::AQUATIC)
    }
    #[cfg(not(target_os = "windows"))]
    {
        HighContrastPalette::AQUATIC
    }
}

/// Returns whether OS transparency effects are enabled (Windows Settings → Transparency effects).
///
/// Defaults to `true` when unavailable or on non-Windows platforms.
pub fn system_transparency_enabled() -> bool {
    #[cfg(target_os = "windows")]
    {
        super::windows_platform::is_transparency_enabled()
    }
    #[cfg(not(target_os = "windows"))]
    {
        true
    }
}

/// Reads the host OS accent color ramp as a 7-step [`AccentPalette`].
///
/// On Windows, queries `Windows.UI.ViewManagement.UISettings` for the live 7-step
/// accent ramp (`AccentLight3`..`AccentDark3`), falling back gracefully to
/// [`AccentPalette::DEFAULT`] (`#0078D4`) when unavailable. On macOS and Linux,
/// returns [`AccentPalette::DEFAULT`].
pub fn system_accent_palette() -> AccentPalette {
    #[cfg(target_os = "windows")]
    {
        super::windows_platform::read_system_accent_palette().unwrap_or(AccentPalette::DEFAULT)
    }
    #[cfg(not(target_os = "windows"))]
    {
        AccentPalette::DEFAULT
    }
}

/// Reads the host OS accessibility text scale factor, clamped to `1.0..=2.0`.
///
/// On Windows, queries `Windows.UI.ViewManagement.UISettings::TextScaleFactor`,
/// falling back to `1.0` when unavailable. On macOS and Linux, returns `1.0`.
pub fn system_text_scale() -> f32 {
    #[cfg(target_os = "windows")]
    {
        super::windows_platform::read_system_text_scale().unwrap_or(1.0)
    }
    #[cfg(not(target_os = "windows"))]
    {
        1.0
    }
}

/// Maps a GPUI [`WindowAppearance`] to a WinUI [`ThemeMode`], respecting High Contrast when enabled.
pub fn theme_mode_from_window(appearance: WindowAppearance, high_contrast: bool) -> ThemeMode {
    if high_contrast {
        return ThemeMode::HighContrast;
    }
    match appearance {
        WindowAppearance::Light | WindowAppearance::VibrantLight => ThemeMode::Light,
        WindowAppearance::Dark | WindowAppearance::VibrantDark => ThemeMode::Dark,
    }
}

/// Returns the current operating system [`ThemeMode`] (`Light`, `Dark`, or `HighContrast`).
///
/// Call this before opening the first window to initialize [`crate::WinUiRoot::init`]
/// without a light-to-dark flash.
pub fn system_theme_mode(cx: &App) -> ThemeMode {
    theme_mode_from_window(cx.window_appearance(), system_high_contrast())
}

/// Snapshot of host OS theme-affecting settings used to detect live system changes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SystemThemeSnapshot {
    /// Resolved theme mode (`Light`, `Dark`, or `HighContrast`).
    pub mode: ThemeMode,
    /// Live 7-step OS accent ramp (`AccentPalette::DEFAULT` on non-Windows).
    pub accent: AccentPalette,
    /// Live 8-color High Contrast palette when High Contrast is active (`None` otherwise).
    pub high_contrast_palette: Option<HighContrastPalette>,
    /// Whether OS transparency effects are enabled.
    pub transparency_enabled: bool,
    /// Clamped OS accessibility text scale factor (`1.0..=2.0`).
    pub text_scale: f32,
}

impl SystemThemeSnapshot {
    /// Captures the current host OS theme settings for a window with `appearance`.
    pub fn capture(appearance: WindowAppearance) -> Self {
        let high_contrast = system_high_contrast();
        let mode = theme_mode_from_window(appearance, high_contrast);
        Self {
            mode,
            accent: system_accent_palette(),
            high_contrast_palette: high_contrast.then(system_high_contrast_palette),
            transparency_enabled: system_transparency_enabled(),
            text_scale: system_text_scale(),
        }
    }

    /// Captures the current host OS theme settings from `cx.window_appearance()`.
    pub fn capture_app(cx: &App) -> Self {
        Self::capture(cx.window_appearance())
    }

    /// Builds a [`WinUiTheme`] matching this snapshot's mode, accent, High Contrast palette,
    /// and clamped text scale.
    pub fn to_theme(self) -> WinUiTheme {
        let colors = match self.mode {
            ThemeMode::HighContrast => ColorScheme::high_contrast_with_palette(
                self.high_contrast_palette
                    .unwrap_or(HighContrastPalette::AQUATIC),
            ),
            ThemeMode::Light | ThemeMode::Dark => ColorScheme::with_accent(self.mode, self.accent),
        };
        WinUiTheme::new(self.mode)
            .colors(colors)
            .text_scale(self.text_scale)
    }
}

/// Builds a [`WinUiTheme`] initialized from the current host OS mode, accent color,
/// live High Contrast palette (when active), and accessibility text scale.
pub fn system_theme(cx: &App) -> WinUiTheme {
    SystemThemeSnapshot::capture_app(cx).to_theme()
}

/// Result of evaluating a new [`SystemThemeSnapshot`] against the previously applied snapshot.
#[derive(Clone, Debug, PartialEq)]
pub struct SystemThemeUpdate {
    /// Rebuilt [`WinUiTheme`] with live OS High Contrast palette and text scale applied when
    /// the builder did not supply explicit overrides.
    pub theme: WinUiTheme,
    /// Whether OS transparency effects changed since the previous snapshot.
    pub transparency_changed: bool,
}

/// Tracks the last applied [`SystemThemeSnapshot`] and rebuilds themes whenever OS mode,
/// accent color, High Contrast palette, transparency preference, or text scale changes.
pub struct SystemThemeTracker<F> {
    last_applied: Option<SystemThemeSnapshot>,
    build_theme: F,
}

impl<F: FnMut(ThemeMode) -> WinUiTheme> SystemThemeTracker<F> {
    /// Creates a new tracker wrapping `build_theme`.
    pub fn new(build_theme: F) -> Self {
        Self {
            last_applied: None,
            build_theme,
        }
    }

    /// Evaluates `snapshot` and returns a [`SystemThemeUpdate`] when any tracked OS input changed.
    pub fn next_update(&mut self, snapshot: SystemThemeSnapshot) -> Option<SystemThemeUpdate> {
        let transparency_changed = self
            .last_applied
            .is_some_and(|prev| prev.transparency_enabled != snapshot.transparency_enabled);
        if self.last_applied == Some(snapshot) {
            return None;
        }
        self.last_applied = Some(snapshot);
        let theme = apply_system_snapshot_defaults((self.build_theme)(snapshot.mode), snapshot);
        Some(SystemThemeUpdate {
            theme,
            transparency_changed,
        })
    }
}

fn uses_baseline_high_contrast_colors(theme: &WinUiTheme) -> bool {
    if theme.mode() != ThemeMode::HighContrast {
        return false;
    }
    let baseline = ColorScheme::high_contrast();
    ColorRole::ALL
        .iter()
        .all(|&role| theme.color(role) == baseline.color(role))
}

fn apply_system_snapshot_defaults(
    mut theme: WinUiTheme,
    snapshot: SystemThemeSnapshot,
) -> WinUiTheme {
    if snapshot.mode == ThemeMode::HighContrast
        && let Some(palette) = snapshot.high_contrast_palette
        && uses_baseline_high_contrast_colors(&theme)
    {
        theme.colors = ColorScheme::high_contrast_with_palette(palette);
    }
    if (theme.typography.text_scale() - 1.0).abs() < f32::EPSILON {
        theme = theme.text_scale(snapshot.text_scale);
    }
    theme
}

#[cfg(target_os = "windows")]
mod signal {
    use std::{
        future::Future,
        pin::Pin,
        sync::{Arc, Mutex},
        task::{Context, Poll, Waker},
    };

    #[derive(Default)]
    struct State {
        pending: bool,
        closed: bool,
        waker: Option<Waker>,
    }

    #[derive(Clone, Default)]
    pub(crate) struct Signal(Arc<Mutex<State>>);

    impl Signal {
        pub(crate) fn notify(&self) {
            let waker = {
                let mut state = self.0.lock().unwrap_or_else(|e| e.into_inner());
                if state.closed {
                    return;
                }
                state.pending = true;
                state.waker.take()
            };
            if let Some(waker) = waker {
                waker.wake();
            }
        }

        pub(crate) fn close(&self) {
            let waker = {
                let mut state = self.0.lock().unwrap_or_else(|e| e.into_inner());
                state.closed = true;
                state.waker.take()
            };
            if let Some(waker) = waker {
                waker.wake();
            }
        }

        pub(crate) fn wait(&self) -> Wait<'_> {
            Wait(self)
        }
    }

    pub(crate) struct Wait<'a>(&'a Signal);

    impl Future for Wait<'_> {
        type Output = bool;

        fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
            let mut state = self.0.0.lock().unwrap_or_else(|e| e.into_inner());
            if state.closed {
                return Poll::Ready(false);
            }
            if state.pending {
                state.pending = false;
                return Poll::Ready(true);
            }
            state.waker = Some(cx.waker().clone());
            Poll::Pending
        }
    }
}

#[cfg(target_os = "windows")]
fn subscribe_windows_ui_settings(
    window: &Window,
    cx: &App,
    mut on_change: impl FnMut(&mut Window, &mut App) + 'static,
) -> Option<Subscription> {
    if cx.is_test() {
        return None;
    }
    let signal = signal::Signal::default();
    let signal_tx = signal.clone();
    let watcher = super::windows_platform::watch_ui_settings(move || signal_tx.notify())?;
    let signal_rx = signal.clone();
    let task = window.spawn(cx, async move |async_cx| {
        while signal_rx.wait().await {
            if async_cx.update(|window, cx| on_change(window, cx)).is_err() {
                break;
            }
        }
    });
    Some(Subscription::new(move || {
        signal.close();
        drop(watcher);
        drop(task);
    }))
}

#[cfg(target_os = "windows")]
fn defer_window_backdrop_resync(window: &Window, cx: &mut App) {
    let handle = window.window_handle();
    cx.defer(move |cx| {
        let _ = handle.update(cx, |_, window, cx| {
            let theme = window_winui_theme(window, cx).clone();
            apply_window_backdrop(&theme, window);
        });
    });
}

fn observe_system_theme_impl(
    window: &mut Window,
    cx: &mut App,
    build_theme: impl FnMut(ThemeMode) -> WinUiTheme + 'static,
    window_scoped: bool,
) -> Subscription {
    let tracker = Rc::new(RefCell::new(SystemThemeTracker::new(build_theme)));

    let apply_update = move |update: SystemThemeUpdate, window: &mut Window, cx: &mut App| {
        if window_scoped {
            set_window_winui_theme(Some(update.theme), window, cx);
            if update.transparency_changed {
                let effective = window_winui_theme(window, cx).clone();
                apply_window_backdrop(&effective, window);
                window.refresh();
            }
        } else {
            set_winui_theme(update.theme, cx);
            if update.transparency_changed {
                refresh_inherited_window_backdrops(cx);
            }
        }
    };

    let initial = SystemThemeSnapshot::capture(window.appearance());
    if let Some(update) = tracker.borrow_mut().next_update(initial) {
        apply_update(update, window, cx);
    }

    #[cfg(target_os = "windows")]
    let tracker_winrt = tracker.clone();
    let appearance_sub = window.observe_window_appearance(move |window, cx| {
        if !window_scoped {
            sync_system_reduce_motion(cx);
        }
        let snapshot = SystemThemeSnapshot::capture(window.appearance());
        if let Some(update) = tracker.borrow_mut().next_update(snapshot) {
            apply_update(update, window, cx);
        }
        #[cfg(target_os = "windows")]
        defer_window_backdrop_resync(window, cx);
    });

    #[cfg(target_os = "windows")]
    {
        if let Some(winrt_sub) = subscribe_windows_ui_settings(window, cx, move |window, cx| {
            if !window_scoped {
                sync_system_reduce_motion(cx);
            }
            let snapshot = SystemThemeSnapshot::capture(window.appearance());
            if let Some(update) = tracker_winrt.borrow_mut().next_update(snapshot) {
                apply_update(update, window, cx);
            }
        }) {
            return Subscription::join(appearance_sub, winrt_sub);
        }
    }

    appearance_sub
}

/// Synchronizes the application-wide [`WinUiTheme`] with `window`'s OS appearance,
/// High Contrast palette, accent color, transparency preference, text scale, and reduced motion.
///
/// Immediately captures a [`SystemThemeSnapshot`], builds the theme via `build_theme`, applies
/// live High Contrast colors and clamped OS text scale unless explicitly overridden by
/// `build_theme`, and installs it via [`set_winui_theme`]. Subsequent OS updates rebuild whenever
/// any tracked system input changes.
pub fn observe_system_theme(
    window: &mut Window,
    cx: &mut App,
    build_theme: impl FnMut(ThemeMode) -> WinUiTheme + 'static,
) -> Subscription {
    observe_system_theme_impl(window, cx, build_theme, false)
}

/// Synchronizes a single window's [`WinUiTheme`] override with `window`'s OS appearance,
/// High Contrast palette, accent color, transparency preference, and text scale.
pub fn observe_window_system_theme(
    window: &mut Window,
    cx: &mut App,
    build_theme: impl FnMut(ThemeMode) -> WinUiTheme + 'static,
) -> Subscription {
    observe_system_theme_impl(window, cx, build_theme, true)
}
