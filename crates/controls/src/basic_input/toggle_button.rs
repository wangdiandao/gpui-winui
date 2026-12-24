//! `ToggleButton`.
//!
//! Port of `DefaultToggleButtonStyle` in
//! `controls/dev/CommonStyles/ToggleButton_themeresources.xaml`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`). The template is
//! `Button`'s `ContentPresenter`; its `CommonStates` group combines the pointer
//! state with the check state (`Checked`, `CheckedPointerOver`, …,
//! `IndeterminateDisabled`), and the checked states set
//! `ToggleButtonCheckedStateBackgroundSizing`.

use gpui::{
    App, ElementId, IntoElement, ParentElement, RenderOnce, SharedString,
    StatefulInteractiveElement, StyleRefinement, Styled, Window,
};
use gpui_base::StyledExt as _;
use gpui_winui_core::paint::BackgroundSizing;
use gpui_winui_theme::Thickness;

use super::accessible_name;
use crate::common::{
    button_base::{ButtonChrome, ButtonKeys},
    pointer::{handle_enter, track_pointer},
    presenter::Content,
    style::StateKeys,
};

/// The `IsChecked` value of a toggle: `true`, `false`, or `null` (indeterminate).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ToggleState {
    /// `IsChecked="False"`.
    #[default]
    Unchecked,
    /// `IsChecked="True"`.
    Checked,
    /// `IsChecked="{x:Null}"`.
    Indeterminate,
}

impl ToggleState {
    /// The state `ToggleButton::OnToggle` moves to: checked → indeterminate (when
    /// `IsThreeState`) or unchecked → … → checked.
    pub fn toggled(self, three_state: bool) -> Self {
        match self {
            Self::Unchecked => Self::Checked,
            Self::Checked if three_state => Self::Indeterminate,
            Self::Checked | Self::Indeterminate => Self::Unchecked,
        }
    }

    /// `IsChecked == true`.
    pub fn is_checked(self) -> bool {
        self == Self::Checked
    }

    /// The accessibility toggle state.
    pub fn toggled_a11y(self) -> gpui::Toggled {
        match self {
            Self::Unchecked => gpui::Toggled::False,
            Self::Checked => gpui::Toggled::True,
            Self::Indeterminate => gpui::Toggled::Mixed,
        }
    }

    /// The template's state-name segment: `Unchecked`, `Checked`, or `Indeterminate`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Unchecked => "Unchecked",
            Self::Checked => "Checked",
            Self::Indeterminate => "Indeterminate",
        }
    }
}

impl From<bool> for ToggleState {
    fn from(checked: bool) -> Self {
        if checked {
            Self::Checked
        } else {
            Self::Unchecked
        }
    }
}

impl From<Option<bool>> for ToggleState {
    fn from(checked: Option<bool>) -> Self {
        checked.map_or(Self::Indeterminate, Self::from)
    }
}

fn keys(state: ToggleState) -> ButtonKeys {
    let suffix = match state {
        ToggleState::Unchecked => "",
        ToggleState::Checked => "Checked",
        ToggleState::Indeterminate => "Indeterminate",
    };
    ButtonKeys {
        target_type: "ToggleButton",
        style: None,
        background: StateKeys::named(&format!("ToggleButtonBackground{suffix}")),
        border: StateKeys::named(&format!("ToggleButtonBorderBrush{suffix}")),
        foreground: StateKeys::named(&format!("ToggleButtonForeground{suffix}")),
        background_sizing: None,
    }
}

type ChangeHandler = Box<dyn Fn(ToggleState, &mut Window, &mut App) + 'static>;

/// A WinUI `ToggleButton`: a button that holds a checked state.
///
/// The button is controlled: pass the current state to [`checked`](Self::checked) and
/// store the state that [`on_change`](Self::on_change) receives.
///
/// ```
/// # use gpui::{App, IntoElement, Window};
/// use gpui_winui_controls::basic_input::{ToggleButton, ToggleState};
///
/// # fn view(bold: bool, set: impl Fn(ToggleState, &mut Window, &mut App) + 'static) -> impl IntoElement {
/// ToggleButton::new("bold").content("Bold").checked(bold).on_change(set)
/// # }
/// ```
#[derive(IntoElement)]
pub struct ToggleButton {
    id: ElementId,
    content: Option<Content>,
    state: ToggleState,
    three_state: bool,
    disabled: bool,
    padding: Option<Thickness>,
    accessibility_label: Option<SharedString>,
    on_change: Option<ChangeHandler>,
    style: StyleRefinement,
}

impl ToggleButton {
    /// Creates a toggle button.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            content: None,
            state: ToggleState::Unchecked,
            three_state: false,
            disabled: false,
            padding: None,
            accessibility_label: None,
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets the content: a string or any element.
    pub fn content(mut self, content: impl Into<Content>) -> Self {
        self.content = Some(content.into());
        self
    }

    /// Sets `IsChecked`.
    pub fn checked(mut self, checked: impl Into<ToggleState>) -> Self {
        self.state = checked.into();
        self
    }

    /// Sets `IsThreeState`.
    pub fn three_state(mut self, three_state: bool) -> Self {
        self.three_state = three_state;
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

    /// Handles a click: receives the requested next `IsChecked` value.
    pub fn on_change(
        mut self,
        handler: impl Fn(ToggleState, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }
}

impl Styled for ToggleButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ToggleButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = gpui_winui_core::theme(cx).clone();
        let mut keys = keys(self.state);
        if self.state == ToggleState::Checked && !self.disabled {
            // `ToggleButtonCheckedStateBackgroundSizing` is `OuterBorderEdge` in every
            // theme dictionary; the importer does not carry `BackgroundSizing` values.
            // Every checked state but `CheckedDisabled` applies it.
            keys.background_sizing = Some(BackgroundSizing::OuterBorderEdge);
        }
        let chrome =
            ButtonChrome::resolve(&self.id, &keys, self.disabled, self.padding, window, cx);

        let next = self.state.toggled(self.three_state);
        // Not `gpui_base::Toggle`, which cannot report the indeterminate state.
        let mut toggle = gpui_base::Button::new(self.id.clone())
            .aria_toggled(self.state.toggled_a11y())
            .track_focus(&chrome.focus)
            .disabled(self.disabled);
        if let Some(label) = accessible_name(self.accessibility_label, self.content.as_ref()) {
            toggle = toggle.accessibility_label(label);
        }
        if let Some(on_change) = self.on_change {
            toggle = toggle.on_click(move |_, window, cx| on_change(next, window, cx));
        }
        let toggle = handle_enter(track_pointer(toggle, &chrome.pointer));
        chrome
            .presenter
            .apply(toggle, &theme, window)
            .flex()
            .items_center()
            .justify_center()
            .flex_none()
            .refine_style(&self.style)
            .children(self.content.map(Content::into_any))
    }
}
