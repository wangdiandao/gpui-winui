//! `AppBarToggleButton`.
//!
//! Port of `DefaultAppBarToggleButtonStyle` in
//! `controls/dev/CommonStyles/AppBarToggleButton_themeresources.xaml`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`); the template is
//! drawn by [`super::app_bar`]. Toggling follows `ToggleButton::OnToggle`:
//! unchecked becomes checked, checked becomes indeterminate when
//! `IsThreeState` is set and unchecked otherwise, and indeterminate becomes
//! unchecked.

use std::rc::Rc;

use gpui::{App, ElementId, FocusHandle, IntoElement, RenderOnce, SharedString, Window};

use super::app_bar::{AppBarIcon, ItemSpec, Presentation, render_item};
use super::app_bar_button::Action;
use crate::common::accelerator::{self, KeyboardAccelerator};

type ChangeHandler = Rc<dyn Fn(Option<bool>, &mut Window, &mut App)>;

/// The `IsChecked` value `ToggleButton::OnToggle` moves to from `current`.
pub fn next_toggle_state(current: Option<bool>, three_state: bool) -> Option<bool> {
    match current {
        Some(true) if three_state => None,
        Some(true) => Some(false),
        Some(false) => Some(true),
        None => Some(false),
    }
}

/// A WinUI `AppBarToggleButton`: an app bar command that is on or off.
#[derive(IntoElement)]
pub struct AppBarToggleButton {
    pub(crate) id: ElementId,
    pub(crate) label: SharedString,
    pub(crate) icon: Option<AppBarIcon>,
    pub(crate) accelerators: Vec<KeyboardAccelerator>,
    accelerator_text: Option<SharedString>,
    pub(crate) disabled: bool,
    checked: Option<bool>,
    three_state: bool,
    on_change: Option<ChangeHandler>,
    accessibility_label: Option<SharedString>,
    compact: bool,
    focus: Option<FocusHandle>,
    pub(crate) presentation: Option<Presentation>,
    pub(crate) on_invoked: Option<Action>,
    pub(crate) register_accelerators: bool,
}

impl AppBarToggleButton {
    /// An unchecked toggle button keyed by `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: SharedString::default(),
            icon: None,
            accelerators: Vec::new(),
            accelerator_text: None,
            disabled: false,
            checked: Some(false),
            three_state: false,
            on_change: None,
            accessibility_label: None,
            compact: false,
            focus: None,
            presentation: None,
            on_invoked: None,
            register_accelerators: true,
        }
    }

    /// `Label`.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// `Icon`.
    pub fn icon(mut self, icon: impl Into<AppBarIcon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// `IsChecked`.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// `IsChecked`, where `None` is the indeterminate state.
    pub fn is_checked(mut self, checked: Option<bool>) -> Self {
        self.checked = checked;
        self
    }

    /// `IsThreeState`.
    pub fn three_state(mut self, three_state: bool) -> Self {
        self.three_state = three_state;
        self
    }

    /// Adds a `KeyboardAccelerator`.
    pub fn keyboard_accelerator(mut self, accelerator: KeyboardAccelerator) -> Self {
        self.accelerators.push(accelerator);
        self
    }

    /// `KeyboardAcceleratorTextOverride`.
    pub fn keyboard_accelerator_text(mut self, text: impl Into<SharedString>) -> Self {
        self.accelerator_text = Some(text.into());
        self
    }

    /// Sets `IsEnabled` to the opposite of `disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// `Click`: called with the requested `IsChecked`.
    pub fn on_change(
        mut self,
        handler: impl Fn(Option<bool>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// `IsCompact`.
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// Sets the accessible name; the label by default.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Uses `focus` as the button's focus handle.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    pub(crate) fn has_icon(&self) -> bool {
        self.icon.is_some()
    }

    pub(crate) fn action(&self) -> Action {
        let on_change = self.on_change.clone();
        let invoked = self.on_invoked.clone();
        let next = next_toggle_state(self.checked, self.three_state);
        Rc::new(move |window, cx| {
            if let Some(on_change) = &on_change {
                on_change(next, window, cx);
            }
            if let Some(invoked) = &invoked {
                invoked(window, cx);
            }
        })
    }
}

impl RenderOnce for AppBarToggleButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let presentation = self.presentation.unwrap_or(if self.compact {
            Presentation::Compact
        } else {
            Presentation::FullSize
        });
        let action = self.action();
        if self.register_accelerators {
            let invoke = action.clone();
            accelerator::register(
                (self.id.clone(), "accelerators"),
                &self.accelerators,
                !self.disabled,
                move |window, cx| invoke(window, cx),
                window,
                cx,
            );
        }
        let accelerator_text = self
            .accelerator_text
            .clone()
            .or_else(|| self.accelerators.first().map(KeyboardAccelerator::text));
        render_item(
            ItemSpec {
                id: self.id,
                label: self.label,
                icon: self.icon,
                accelerator_text: presentation
                    .is_overflow()
                    .then_some(accelerator_text)
                    .flatten(),
                disabled: self.disabled,
                checked: Some(self.checked.unwrap_or(false)),
                indeterminate: self.checked.is_none(),
                flyout: None,
                flyout_chevron: false,
                focus: self.focus,
                tab_stop: true,
                accessibility_label: self.accessibility_label,
                on_click: Some(Rc::new(move |_, window, cx| action(window, cx))),
                presentation,
            },
            window,
            cx,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggling_follows_toggle_button() {
        assert_eq!(next_toggle_state(Some(false), false), Some(true));
        assert_eq!(next_toggle_state(Some(true), false), Some(false));
        assert_eq!(next_toggle_state(Some(true), true), None);
        assert_eq!(next_toggle_state(None, true), Some(false));
    }
}
