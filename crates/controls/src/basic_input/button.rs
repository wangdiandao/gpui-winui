//! `Button`.
//!
//! Port of `DefaultButtonStyle`, `AccentButtonStyle`, and `SubtleButtonStyle` in
//! `controls/dev/CommonStyles/Button_themeresources.xaml`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`). The template is a single
//! `ContentPresenter` whose `Background`, `BorderBrush`, and `Foreground` follow
//! `CommonStates`; the background changes through a `BrushTransition` of 0:0:0.083.

use std::time::Duration;

use gpui::{
    App, ClickEvent, ElementId, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window,
};
use gpui_winui_core::{paint::Chrome, text::TextSpec, theme, visual_state::transition_color};
use gpui_winui_theme::{Brush, StyleKey, Thickness, keys, styles};

use crate::common::{
    pointer::{keyboard_focused, pointer_state, retained_focus, track_pointer},
    presenter::{Content, Presenter},
    style::{StateKeys, StyleExt},
};

/// The template's `BrushTransition` duration.
const BACKGROUND_TRANSITION: Duration = Duration::from_millis(83);

/// The built-in button styles.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ButtonStyle {
    /// `DefaultButtonStyle`.
    #[default]
    Standard,
    /// `AccentButtonStyle`.
    Accent,
    /// `SubtleButtonStyle`.
    Subtle,
}

struct StyleKeys {
    style: StyleKey,
    background: StateKeys,
    border: StateKeys,
    foreground: StateKeys,
}

impl ButtonStyle {
    fn keys(self) -> StyleKeys {
        match self {
            Self::Standard => StyleKeys {
                style: styles::DEFAULT_BUTTON_STYLE,
                background: StateKeys {
                    normal: keys::BUTTON_BACKGROUND,
                    pointer_over: keys::BUTTON_BACKGROUND_POINTER_OVER,
                    pressed: keys::BUTTON_BACKGROUND_PRESSED,
                    disabled: keys::BUTTON_BACKGROUND_DISABLED,
                },
                border: StateKeys {
                    normal: keys::BUTTON_BORDER_BRUSH,
                    pointer_over: keys::BUTTON_BORDER_BRUSH_POINTER_OVER,
                    pressed: keys::BUTTON_BORDER_BRUSH_PRESSED,
                    disabled: keys::BUTTON_BORDER_BRUSH_DISABLED,
                },
                foreground: StateKeys {
                    normal: keys::BUTTON_FOREGROUND,
                    pointer_over: keys::BUTTON_FOREGROUND_POINTER_OVER,
                    pressed: keys::BUTTON_FOREGROUND_PRESSED,
                    disabled: keys::BUTTON_FOREGROUND_DISABLED,
                },
            },
            Self::Accent => StyleKeys {
                style: styles::ACCENT_BUTTON_STYLE,
                background: StateKeys {
                    normal: keys::ACCENT_BUTTON_BACKGROUND,
                    pointer_over: keys::ACCENT_BUTTON_BACKGROUND_POINTER_OVER,
                    pressed: keys::ACCENT_BUTTON_BACKGROUND_PRESSED,
                    disabled: keys::ACCENT_BUTTON_BACKGROUND_DISABLED,
                },
                border: StateKeys {
                    normal: keys::ACCENT_BUTTON_BORDER_BRUSH,
                    pointer_over: keys::ACCENT_BUTTON_BORDER_BRUSH_POINTER_OVER,
                    pressed: keys::ACCENT_BUTTON_BORDER_BRUSH_PRESSED,
                    disabled: keys::ACCENT_BUTTON_BORDER_BRUSH_DISABLED,
                },
                foreground: StateKeys {
                    normal: keys::ACCENT_BUTTON_FOREGROUND,
                    pointer_over: keys::ACCENT_BUTTON_FOREGROUND_POINTER_OVER,
                    pressed: keys::ACCENT_BUTTON_FOREGROUND_PRESSED,
                    disabled: keys::ACCENT_BUTTON_FOREGROUND_DISABLED,
                },
            },
            Self::Subtle => StyleKeys {
                style: styles::SUBTLE_BUTTON_STYLE,
                background: StateKeys {
                    normal: keys::SUBTLE_BUTTON_BACKGROUND,
                    pointer_over: keys::SUBTLE_BUTTON_BACKGROUND_POINTER_OVER,
                    pressed: keys::SUBTLE_BUTTON_BACKGROUND_PRESSED,
                    disabled: keys::SUBTLE_BUTTON_BACKGROUND_DISABLED,
                },
                border: StateKeys {
                    normal: keys::SUBTLE_BUTTON_BORDER_BRUSH,
                    pointer_over: keys::SUBTLE_BUTTON_BORDER_BRUSH_POINTER_OVER,
                    pressed: keys::SUBTLE_BUTTON_BORDER_BRUSH_PRESSED,
                    disabled: keys::SUBTLE_BUTTON_BORDER_BRUSH_DISABLED,
                },
                foreground: StateKeys {
                    normal: keys::SUBTLE_BUTTON_FOREGROUND,
                    pointer_over: keys::SUBTLE_BUTTON_FOREGROUND_POINTER_OVER,
                    pressed: keys::SUBTLE_BUTTON_FOREGROUND_PRESSED,
                    disabled: keys::SUBTLE_BUTTON_FOREGROUND_DISABLED,
                },
            },
        }
    }
}

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// A WinUI `Button`.
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    content: Option<Content>,
    style: ButtonStyle,
    disabled: bool,
    padding: Option<Thickness>,
    accessibility_label: Option<SharedString>,
    on_click: Option<ClickHandler>,
    stretch: bool,
    focus: Option<gpui::FocusHandle>,
}

