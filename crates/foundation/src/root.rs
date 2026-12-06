mod base_projection;
mod system_sync;
#[cfg(target_os = "windows")]
pub(crate) mod windows_platform;

use std::{cell::RefCell, collections::HashMap, rc::Rc};

use gpui::{
    AnyView, App, AppContext, Global, Render, Subscription, Window, WindowBackgroundAppearance,
    WindowHandle, WindowId, WindowOptions,
};
use gpui_base::{LayoutDirection, Root, Theme};
use gpui_winui_theme::{
    Direction, MaterialBackdrop, MaterialContext, MaterialFallback, ThemeMode, WinUiTheme,
};

use crate::{
    strings::init_default_strings,
    typography::{font_cache_revision, refresh_installed_fonts},
};

pub use base_projection::project_base_theme;
use base_projection::{project_base_colors, project_base_metrics};
pub use system_sync::{
    ReduceMotionPreference, SystemThemeSnapshot, SystemThemeTracker, SystemThemeUpdate,
    argb_from_win32_colorref, clamp_text_scale, high_contrast_palette_from_win32_colorrefs,
    observe_system_theme, observe_window_system_theme, set_reduce_motion_preference,
    sync_system_reduce_motion, system_accent_palette, system_high_contrast,
    system_high_contrast_palette, system_text_scale, system_theme, system_theme_mode,
    system_transparency_enabled,
};

struct ActiveWinUiTheme(Rc<WinUiTheme>);

impl Global for ActiveWinUiTheme {}

struct WindowThemeEntry {
    theme: Rc<WinUiTheme>,
    projected: RefCell<Option<(u64, Theme)>>,
}

#[derive(Default)]
struct WindowWinUiThemes(HashMap<WindowId, WindowThemeEntry>);

impl Global for WindowWinUiThemes {}

/// Initializes WinUI and `gpui-base` before the application opens its first window.
pub struct WinUiRoot;

impl WinUiRoot {
    /// Initializes `gpui-base`, refreshes installed fonts, installs default [`crate::WinUiStrings`],
    /// and sets the application-wide [`WinUiTheme`]. Call once at startup before opening windows.
    pub fn init(theme: WinUiTheme, cx: &mut App) {
        gpui_base::init(cx);
        refresh_installed_fonts(cx);
        init_default_strings(cx);
        apply_winui_theme(theme, true, cx);
    }

    /// Opens a window whose `gpui_base::Root` owns overlays, dialogs, and focus traps.
    ///
    /// Configures the initial [`WindowBackgroundAppearance`] from the active [`WinUiTheme`]
    /// backdrop preference when the caller left `options.window_background` at its default `Opaque`,
    /// and synchronizes Windows DWM immersive dark mode to match the active theme mode.
    pub fn open_window<V: Render>(
        mut options: WindowOptions,
        cx: &mut App,
        build: impl FnOnce(&mut Window, &mut App) -> gpui::Entity<V>,
    ) -> gpui::Result<WindowHandle<Root>> {
        if !cx.has_global::<ActiveWinUiTheme>() {
            Self::init(WinUiTheme::default(), cx);
        }
        let active_theme = cx.global::<ActiveWinUiTheme>().0.clone();
        if options.window_background == WindowBackgroundAppearance::Opaque {
            let ctx = default_material_context(true);
            options.window_background = preferred_window_background(&active_theme, ctx);
        }

        cx.open_window(options, move |window, cx| {
            #[cfg(target_os = "windows")]
            windows_platform::set_rounded_window_corners(window);
            apply_window_backdrop(&active_theme, window);
            let view = AnyView::from(build(window, cx));
            cx.new(|cx| {
                cx.observe_window_activation(window, |_, window, cx| {
                    let theme = window_theme_handle(window, cx).clone();
                    apply_window_backdrop(&theme, window);
                    window.refresh();
                })
                .detach();
                Root::new(view, window, cx)
            })
        })
    }

    /// Synchronizes the application-wide [`WinUiTheme`] with OS appearance, High Contrast,
    /// and accent preferences. Convenience alias for [`observe_system_theme`].
    pub fn sync_system_theme(
        window: &mut Window,
        cx: &mut App,
        build_theme: impl FnMut(ThemeMode) -> WinUiTheme + 'static,
    ) -> Subscription {
        observe_system_theme(window, cx, build_theme)
    }

    /// Synchronizes a single window's [`WinUiTheme`] override with OS appearance.
    /// Convenience alias for [`observe_window_system_theme`].
    pub fn sync_window_system_theme(
        window: &mut Window,
        cx: &mut App,
        build_theme: impl FnMut(ThemeMode) -> WinUiTheme + 'static,
    ) -> Subscription {
        observe_window_system_theme(window, cx, build_theme)
    }
}

