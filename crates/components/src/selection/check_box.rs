//! WinUI 3 [`CheckBox`] control supporting 2-state and 3-state (`Indeterminate`) selection.

use std::rc::Rc;

use gpui::{
    AccessibleAction, App, ClickEvent, Corners, ElementId, Entity, FocusHandle, IntoElement,
    KeyboardClickEvent, ParentElement as _, RenderOnce, SharedString,
    StatefulInteractiveElement as _, Styled, Window, div, px,
};
use gpui_winui_foundation::{
    CheckboxState, ColorRole, Direction, FocusVisual, InteractionSource, TypeRole,
    current_winui_theme, resolve_color_role, text_style,
};
use gpui_winui_icons::IconName;

use crate::{
    chrome::{
        PointerState, attach_pointer_tracking, control_corners, interaction_state,
        is_keyboard_focus_visible, paint_control_chrome, record_interaction, resolve_focus_handle,
    },
    display::Icon,
};

type CheckChangeHandler = Rc<dyn Fn(CheckboxState, &ClickEvent, &mut Window, &mut App)>;

/// WinUI 3 check box supporting 2-state (`Unchecked`/`Checked`) and 3-state
/// (`Unchecked`/`Checked`/`Indeterminate`) selection with a `20 × 20 epx` Fluent indicator.
#[derive(IntoElement)]
pub struct CheckBox {
    id: ElementId,
    label: Option<SharedString>,
    state: CheckboxState,
    three_state: bool,
    disabled: bool,
    on_change: Option<CheckChangeHandler>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    focus_handle: Option<FocusHandle>,
    interaction_source: Option<Entity<InteractionSource>>,
}

