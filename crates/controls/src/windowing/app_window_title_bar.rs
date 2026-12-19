//! `AppWindowTitleBar`.
//!
//! WinUI's `Microsoft.UI.Windowing.AppWindowTitleBar` customizes the system title
//! bar of a window: its colors, its theme (`PreferredTheme`), and, when the
//! content extends into the title bar, the height of the caption buttons
//! (`PreferredHeightOption`). GPUI windows opened with
//! `TitlebarOptions { appears_transparent: true, .. }` draw their title bar, so
//! this element draws the system title bar with the [`TitleBar`] layout: the icon
//! and title, then the caption buttons. With `ExtendsContentIntoTitleBar` only the
//! caption buttons are drawn, at the preferred height, and the application places
//! the bar over its content.

use gpui::{
    AnyElement, App, ElementId, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, WindowAppearance, div,
};
use gpui_winui_theme::{Color, Theme, ThemeVariant, keys};

use super::title_bar::{CaptionButtonColors, SystemCaption, TitleBar};

/// `TitleBarHeightOption`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TitleBarHeightOption {
    /// `Standard`: the compact title bar height.
    #[default]
    Standard,
    /// `Tall`: the expanded title bar height.
    Tall,
    /// `Collapsed`: no caption buttons.
    Collapsed,
}

impl TitleBarHeightOption {
    /// Every option, in declaration order.
    pub const ALL: [Self; 3] = [Self::Standard, Self::Tall, Self::Collapsed];

    /// The enum member name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Standard => "Standard",
            Self::Tall => "Tall",
            Self::Collapsed => "Collapsed",
        }
    }
}

/// `TitleBarTheme`: the theme of the system title bar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TitleBarTheme {
    /// `Legacy`: the light title bar of classic Win32 windows.
    #[default]
    Legacy,
    /// `UseDefaultAppMode`: follows the system's default app mode.
    UseDefaultAppMode,
    /// `Light`.
    Light,
    /// `Dark`.
    Dark,
}

impl TitleBarTheme {
    /// Every theme, in declaration order.
    pub const ALL: [Self; 4] = [
        Self::Legacy,
        Self::UseDefaultAppMode,
        Self::Light,
        Self::Dark,
    ];

    /// The enum member name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Legacy => "Legacy",
            Self::UseDefaultAppMode => "UseDefaultAppMode",
            Self::Light => "Light",
            Self::Dark => "Dark",
        }
    }

    fn variant(self, window: &Window) -> ThemeVariant {
        match self {
            Self::Legacy | Self::Light => ThemeVariant::Light,
            Self::Dark => ThemeVariant::Dark,
            Self::UseDefaultAppMode => match window.appearance() {
                WindowAppearance::Dark | WindowAppearance::VibrantDark => ThemeVariant::Dark,
                WindowAppearance::Light | WindowAppearance::VibrantLight => ThemeVariant::Light,
            },
        }
    }
}

/// The color properties of `AppWindowTitleBar`. `None` keeps the system color.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TitleBarColors {
    /// `BackgroundColor`.
    pub background: Option<Color>,
    /// `ForegroundColor`.
    pub foreground: Option<Color>,
    /// `InactiveBackgroundColor`.
    pub inactive_background: Option<Color>,
    /// `InactiveForegroundColor`.
    pub inactive_foreground: Option<Color>,
    /// `ButtonBackgroundColor`.
    pub button_background: Option<Color>,
    /// `ButtonForegroundColor`.
    pub button_foreground: Option<Color>,
    /// `ButtonHoverBackgroundColor`.
    pub button_hover_background: Option<Color>,
    /// `ButtonHoverForegroundColor`.
    pub button_hover_foreground: Option<Color>,
    /// `ButtonPressedBackgroundColor`.
    pub button_pressed_background: Option<Color>,
    /// `ButtonPressedForegroundColor`.
    pub button_pressed_foreground: Option<Color>,
    /// `ButtonInactiveBackgroundColor`.
    pub button_inactive_background: Option<Color>,
    /// `ButtonInactiveForegroundColor`.
    pub button_inactive_foreground: Option<Color>,
}

/// The system title bar of a window, customized like `AppWindow.TitleBar`.
#[derive(IntoElement)]
pub struct AppWindowTitleBar {
    id: ElementId,
    title: SharedString,
    icon: Option<AnyElement>,
    extends_content: bool,
    height_option: TitleBarHeightOption,
    theme: TitleBarTheme,
    colors: TitleBarColors,
}

impl AppWindowTitleBar {
    /// The title bar of a window titled `title`.
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            icon: None,
            extends_content: false,
            height_option: TitleBarHeightOption::Standard,
            theme: TitleBarTheme::Legacy,
            colors: TitleBarColors::default(),
        }
    }

    /// The window icon (`AppWindow.SetIcon`).
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// `ExtendsContentIntoTitleBar`.
    pub fn extends_content_into_title_bar(mut self, extends: bool) -> Self {
        self.extends_content = extends;
        self
    }

    /// `PreferredHeightOption` (used while the content extends into the title bar).
    pub fn preferred_height_option(mut self, option: TitleBarHeightOption) -> Self {
        self.height_option = option;
        self
    }

    /// `PreferredTheme`.
    pub fn preferred_theme(mut self, theme: TitleBarTheme) -> Self {
        self.theme = theme;
        self
    }

    /// The color properties.
    pub fn colors(mut self, colors: TitleBarColors) -> Self {
        self.colors = colors;
        self
    }
}

impl RenderOnce for AppWindowTitleBar {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let theme = Theme::new(self.theme.variant(window));
        let option = if self.extends_content {
            self.height_option
        } else {
            TitleBarHeightOption::Standard
        };
        let height = match option {
            TitleBarHeightOption::Collapsed => return div().into_any_element(),
            TitleBarHeightOption::Standard => theme.double(keys::TITLE_BAR_COMPACT_HEIGHT),
            TitleBarHeightOption::Tall => theme.double(keys::TITLE_BAR_EXPANDED_HEIGHT),
        } as f32;
        let colors = self.colors;
        let caption = SystemCaption {
            theme,
            height,
            background: (colors.background, colors.inactive_background),
            foreground: (colors.foreground, colors.inactive_foreground),
            buttons: CaptionButtonColors {
                background: colors.button_background,
                foreground: colors.button_foreground,
                hover_background: colors.button_hover_background,
                hover_foreground: colors.button_hover_foreground,
                pressed_background: colors.button_pressed_background,
                pressed_foreground: colors.button_pressed_foreground,
                inactive_background: colors.button_inactive_background,
                inactive_foreground: colors.button_inactive_foreground,
            },
        };
        let mut bar = TitleBar::new(self.id).system_caption(caption);
        if !self.extends_content {
            bar = bar.title(self.title);
            if let Some(icon) = self.icon {
                bar = bar.icon(icon);
            }
        }
        div().w_full().child(bar).into_any_element()
    }
}