/// Returns whether `theme` resolves to dark window chrome polarity for DWM
/// (`DWMWA_USE_IMMERSIVE_DARK_MODE`).
pub fn theme_prefers_dark_chrome(theme: &WinUiTheme) -> bool {
    match theme.mode() {
        ThemeMode::Light => false,
        ThemeMode::Dark => true,
        ThemeMode::HighContrast => {
            theme
                .color(gpui_winui_theme::ColorRole::SolidBackgroundFillBase)
                .relative_luminance()
                < 0.5
        }
    }
}

/// Computes the runtime [`MaterialContext`] for `window` and `theme`.
///
/// On Windows, `apply_window_backdrop` synchronizes `DWMWA_USE_IMMERSIVE_DARK_MODE` to match
/// `theme`'s effective polarity before applying `Mica` / `MicaAlt`, so native DWM backdrops stay
/// active even when the application explicitly overrides OS Light/Dark polarity.
pub(crate) fn window_material_context(_theme: &WinUiTheme, window: &Window) -> MaterialContext {
    MaterialContext {
        active_window: window.is_window_active(),
        transparency_enabled: system_transparency_enabled(),
        native_backdrop_supported: cfg!(target_os = "windows"),
    }
}

/// Computes the default runtime [`MaterialContext`] for the current host OS.
pub(crate) fn default_material_context(active_window: bool) -> MaterialContext {
    MaterialContext {
        active_window,
        transparency_enabled: system_transparency_enabled(),
        native_backdrop_supported: cfg!(target_os = "windows"),
    }
}

/// Resolves the GPUI [`WindowBackgroundAppearance`] corresponding to `theme`'s backdrop
/// under `context`.
pub(crate) fn preferred_window_background(
    theme: &WinUiTheme,
    context: MaterialContext,
) -> WindowBackgroundAppearance {
    match theme.resolve_backdrop(context) {
        MaterialFallback::NativeDwm {
            backdrop: MaterialBackdrop::Mica,
            ..
        } => WindowBackgroundAppearance::MicaBackdrop,
        MaterialFallback::NativeDwm {
            backdrop: MaterialBackdrop::MicaAlt,
            ..
        } => WindowBackgroundAppearance::MicaAltBackdrop,
        MaterialFallback::AcrylicSurface { .. } if context.native_backdrop_supported => {
            WindowBackgroundAppearance::Blurred
        }
        _ => WindowBackgroundAppearance::Opaque,
    }
}

/// Applies `theme`'s backdrop preference and Windows DWM immersive dark mode to `window`.
///
/// On Windows 11, synchronizes `DWMWA_USE_IMMERSIVE_DARK_MODE` to match `theme`'s effective
/// light/dark polarity before switching between `MicaBackdrop`, `MicaAltBackdrop`, `Blurred`,
/// and `Opaque`, and resets `DWMWA_SYSTEMBACKDROP_TYPE` to `DWMSBT_NONE` when falling back
/// to `Opaque`.
pub fn apply_window_backdrop(theme: &WinUiTheme, window: &Window) {
    #[cfg(target_os = "windows")]
    {
        windows_platform::set_immersive_dark_mode(window, theme_prefers_dark_chrome(theme));
    }

    let context = window_material_context(theme, window);
    let appearance = preferred_window_background(theme, context);
    window.set_background_appearance(appearance);

    #[cfg(target_os = "windows")]
    {
        if appearance == WindowBackgroundAppearance::Opaque {
            windows_platform::reset_system_backdrop_none(window);
        }
    }
}

/// Returns the shared application [`WinUiTheme`] installed by [`WinUiRoot::init`].
pub fn winui_theme(cx: &App) -> &WinUiTheme {
    &cx.global::<ActiveWinUiTheme>().0
}

/// Resolves a window's theme override or falls back to the current application [`WinUiTheme`].
pub fn window_winui_theme<'a>(window: &Window, cx: &'a App) -> &'a WinUiTheme {
    window_theme_handle(window, cx)
}

pub(crate) fn window_override_handle<'a>(
    window: &Window,
    cx: &'a App,
) -> Option<&'a Rc<WinUiTheme>> {
    cx.try_global::<WindowWinUiThemes>()
        .and_then(|themes| themes.0.get(&window.window_handle().window_id()))
        .map(|entry| &entry.theme)
}

