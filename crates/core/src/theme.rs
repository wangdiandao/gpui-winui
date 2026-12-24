//! The application theme: the resolved WinUI resources every control reads.

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, Global, GlobalElementId, InspectorElementId,
    IntoElement, LayoutId, Pixels, Window, WindowAppearance,
};
use gpui_base::ThemeAppearance;
use gpui_winui_theme::{AccentColors, Density, SystemInputs, Theme, ThemeVariant, keys};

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

/// The application-wide WinUI theme state, a GPUI global.
///
/// It is replaced only when the requested theme, the density, or a system value
/// changes, so `cx.observe_global::<WinUiTheme>` reports theme changes. Read it
/// with [`theme`], [`requested_theme`], and [`density`].
#[derive(Clone, Debug)]
pub struct WinUiTheme {
    theme: Theme,
    requested: RequestedTheme,
    density: Density,
    system_dark: bool,
    accent: Option<AccentColors>,
}

impl Global for WinUiTheme {}

/// The [`ThemeScope`] being laid out or painted. It is not part of [`WinUiTheme`]
/// because entering a scope would notify that global's observers on every frame.
#[derive(Default)]
struct ScopeState {
    /// The theme of the innermost scope.
    active: Option<Theme>,
    /// Themes resolved for scopes, cleared when the theme is rebuilt.
    resolved: Vec<Theme>,
}

impl Global for ScopeState {}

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

    /// Resolves the theme again if one of its inputs changed.
    fn rebuild(&mut self, mut inputs: SystemInputs) -> bool {
        if let Some(accent) = self.accent {
            inputs.accent = accent;
        }
        let variant = Self::variant(self.requested, self.system_dark);
        let theme = &self.theme;
        if variant == theme.variant()
            && self.density == theme.density()
            && inputs == *theme.inputs()
        {
            return false;
        }
        self.theme = Theme::with_options(variant, self.density, inputs);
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
        accent: None,
    });
    cx.set_global(ScopeState::default());
    project_base_theme(cx);
    crate::system::follow_system_colors(cx, |cx| {
        let dark = is_dark(cx.window_appearance());
        update(cx, |state| state.system_dark = dark);
    });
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

/// The active theme: the application theme, or inside a [`ThemeScope`] the theme of
/// that scope.
///
/// # Panics
///
/// Panics if [`crate::init`] has not been called.
pub fn theme(cx: &App) -> &Theme {
    match cx.try_global::<ScopeState>() {
        Some(ScopeState {
            active: Some(theme),
            ..
        }) => theme,
        _ => &cx.global::<WinUiTheme>().theme,
    }
}

/// The theme the application asked for with [`set_requested_theme`].
///
/// # Panics
///
/// Panics if [`crate::init`] has not been called.
pub fn requested_theme(cx: &App) -> RequestedTheme {
    cx.global::<WinUiTheme>().requested
}

/// The application density.
///
/// # Panics
///
/// Panics if [`crate::init`] has not been called.
pub fn density(cx: &App) -> Density {
    cx.global::<WinUiTheme>().density
}

/// Sets the requested theme and refreshes every window if the result changes.
///
/// # Panics
///
/// Panics if [`crate::init`] has not been called.
pub fn set_requested_theme(requested: RequestedTheme, cx: &mut App) {
    update(cx, |state| state.requested = requested);
}

/// Sets the density and refreshes every window if the result changes.
///
/// # Panics
///
/// Panics if [`crate::init`] has not been called.
pub fn set_density(density: Density, cx: &mut App) {
    update(cx, |state| state.density = density);
}

/// The accent colors the application set with [`set_accent_colors`], or `None` while
/// the theme follows the system accent.
///
/// # Panics
///
/// Panics if [`crate::init`] has not been called.
pub fn accent_colors(cx: &App) -> Option<AccentColors> {
    cx.global::<WinUiTheme>().accent
}

/// Replaces the system accent colors, as redefining `SystemAccentColor` and its shades
/// in a WinUI application's resources does. `None` follows the system again. Contrast
/// themes keep their own colors.
///
/// # Panics
///
/// Panics if [`crate::init`] has not been called.
pub fn set_accent_colors(accent: Option<AccentColors>, cx: &mut App) {
    update(cx, |state| state.accent = accent);
}

