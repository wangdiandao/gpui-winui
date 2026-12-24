//! `Button`.
//!
//! Port of `DefaultButtonStyle`, `AccentButtonStyle`, and `SubtleButtonStyle` in
//! `controls/dev/CommonStyles/Button_themeresources.xaml`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`). The template is a single
//! `ContentPresenter` whose `Background`, `BorderBrush`, and `Foreground` follow
//! `CommonStates`; the background changes through a `BrushTransition` of 0:0:0.083.

use gpui::{
    App, ClickEvent, ElementId, IntoElement, ParentElement, RenderOnce, SharedString,
    StatefulInteractiveElement, StyleRefinement, Styled, Window,
};
use gpui_base::StyledExt as _;
use gpui_winui_theme::{CornerRadius, Thickness, keys, styles};

use super::accessible_name;
use crate::common::{
    button_base::{ButtonChrome, ButtonKeys},
    pointer::{handle_enter, track_pointer},
    presenter::Content,
    style::StateKeys,
};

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

impl ButtonStyle {
    pub(crate) fn keys(self) -> ButtonKeys {
        match self {
            Self::Standard => ButtonKeys {
                target_type: "Button",
                style: Some(styles::DEFAULT_BUTTON_STYLE),
                background_sizing: None,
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
            Self::Accent => ButtonKeys {
                target_type: "Button",
                style: Some(styles::ACCENT_BUTTON_STYLE),
                background_sizing: None,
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
            Self::Subtle => ButtonKeys {
                target_type: "Button",
                style: Some(styles::SUBTLE_BUTTON_STYLE),
                background_sizing: None,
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

/// A WinUI `Button`: raises an action when clicked, or with Enter or Space.
///
/// Its text content is its accessible name; give a button whose content is an icon an
/// [`accessibility_label`](Self::accessibility_label).
///
/// ```
/// use gpui_winui_controls::basic_input::{Button, ButtonStyle};
///
/// let save = Button::new("save")
///     .content("Save")
///     .style(ButtonStyle::Accent)
///     .on_click(|_, _, _| { /* save */ });
/// ```
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    content: Option<Content>,
    style: ButtonStyle,
    disabled: bool,
    padding: Option<Thickness>,
    corner_radius: Option<CornerRadius>,
    accessibility_label: Option<SharedString>,
    accessibility_description: Option<SharedString>,
    on_click: Option<ClickHandler>,
    stretch: bool,
    focus: Option<gpui::FocusHandle>,
    style_refinement: StyleRefinement,
    tab_index: isize,
    tab_stop: bool,
    position_in_set: Option<(usize, usize)>,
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
            corner_radius: None,
            accessibility_label: None,
            accessibility_description: None,
            on_click: None,
            stretch: false,
            focus: None,
            style_refinement: StyleRefinement::default(),
            tab_index: 0,
            tab_stop: true,
            position_in_set: None,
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

    /// Sets `CornerRadius`, replacing the style's.
    pub fn corner_radius(mut self, radius: CornerRadius) -> Self {
        self.corner_radius = Some(radius);
        self
    }

    /// Sets the accessible name (`AutomationProperties.Name`).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets `HorizontalAlignment="Stretch"`: the button fills its container.
    pub fn stretch(mut self, stretch: bool) -> Self {
        self.stretch = stretch;
        self
    }

    /// Sets the accessible description (`AutomationProperties.FullDescription` or
    /// `HelpText`).
    pub fn accessibility_description(mut self, description: impl Into<SharedString>) -> Self {
        self.accessibility_description = Some(description.into());
        self
    }

    /// Sets `TabIndex`.
    pub fn tab_index(mut self, tab_index: isize) -> Self {
        self.tab_index = tab_index;
        self
    }

    /// Sets `IsTabStop`.
    pub fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.tab_stop = tab_stop;
        self
    }

    /// Sets `AutomationProperties.PositionInSet` and `SizeOfSet`.
    pub fn position_in_set(mut self, position: usize, size: usize) -> Self {
        self.position_in_set = Some((position, size));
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

impl Styled for Button {
    /// Layout overrides such as `Width`, `MaxWidth`, or `HorizontalAlignment="Stretch"`
    /// (`w_full`), applied on top of the template.
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style_refinement
    }
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut chrome = ButtonChrome::resolve_with_focus(
            &self.id,
            &self.style.keys(),
            self.disabled,
            self.padding,
            self.focus.clone(),
            window,
            cx,
        );
        if let Some(radius) = self.corner_radius {
            chrome.presenter.chrome.corner_radius = radius;
        }
        let theme = gpui_winui_core::theme(cx).clone();

        let mut button = gpui_base::Button::new(self.id.clone())
            .track_focus(&chrome.focus)
            .tab_index(self.tab_index)
            .tab_stop(self.tab_stop)
            .disabled(self.disabled);
        if let Some((position, size)) = self.position_in_set {
            button = button.aria_position_in_set(position).aria_size_of_set(size);
        }
        if let Some(label) = accessible_name(self.accessibility_label, self.content.as_ref()) {
            button = button.accessibility_label(label);
        }
        if let Some(description) = self.accessibility_description {
            button = button.aria_description(description);
        }
        if let Some(on_click) = self.on_click {
            button = button.on_click(move |event, window, cx| on_click(event, window, cx));
        }
        let button = handle_enter(track_pointer(button, &chrome.pointer));
        let button = chrome.presenter.apply(button, &theme, window);
        let button = if self.stretch {
            button.flex_1().w_full()
        } else {
            // `HorizontalAlignment="Left"`: size to content.
            button.flex_none()
        };
        button
            .refine_style(&self.style_refinement)
            .children(self.content.map(Content::into_any))
    }
}