pub(crate) fn window_theme_handle<'a>(window: &Window, cx: &'a App) -> &'a Rc<WinUiTheme> {
    window_override_handle(window, cx).unwrap_or_else(|| &cx.global::<ActiveWinUiTheme>().0)
}

pub(crate) fn cached_window_base_theme(window: &Window, cx: &App) -> Theme {
    let Some(entry) = cx
        .try_global::<WindowWinUiThemes>()
        .and_then(|themes| themes.0.get(&window.window_handle().window_id()))
    else {
        return Theme::global(cx);
    };
    let revision = font_cache_revision(cx);
    if let Some((cached_rev, cached_theme)) = entry.projected.borrow().as_ref()
        && *cached_rev == revision
    {
        return cached_theme.clone();
    }
    let projected = project_base_theme(&entry.theme, cx);
    *entry.projected.borrow_mut() = Some((revision, projected.clone()));
    projected
}

/// Sets or clears a window-local [`WinUiTheme`] override without mutating the application global.
pub fn set_window_winui_theme(theme: Option<WinUiTheme>, window: &mut Window, cx: &mut App) {
    let fonts_changed = refresh_installed_fonts(cx);
    if !fonts_changed && window_override_handle(window, cx).map(Rc::as_ref) == theme.as_ref() {
        return;
    }
    if !cx.has_global::<WindowWinUiThemes>() {
        cx.set_global(WindowWinUiThemes::default());
        cx.on_window_closed(|cx, id| {
            cx.global_mut::<WindowWinUiThemes>().0.remove(&id);
        })
        .detach();
    }
    let id = window.window_handle().window_id();
    let projected = theme
        .as_ref()
        .map(|t| (font_cache_revision(cx), project_base_theme(t, cx)));
    let effective = theme
        .as_ref()
        .cloned()
        .unwrap_or_else(|| (*cx.global::<ActiveWinUiTheme>().0).clone());
    let themes = &mut cx.global_mut::<WindowWinUiThemes>().0;
    if let Some(theme) = theme {
        themes.insert(
            id,
            WindowThemeEntry {
                theme: Rc::new(theme),
                projected: RefCell::new(projected),
            },
        );
    } else {
        themes.remove(&id);
    }
    apply_window_backdrop(&effective, window);
    window.refresh();
}

/// Updates the application [`WinUiTheme`], projects it into `gpui_base::Theme`, updates
/// `gpui_base::LayoutDirection`, and refreshes windows without local overrides.
pub fn set_winui_theme(theme: WinUiTheme, cx: &mut App) {
    let fonts_changed = refresh_installed_fonts(cx);
    if !fonts_changed
        && cx
            .try_global::<ActiveWinUiTheme>()
            .is_some_and(|previous| *previous.0 == theme)
    {
        return;
    }
    apply_winui_theme(theme, true, cx);
}

fn apply_winui_theme(theme: WinUiTheme, project_metrics: bool, cx: &mut App) {
    let mut projected = Theme::global(cx);
    project_base_colors(&mut projected, &theme);
    if project_metrics {
        project_base_metrics(&mut projected, &theme, cx);
    }
    let base_dir = match theme.layout.direction {
        Direction::Ltr => LayoutDirection::Ltr,
        Direction::Rtl => LayoutDirection::Rtl,
    };
    base_dir.set_global(cx);
    let theme_rc = Rc::new(theme);
    cx.set_global(ActiveWinUiTheme(theme_rc.clone()));
    cx.set_global(projected);
    refresh_inherited_windows(&theme_rc, cx);
}

pub(crate) fn refresh_inherited_window_backdrops(cx: &mut App) {
    let Some(theme) = cx.try_global::<ActiveWinUiTheme>().map(|t| t.0.clone()) else {
        return;
    };
    refresh_inherited_windows(&theme, cx);
}

fn refresh_inherited_windows(theme: &Rc<WinUiTheme>, cx: &mut App) {
    let overridden: Vec<WindowId> = cx
        .try_global::<WindowWinUiThemes>()
        .map(|themes| themes.0.keys().copied().collect())
        .unwrap_or_default();
    let theme = theme.clone();
    // Defer window updates so calling `set_winui_theme` inside a window event handler
    // does not fail on a reentrant window borrow before syncing DWM backdrop/dark mode.
    cx.defer(move |cx| {
        for handle in cx.windows() {
            if !overridden.contains(&handle.window_id()) {
                let _ = handle.update(cx, |_, window, _| {
                    apply_window_backdrop(&theme, window);
                    window.refresh();
                });
            }
        }
    });
    cx.refresh_windows();
}