/// Re-reads the system appearance, accent colors, and contrast theme. The window
/// root calls this when a window's appearance changes or it is activated.
///
/// # Panics
///
/// Panics if [`crate::init`] has not been called.
pub fn sync_system(window: &Window, cx: &mut App) {
    // GPUI does not follow the Windows animation setting live.
    gpui_base::apply_system_reduce_motion(cx);
    let dark = is_dark(window.appearance());
    update(cx, |state| state.system_dark = dark);
}

fn update(cx: &mut App, change: impl FnOnce(&mut WinUiTheme)) {
    let inputs = read_system_inputs();
    let previous = cx.global::<WinUiTheme>();
    let inputs_of = |state: &WinUiTheme| {
        (
            state.requested,
            state.density,
            state.system_dark,
            state.accent,
        )
    };
    let before = inputs_of(previous);
    let mut state = previous.clone();
    change(&mut state);
    let rebuilt = state.rebuild(inputs);
    if inputs_of(&state) != before || rebuilt {
        cx.set_global(state);
    }
    if rebuilt {
        cx.global_mut::<ScopeState>().resolved.clear();
        project_base_theme(cx);
        crate::root::theme_changed(cx);
    }
}

/// Renders a subtree with its own requested theme or density, as setting
/// `FrameworkElement.RequestedTheme` on an element, or merging
/// `DensityStyles/Compact.xaml` into an element's resources, does in WinUI.
///
/// While the subtree is laid out, prepainted, and painted, [`theme`] returns the
/// scoped theme. A High Contrast theme stays High Contrast. Content of the subtree
/// that GPUI draws later (`gpui::deferred`, which popups use) is laid out with the
/// scoped theme but prepainted and painted with the application's, so read the theme
/// in `render` there. Event handlers also run outside the scope.
pub struct ThemeScope {
    child: AnyElement,
    requested: RequestedTheme,
    density: Option<Density>,
}

impl ThemeScope {
    /// Wraps `child`; it inherits the active theme until an override is set.
    pub fn new(child: impl IntoElement) -> Self {
        Self {
            child: child.into_any_element(),
            requested: RequestedTheme::Default,
            density: None,
        }
    }

    /// `RequestedTheme`; [`RequestedTheme::Default`] inherits the active theme.
    pub fn requested_theme(mut self, requested: RequestedTheme) -> Self {
        self.requested = requested;
        self
    }

    /// The density of the subtree.
    pub fn density(mut self, density: Density) -> Self {
        self.density = Some(density);
        self
    }

    fn scoped<R>(&mut self, cx: &mut App, f: impl FnOnce(&mut AnyElement, &mut App) -> R) -> R {
        let current = theme(cx);
        let variant = match (current.variant(), self.requested) {
            (ThemeVariant::HighContrast, _) | (_, RequestedTheme::Default) => current.variant(),
            (_, RequestedTheme::Light) => ThemeVariant::Light,
            (_, RequestedTheme::Dark) => ThemeVariant::Dark,
        };
        let density = self.density.unwrap_or(current.density());
        if variant == current.variant() && density == current.density() {
            return f(&mut self.child, cx);
        }
        let inputs = *current.inputs();
        let state = cx.global_mut::<ScopeState>();
        let resolved = state
            .resolved
            .iter()
            .find(|theme| theme.variant() == variant && theme.density() == density)
            .cloned();
        let scoped = resolved.unwrap_or_else(|| {
            let theme = Theme::with_options(variant, density, inputs);
            state.resolved.push(theme.clone());
            theme
        });
        let previous = state.active.replace(scoped);
        let result = f(&mut self.child, cx);
        cx.global_mut::<ScopeState>().active = previous;
        result
    }
}

impl Element for ThemeScope {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        // The child's own layout node stands for the scope.
        (
            self.scoped(cx, |child, cx| child.request_layout(window, cx)),
            (),
        )
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        self.scoped(cx, |child, cx| child.prepaint(window, cx));
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        _: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.scoped(cx, |child, cx| child.paint(window, cx));
    }
}