impl Button {
    /// Creates a button.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            content: None,
            style: ButtonStyle::Standard,
            disabled: false,
            padding: None,
            accessibility_label: None,
            on_click: None,
            stretch: false,
            focus: None,
        }
    }

    /// Sets the content: a string or any element.
    pub fn content(mut self, content: impl Into<Content>) -> Self {
        self.content = Some(content.into());
        self
    }

    /// Sets the style.
    pub fn style(mut self, style: ButtonStyle) -> Self {
        self.style = style;
        self
    }

    /// Shorthand for `style(ButtonStyle::Accent)`.
    pub fn accent(self) -> Self {
        self.style(ButtonStyle::Accent)
    }

    /// Shorthand for `style(ButtonStyle::Subtle)`.
    pub fn subtle(self) -> Self {
        self.style(ButtonStyle::Subtle)
    }

    /// Sets `IsEnabled` to the opposite of `disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Overrides `Padding`.
    pub fn padding(mut self, padding: Thickness) -> Self {
        self.padding = Some(padding);
        self
    }

    /// Sets the accessible name (`AutomationProperties.Name`).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// `HorizontalAlignment="Stretch"`: fill the parent's width instead of sizing to content.
    pub fn stretch(mut self, stretch: bool) -> Self {
        self.stretch = stretch;
        self
    }

    /// Uses `focus` as the button's focus handle, so that a container can move focus to it.
    pub fn track_focus(mut self, focus: &gpui::FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    /// Handles `Click`.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let keys = self.style.keys();
        let style = theme.control_style("Button", Some(keys.style));

        let pointer = pointer_state((self.id.clone(), "pointer"), window, cx);
        let focus = match self.focus.clone() {
            Some(focus) => focus,
            None => retained_focus((self.id.clone(), "focus"), window, cx),
        };
        let state = pointer.read(cx).common_state(self.disabled);

        let background = match keys.background.brush(&theme, state) {
            Brush::Solid(target) => Brush::Solid(transition_color(
                (self.id.clone(), "background"),
                target,
                BACKGROUND_TRANSITION,
                window,
                cx,
            )),
            brush => brush,
        };
        let presenter = Presenter {
            chrome: Chrome {
                background,
                background_sizing: style.background_sizing(),
                border_brush: keys.border.brush(&theme, state),
                border_thickness: style.thickness("BorderThickness").unwrap_or_default(),
                corner_radius: style.corner_radius("CornerRadius").unwrap_or_default(),
            },
            padding: self
                .padding
                .or_else(|| style.thickness("Padding"))
                .unwrap_or_default(),
            foreground: keys.foreground.color(&theme, state),
            text: TextSpec::control(&theme),
            focus_visual: keyboard_focused(&focus, window).then(|| {
                style
                    .thickness("FocusVisualMargin")
                    .unwrap_or(Thickness::uniform(-3.0))
            }),
        };

        let mut button = gpui_base::Button::new(self.id.clone())
            .track_focus(&focus)
            .disabled(self.disabled);
        if let Some(label) = self.accessibility_label {
            button = button.accessibility_label(label);
        }
        if let Some(on_click) = self.on_click {
            button = button.on_click(move |event, window, cx| on_click(event, window, cx));
        }
        let button = track_pointer(button, &pointer);
        let button = presenter.apply(button, &theme, window);
        let button = if self.stretch {
            button.flex_1().w_full()
        } else {
            // `HorizontalAlignment="Left"`: size to content.
            button.flex_none()
        };
        button.children(self.content.map(Content::into_any))
    }
}
