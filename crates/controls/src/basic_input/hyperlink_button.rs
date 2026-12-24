//! `HyperlinkButton`.
//!
//! Port of `DefaultHyperlinkButtonStyle` in
//! `controls/dev/CommonStyles/HyperlinkButton_themeresources.xaml`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`): a single
//! `ContentPresenter` with an accent foreground and a subtle background whose
//! `CommonStates` change `Foreground`, `Background`, and `BorderBrush`. Clicking
//! raises `Click` and then opens `NavigateUri`, as `HyperlinkButton::OnClick` does.

use gpui::{
    App, ClickEvent, ElementId, IntoElement, ParentElement, RenderOnce, SharedString,
    StyleRefinement, Styled, Window,
};
use gpui_base::StyledExt as _;
use gpui_winui_theme::{Thickness, keys};

use super::accessible_name;
use crate::common::{
    button_base::{ButtonChrome, ButtonKeys},
    pointer::{handle_enter, track_pointer},
    presenter::Content,
    style::StateKeys,
};

const KEYS: ButtonKeys = ButtonKeys {
    target_type: "HyperlinkButton",
    style: None,
    background: StateKeys {
        normal: keys::HYPERLINK_BUTTON_BACKGROUND,
        pointer_over: keys::HYPERLINK_BUTTON_BACKGROUND_POINTER_OVER,
        pressed: keys::HYPERLINK_BUTTON_BACKGROUND_PRESSED,
        disabled: keys::HYPERLINK_BUTTON_BACKGROUND_DISABLED,
    },
    border: StateKeys {
        normal: keys::HYPERLINK_BUTTON_BORDER_BRUSH,
        pointer_over: keys::HYPERLINK_BUTTON_BORDER_BRUSH_POINTER_OVER,
        pressed: keys::HYPERLINK_BUTTON_BORDER_BRUSH_PRESSED,
        disabled: keys::HYPERLINK_BUTTON_BORDER_BRUSH_DISABLED,
    },
    foreground: StateKeys {
        normal: keys::HYPERLINK_BUTTON_FOREGROUND,
        pointer_over: keys::HYPERLINK_BUTTON_FOREGROUND_POINTER_OVER,
        pressed: keys::HYPERLINK_BUTTON_FOREGROUND_PRESSED,
        disabled: keys::HYPERLINK_BUTTON_FOREGROUND_DISABLED,
    },
    background_sizing: None,
};

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// A WinUI `HyperlinkButton`: a button that looks like a link.
///
/// ```
/// use gpui_winui_controls::basic_input::HyperlinkButton;
///
/// let link = HyperlinkButton::new("docs")
///     .content("WinUI documentation")
///     .navigate_uri("https://learn.microsoft.com/windows/apps/winui/");
/// ```
#[derive(IntoElement)]
pub struct HyperlinkButton {
    id: ElementId,
    content: Option<Content>,
    navigate_uri: Option<SharedString>,
    disabled: bool,
    padding: Option<Thickness>,
    accessibility_label: Option<SharedString>,
    on_click: Option<ClickHandler>,
    style: StyleRefinement,
}

impl HyperlinkButton {
    /// Creates a hyperlink button.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            content: None,
            navigate_uri: None,
            disabled: false,
            padding: None,
            accessibility_label: None,
            on_click: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets the content: a string or any element.
    pub fn content(mut self, content: impl Into<Content>) -> Self {
        self.content = Some(content.into());
        self
    }

    /// Sets `NavigateUri`, opened with the system handler on click.
    pub fn navigate_uri(mut self, uri: impl Into<SharedString>) -> Self {
        self.navigate_uri = Some(uri.into());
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

    /// Handles `Click`.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl Styled for HyperlinkButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for HyperlinkButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let chrome =
            ButtonChrome::resolve(&self.id, &KEYS, self.disabled, self.padding, window, cx);
        let theme = gpui_winui_core::theme(cx).clone();
        let mut button = gpui_base::Button::new(self.id.clone())
            .role(gpui::Role::Link)
            .track_focus(&chrome.focus)
            .disabled(self.disabled);
        if let Some(label) = accessible_name(self.accessibility_label, self.content.as_ref()) {
            button = button.accessibility_label(label);
        }
        let on_click = self.on_click;
        let uri = self.navigate_uri;
        if on_click.is_some() || uri.is_some() {
            button = button.on_click(move |event, window, cx| {
                if let Some(on_click) = &on_click {
                    on_click(event, window, cx);
                }
                if let Some(uri) = &uri {
                    cx.open_url(uri);
                }
            });
        }
        let button = handle_enter(track_pointer(button, &chrome.pointer));
        chrome
            .presenter
            .apply(button, &theme, window)
            .flex_none()
            .refine_style(&self.style)
            .children(self.content.map(Content::into_any))
    }
}
