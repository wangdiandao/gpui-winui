//! The application theme: the resolved WinUI resources every control reads.

use gpui::{App, Global, Window, WindowAppearance};
use gpui_base::ThemeAppearance;
use gpui_winui_theme::{Density, SystemInputs, Theme, ThemeVariant, keys};

use crate::system::{high_contrast_enabled, read_system_inputs};

/// The theme an application asks for, as `Application.RequestedTheme` /
/// `FrameworkElement.RequestedTheme` in WinUI.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum RequestedTheme {
    /// Follow the system light or dark setting.
    #[default]
    Default,
    /// Always light.
    Light,
    /// Always dark.
    Dark,
}

/// The application-wide WinUI theme state.
pub struct WinUiTheme {
    theme: Theme,
    requested: RequestedTheme,
    density: Density,
    system_dark: bool,
}

impl Global for WinUiTheme {}

impl WinUiTheme {
    fn variant(requested: RequestedTheme, system_dark: bool) -> ThemeVariant {
        if high_contrast_enabled() {
            return ThemeVariant::HighContrast;
        }
        match requested {
            RequestedTheme::Light => ThemeVariant::Light,
            RequestedTheme::Dark => ThemeVariant::Dark,
            RequestedTheme::Default if system_dark => ThemeVariant::Dark,
            RequestedTheme::Default => ThemeVariant::Light,
        }
    }

    fn rebuild(&mut self, inputs: SystemInputs) -> bool {
        let variant = Self::variant(self.requested, self.system_dark);
        let next = Theme::with_options(variant, self.density, inputs);
        if next == self.theme {
            return false;
        }
        self.theme = next;
        true
    }
}

/// Installs the theme global. Called by [`crate::init`].
pub(crate) fn install(cx: &mut App) {
    let system_dark = is_dark(cx.window_appearance());
    let requested = RequestedTheme::Default;
    let density = Density::Standard;
    let theme = Theme::with_options(
        WinUiTheme::variant(requested, system_dark),
        density,
        read_system_inputs(),
    );
    cx.set_global(WinUiTheme {
        theme,
        requested,
        density,
        system_dark,
    });
    project_base_theme(cx);
}

/// Projects the WinUI theme into `gpui_base::Theme`, which `gpui-base` reads for text
/// input (text, selection, caret) and its defaults. Controls pass explicit styles
/// for everything else.
fn project_base_theme(cx: &mut App) {
    let theme = cx.global::<WinUiTheme>().theme.clone();
    let color = |key| crate::paint::hsla(theme.color(key));
    let mut base = gpui_base::Theme::global(cx);
    base.appearance = match theme.variant() {
        ThemeVariant::Light => ThemeAppearance::Light,
        ThemeVariant::Dark | ThemeVariant::HighContrast => ThemeAppearance::Dark,
    };
    let colors = &mut base.tokens.colors;
    colors.foreground = color(keys::TEXT_FILL_COLOR_PRIMARY_BRUSH);
    colors.muted_foreground = color(keys::TEXT_FILL_COLOR_SECONDARY_BRUSH);
    colors.selection = color(keys::TEXT_CONTROL_SELECTION_HIGHLIGHT_COLOR);
    colors.ring = color(keys::SYSTEM_CONTROL_FOCUS_VISUAL_PRIMARY_BRUSH);
    colors.background = color(keys::SOLID_BACKGROUND_FILL_COLOR_BASE_BRUSH);
    colors.border = color(keys::CONTROL_STROKE_COLOR_DEFAULT_BRUSH);
    let body = crate::text::TextSpec::ramp(&theme, crate::text::TypeRamp::Body);
    base.tokens.typography.sans = body.family.clone();
    cx.set_global(base);
}

fn is_dark(appearance: WindowAppearance) -> bool {
    matches!(
        appearance,
        WindowAppearance::Dark | WindowAppearance::VibrantDark
    )
}

/// The active theme.
pub fn theme(cx: &App) -> &Theme {
    &cx.global::<WinUiTheme>().theme
}

/// The requested theme.
pub fn requested_theme(cx: &App) -> RequestedTheme {
    cx.global::<WinUiTheme>().requested
}

/// The density.
pub fn density(cx: &App) -> Density {
    cx.global::<WinUiTheme>().density
}

/// Sets the requested theme and refreshes every window if the result changes.
pub fn set_requested_theme(requested: RequestedTheme, cx: &mut App) {
    update(cx, |state| state.requested = requested);
}

/// Sets the density and refreshes every window if the result changes.
pub fn set_density(density: Density, cx: &mut App) {
    update(cx, |state| state.density = density);
}

/// Re-reads the system appearance, accent colors, and contrast theme. The window
/// root calls this when a window's appearance changes or it is activated.
pub fn sync_system(window: &Window, cx: &mut App) {
    // GPUI does not follow the Windows animation setting live.
    gpui_base::apply_system_reduce_motion(cx);
    let dark = is_dark(window.appearance());
    update(cx, |state| state.system_dark = dark);
}

fn update(cx: &mut App, change: impl FnOnce(&mut WinUiTheme)) {
    let inputs = read_system_inputs();
    let state = cx.global_mut::<WinUiTheme>();
    change(state);
    if state.rebuild(inputs) {
        project_base_theme(cx);
        crate::root::theme_changed(cx);
    }
}
