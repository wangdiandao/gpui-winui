//! `DropDownButton`.
//!
//! Port of `DefaultDropDownButtonStyle` in
//! `controls/dev/DropDownButton/DropDownButton.xaml` and the behavior in
//! `controls/dev/DropDownButton/DropDownButton.cpp` (microsoft-ui-xaml
//! `winui3/release/2.5.4-experimental`). The template is a `Grid` with the
//! `Button` brushes, a `BrushTransition` of 0:0:0.083 on its background, the
//! content, and a chevron (`AnimatedIcon` 12×12, `Margin="8,0,0,0"`, whose
//! fallback is the `&#xE96E;` glyph at `FontSize="8"`) colored by
//! `DropDownButtonForegroundSecondary*`. Clicking the button calls
//! `Flyout.ShowAt(button)`; the flyout keeps its own `Placement`.

use std::time::Duration;

use gpui::{
    App, ClickEvent, ElementId, IntoElement, ParentElement, RenderOnce, SharedString,
    StatefulInteractiveElement, Styled, Window, px,
};
use gpui_winui_core::{
    paint::{Chrome, hsla},
    text::TextSpec,
    theme,
    visual_state::transition_color,
};
use gpui_winui_theme::{Brush, Thickness, keys, styles};

use super::accessible_name;
use crate::{
    common::{
        animated_visual::{icon, state_name},
        animated_visuals::CHEVRON_DOWN_SMALL,
        overlay::FlyoutHandle,
        pointer::{
            flyout_actions, handle_enter, keyboard_focused, pointer_state, retained_focus,
            track_pointer,
        },
        presenter::{Content, Presenter},
        style::{StateKeys, StyleExt},
    },
    dialogs_flyouts::ButtonFlyout,
};

/// The template's `BrushTransition` duration.
const BACKGROUND_TRANSITION: Duration = Duration::from_millis(83);
/// `ChevronIcon` `Width`/`Height`.
const CHEVRON_SIZE: f32 = 12.0;
/// `ChevronIcon` `Margin="8,0,0,0"`.
const CHEVRON_MARGIN: f32 = 8.0;

const BACKGROUND: StateKeys = StateKeys {
    normal: keys::BUTTON_BACKGROUND,
    pointer_over: keys::BUTTON_BACKGROUND_POINTER_OVER,
    pressed: keys::BUTTON_BACKGROUND_PRESSED,
    disabled: keys::BUTTON_BACKGROUND_DISABLED,
};
const BORDER: StateKeys = StateKeys {
    normal: keys::BUTTON_BORDER_BRUSH,
    pointer_over: keys::BUTTON_BORDER_BRUSH_POINTER_OVER,
    pressed: keys::BUTTON_BORDER_BRUSH_PRESSED,
    disabled: keys::BUTTON_BORDER_BRUSH_DISABLED,
};
const FOREGROUND: StateKeys = StateKeys {
    normal: keys::BUTTON_FOREGROUND,
    pointer_over: keys::BUTTON_FOREGROUND_POINTER_OVER,
    pressed: keys::BUTTON_FOREGROUND_PRESSED,
    disabled: keys::BUTTON_FOREGROUND_DISABLED,
};
const CHEVRON: StateKeys = StateKeys {
    normal: keys::DROP_DOWN_BUTTON_FOREGROUND_SECONDARY,
    pointer_over: keys::DROP_DOWN_BUTTON_FOREGROUND_SECONDARY_POINTER_OVER,
    pressed: keys::DROP_DOWN_BUTTON_FOREGROUND_SECONDARY_PRESSED,
    disabled: keys::BUTTON_FOREGROUND_DISABLED,
};

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// A WinUI `DropDownButton`: a button with a chevron that opens its flyout.
///
/// ```
/// use gpui_winui_controls::{
///     basic_input::DropDownButton,
///     dialogs_flyouts::{MenuFlyout, MenuFlyoutItem},
/// };
///
/// let button = DropDownButton::new("email").content("Email").flyout(
///     MenuFlyout::new("email-menu")
///         .item(MenuFlyoutItem::new("Send"))
///         .item(MenuFlyoutItem::new("Reply")),
/// );
/// ```
#[derive(IntoElement)]
pub struct DropDownButton {
    id: ElementId,
    content: Option<Content>,
    flyout: Option<ButtonFlyout>,
    disabled: bool,
    padding: Option<Thickness>,
    accessibility_label: Option<SharedString>,
    on_click: Option<ClickHandler>,
}

