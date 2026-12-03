use gpui::{App, Subscription, Window, WindowAppearance};
use gpui_winui_theme::{AccentPalette, ThemeMode, WinUiTheme};

use crate::root::{set_window_winui_theme, set_winui_theme};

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

struct ThemeModeTracker<F> {
    last_applied: Option<ThemeMode>,
    build_theme: F,
}

impl<F: FnMut(ThemeMode) -> WinUiTheme> ThemeModeTracker<F> {
    fn new(build_theme: F) -> Self {
        Self {
            last_applied: None,
            build_theme,
        }
    }

    fn next_theme(
        &mut self,
        appearance: WindowAppearance,
        high_contrast: bool,
    ) -> Option<WinUiTheme> {
        let mode = theme_mode_from_window(appearance, high_contrast);
        if self.last_applied == Some(mode) {
            return None;
        }
        self.last_applied = Some(mode);
        Some((self.build_theme)(mode))
    }
}

/// Synchronizes the application-wide [`WinUiTheme`] with `window`'s OS appearance
/// and High Contrast state.
///
/// Immediately resolves the active [`ThemeMode`], builds the theme via `build_theme`,
/// and applies it via [`set_winui_theme`]. Subsequent OS appearance updates rebuild
/// only when the resolved [`ThemeMode`] changes.
pub fn observe_system_theme(
    window: &mut Window,
    cx: &mut App,
    build_theme: impl FnMut(ThemeMode) -> WinUiTheme + 'static,
) -> Subscription {
    let mut tracker = ThemeModeTracker::new(build_theme);
    if let Some(theme) = tracker.next_theme(window.appearance(), system_high_contrast()) {
        set_winui_theme(theme, cx);
    }
    window.observe_window_appearance(move |window, cx| {
        sync_system_reduce_motion(cx);
        if let Some(theme) = tracker.next_theme(window.appearance(), system_high_contrast()) {
            set_winui_theme(theme, cx);
        }
    })
}

/// Synchronizes a single window's [`WinUiTheme`] override with `window`'s OS appearance.
pub fn observe_window_system_theme(
    window: &mut Window,
    cx: &mut App,
    build_theme: impl FnMut(ThemeMode) -> WinUiTheme + 'static,
) -> Subscription {
    let mut tracker = ThemeModeTracker::new(build_theme);
    if let Some(theme) = tracker.next_theme(window.appearance(), system_high_contrast()) {
        set_window_winui_theme(Some(theme), window, cx);
    }
    window.observe_window_appearance(move |window, cx| {
        if let Some(theme) = tracker.next_theme(window.appearance(), system_high_contrast()) {
            set_window_winui_theme(Some(theme), window, cx);
        }
    })
}