impl CheckBox {
    /// Creates an unchecked [`CheckBox`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            state: CheckboxState::Unchecked,
            three_state: false,
            disabled: false,
            on_change: None,
            accessibility_label: None,
            accessibility_id: None,
            focus_handle: None,
            interaction_source: None,
        }
    }

    /// Sets the visible label displayed beside the checkbox indicator.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets the controlled [`CheckboxState`] (`Unchecked`, `Checked`, or `Indeterminate`).
    pub fn state(mut self, state: CheckboxState) -> Self {
        self.state = state;
        self
    }

    /// Sets the controlled 2-state checked boolean.
    pub fn checked(mut self, checked: bool) -> Self {
        self.state = CheckboxState::from(checked);
        self
    }

    /// Enables WinUI 3 three-state cycling (`Unchecked -> Checked -> Indeterminate -> Unchecked`).
    pub fn three_state(mut self, three_state: bool) -> Self {
        self.three_state = three_state;
        self
    }

    /// Disables pointer and keyboard activation.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Registers a callback invoked with the requested next [`CheckboxState`].
    pub fn on_change(
        mut self,
        handler: impl Fn(CheckboxState, &ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Sets the accessible name exposed to Windows UIA (defaults to the visible label).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` (`author_id`).
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Uses a caller-owned [`FocusHandle`].
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus_handle = Some(focus.clone());
        self
    }

    /// Connects a passive [`InteractionSource`] observer.
    pub fn interaction_source(mut self, source: &Entity<InteractionSource>) -> Self {
        self.interaction_source = Some(source.clone());
        self
    }
}

impl RenderOnce for CheckBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let metrics = theme.layout.metrics();
        let is_rtl = theme.layout.direction == Direction::Rtl;
        let pointer_state = PointerState::use_state(&self.id, window, cx);
        let (hovered, pressed) = PointerState::snapshot(&pointer_state, self.disabled, cx);
        let focus_handle = resolve_focus_handle(&self.id, self.focus_handle.as_ref(), window, cx);
        let focus_visible = is_keyboard_focus_visible(&focus_handle, self.disabled, window);

        record_interaction(
            self.interaction_source.as_ref(),
            &self.id,
            interaction_state(hovered, pressed, focus_visible, self.disabled, false),
            window,
            cx,
        );

        let is_active = self.state != CheckboxState::Unchecked;
        let (box_bg_role, box_border_role, glyph_role) = if is_active {
            if self.disabled {
                (
                    ColorRole::AccentFillDisabled,
                    ColorRole::AccentFillDisabled,
                    ColorRole::TextOnAccentFillDisabled,
                )
            } else if pressed {
                (
                    ColorRole::AccentFillTertiary,
                    ColorRole::AccentFillTertiary,
                    ColorRole::TextOnAccentFillSecondary,
                )
            } else if hovered {
                (
                    ColorRole::AccentFillSecondary,
                    ColorRole::AccentFillSecondary,
                    ColorRole::TextOnAccentFillPrimary,
                )
            } else {
                (
                    ColorRole::AccentFillDefault,
                    ColorRole::AccentFillDefault,
                    ColorRole::TextOnAccentFillPrimary,
                )
            }
        } else if self.disabled {
            (
                ColorRole::ControlAltFillDisabled,
                ColorRole::ControlStrongStrokeDisabled,
                ColorRole::TextFillDisabled,
            )
        } else if pressed {
            (
                ColorRole::ControlAltFillQuarternary,
                ColorRole::ControlStrongStrokeDefault,
                ColorRole::TextFillPrimary,
            )
        } else if hovered {
            (
                ColorRole::ControlAltFillTertiary,
                ColorRole::ControlStrongStrokeDefault,
                ColorRole::TextFillPrimary,
            )
        } else {
            (
                ColorRole::ControlAltFillSecondary,
                ColorRole::ControlStrongStrokeDefault,
                ColorRole::TextFillPrimary,
            )
        };

        let label_color = resolve_color_role(
            if self.disabled {
                ColorRole::TextFillDisabled
            } else {
                ColorRole::TextFillPrimary
            },
            &theme,
        );

        let mut indicator = div()
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .size(px(20.0))
            .rounded(px(4.0))
            .bg(resolve_color_role(box_bg_role, &theme))
            .border_1()
            .border_color(resolve_color_role(box_border_role, &theme));

        match self.state {
            CheckboxState::Checked => {
                indicator = indicator.child(
                    Icon::new(IconName::Checkmark)
                        .size(px(12.0))
                        .color(resolve_color_role(glyph_role, &theme)),
                );
            }
            CheckboxState::Indeterminate => {
                indicator = indicator.child(
                    Icon::new(IconName::IndeterminateDash)
                        .size(px(12.0))
                        .color(resolve_color_role(glyph_role, &theme)),
                );
            }
            CheckboxState::Unchecked => {}
        }

        let focus_visual = focus_visible.then(|| FocusVisual::from_theme(&theme));
        let a11y_label = self.accessibility_label.or_else(|| self.label.clone());
        let current_state = self.state;
        let three_state = self.three_state;

        let mut checkbox = gpui_base::Checkbox::new(self.id)
            .state(self.state.to_base())
            .disabled(self.disabled)
            .track_focus(&focus_handle)
            .relative()
            .flex()
            .items_center()
            .gap(px(8.0))
            .min_h(px(metrics.control_height))
            .px(px(2.0))
            .rounded(px(4.0))
            .cursor(if self.disabled {
                gpui::CursorStyle::Arrow
            } else {
                gpui::CursorStyle::PointingHand
            });

        if is_rtl {
            checkbox = checkbox.flex_row_reverse();
        } else {
            checkbox = checkbox.flex_row();
        }
        if let Some(label) = a11y_label {
            checkbox = checkbox.accessibility_label(label);
        }
        if let Some(a11y_id) = self.accessibility_id {
            checkbox = checkbox.accessibility_id(a11y_id);
        }
        if let Some(on_change) = self.on_change {
            let a11y_change = on_change.clone();
            checkbox = checkbox.on_change(move |base_next, event, window, cx| {
                let next = if three_state {
                    match current_state {
                        CheckboxState::Unchecked => CheckboxState::Checked,
                        CheckboxState::Checked => CheckboxState::Indeterminate,
                        CheckboxState::Indeterminate => CheckboxState::Unchecked,
                    }
                } else {
                    CheckboxState::from_base(base_next)
                };
                on_change(next, event, window, cx);
            });
            if !self.disabled {
                checkbox =
                    checkbox.on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                        let next = if three_state {
                            match current_state {
                                CheckboxState::Unchecked => CheckboxState::Checked,
                                CheckboxState::Checked => CheckboxState::Indeterminate,
                                CheckboxState::Indeterminate => CheckboxState::Unchecked,
                            }
                        } else {
                            match current_state {
                                CheckboxState::Checked => CheckboxState::Unchecked,
                                CheckboxState::Unchecked | CheckboxState::Indeterminate => {
                                    CheckboxState::Checked
                                }
                            }
                        };
                        let ev = ClickEvent::Keyboard(KeyboardClickEvent::default());
                        a11y_change(next, &ev, window, cx);
                        window.refresh();
                    });
            }
        }

        checkbox = attach_pointer_tracking(checkbox, pointer_state, self.disabled);
        checkbox = checkbox.child(indicator);
        if let Some(label) = self.label {
            checkbox = checkbox.child(
                text_style(div(), TypeRole::Body, window, cx)
                    .text_color(label_color)
                    .child(label),
            );
        }
        let corners: Corners<gpui::Pixels> = control_corners();
        checkbox.child(paint_control_chrome(None, corners, focus_visual))
    }
}