impl DropDownButton {
    /// Creates a drop-down button.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            content: None,
            flyout: None,
            disabled: false,
            padding: None,
            accessibility_label: None,
            on_click: None,
        }
    }

    /// Sets the content: a string or any element.
    pub fn content(mut self, content: impl Into<Content>) -> Self {
        self.content = Some(content.into());
        self
    }

    /// `Flyout`: a `Flyout` or a `MenuFlyout`.
    pub fn flyout(mut self, flyout: impl Into<ButtonFlyout>) -> Self {
        self.flyout = Some(flyout.into());
        self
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

    /// Handles `Click`, raised before the flyout opens.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

struct Parts {
    id: ElementId,
    content: Option<Content>,
    disabled: bool,
    padding: Option<Thickness>,
    accessibility_label: Option<SharedString>,
    on_click: Option<ClickHandler>,
}

fn render_button(
    parts: Parts,
    handle: Option<&FlyoutHandle>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = theme(cx).clone();
    let style = theme.control_style(
        "DropDownButton",
        Some(styles::DEFAULT_DROP_DOWN_BUTTON_STYLE),
    );
    let pointer = pointer_state((parts.id.clone(), "pointer"), window, cx);
    let focus = retained_focus((parts.id.clone(), "focus"), window, cx);
    let state = pointer.read(cx).common_state(parts.disabled);
    let open = handle.is_some_and(|handle| handle.is_open(cx));

    let background = match BACKGROUND.brush(&theme, state) {
        Brush::Solid(target) => Brush::Solid(transition_color(
            (parts.id.clone(), "background"),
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
            border_brush: BORDER.brush(&theme, state),
            border_thickness: style.thickness("BorderThickness").unwrap_or_default(),
            corner_radius: style.corner_radius("CornerRadius").unwrap_or_default(),
        },
        padding: parts
            .padding
            .or_else(|| style.thickness("Padding"))
            .unwrap_or_default(),
        foreground: FOREGROUND.color(&theme, state),
        text: TextSpec::control(&theme),
        focus_visual: keyboard_focused(&focus, window).then(|| {
            style
                .thickness("FocusVisualMargin")
                .unwrap_or(Thickness::uniform(-3.0))
        }),
    };

    let chevron = icon(
        (parts.id.clone(), "chevron"),
        &CHEVRON_DOWN_SMALL,
        state_name(state),
        CHEVRON_SIZE,
        window,
        cx,
    )
    .ml(px(CHEVRON_MARGIN))
    .text_color(hsla(CHEVRON.color(&theme, state)));

    let mut button = gpui_base::Button::new(parts.id.clone())
        .track_focus(&focus)
        .disabled(parts.disabled)
        .aria_expanded(open);
    if let Some(label) = accessible_name(parts.accessibility_label, parts.content.as_ref()) {
        button = button.accessibility_label(label);
    }
    if let Some(handle) = handle.filter(|_| !parts.disabled) {
        button = flyout_actions(button, handle.clone());
    }
    let on_click = parts.on_click;
    let show = handle.cloned();
    button = button.on_click(move |event, window, cx| {
        if let Some(on_click) = &on_click {
            on_click(event, window, cx);
        }
        if let Some(handle) = &show {
            handle.show(window, cx);
        }
    });
    let button = handle_enter(track_pointer(button, &pointer));
    presenter
        .apply(button, &theme, window)
        // `HorizontalAlignment="Left"`: size to content.
        .flex_none()
        .children(parts.content.map(Content::into_any))
        .child(chevron)
}

impl RenderOnce for DropDownButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let parts = Parts {
            id: self.id,
            content: self.content,
            disabled: self.disabled,
            padding: self.padding,
            accessibility_label: self.accessibility_label,
            on_click: self.on_click,
        };
        match self.flyout {
            Some(flyout) => flyout
                .attach(move |handle, window, cx| render_button(parts, Some(handle), window, cx)),
            None => render_button(parts, None, window, cx).into_any_element(),
        }
    }
}
