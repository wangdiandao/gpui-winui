//! WinUI 3 [`CheckBox`] control supporting 2-state and 3-state (`Indeterminate`) selection.

use std::rc::Rc;

use gpui::{
    AccessibleAction, App, ClickEvent, Corners, ElementId, Entity, FocusHandle,
    InteractiveElement as _, IntoElement, KeyboardClickEvent, ParentElement as _, RenderOnce,
    SharedString, StatefulInteractiveElement as _, Styled, Window, div, px,
};
use gpui_base::TestSupportExt as _;
use gpui_winui_foundation::{
    CheckboxState, ColorRole, Direction, FocusVisual, InteractionSource, MotionSpec, TypeRole,
    animate, current_winui_theme, resolve_color_role, text_style,
};
use gpui_winui_icons::IconName;

use crate::{
    chrome::{
        PointerState, attach_pointer_tracking, control_corners, control_radius, fast_motion_spec,
        faster_motion_spec, interaction_state, is_keyboard_focus_visible, lerp_hsla,
        paint_control_chrome, record_interaction, resolve_focus_handle,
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
        let fast_spec = if self.disabled {
            MotionSpec::Instant
        } else {
            fast_motion_spec(&theme)
        };
        let faster_spec = if self.disabled {
            MotionSpec::Instant
        } else {
            faster_motion_spec(&theme)
        };

        let active_t = animate(
            ElementId::NamedChild(self.id.clone().into(), "active-fill".into()),
            if is_active { 1.0 } else { 0.0 },
            fast_spec,
            window,
            cx,
        );
        let check_reveal = animate(
            ElementId::NamedChild(self.id.clone().into(), "check-reveal".into()),
            if self.state == CheckboxState::Checked {
                1.0
            } else {
                0.0
            },
            fast_spec,
            window,
            cx,
        );
        let indeterminate_reveal = animate(
            ElementId::NamedChild(self.id.clone().into(), "indeterminate-reveal".into()),
            if self.state == CheckboxState::Indeterminate {
                1.0
            } else {
                0.0
            },
            fast_spec,
            window,
            cx,
        );
        let hover_t = animate(
            ElementId::NamedChild(self.id.clone().into(), "hover-mix".into()),
            if !self.disabled && (hovered || pressed) {
                1.0
            } else {
                0.0
            },
            faster_spec,
            window,
            cx,
        );
        let press_t = animate(
            ElementId::NamedChild(self.id.clone().into(), "press-mix".into()),
            if !self.disabled && pressed { 1.0 } else { 0.0 },
            faster_spec,
            window,
            cx,
        );

        let (box_bg, box_border, glyph_color) = if self.disabled {
            if is_active {
                (
                    resolve_color_role(ColorRole::AccentFillDisabled, &theme),
                    resolve_color_role(ColorRole::ControlStrongStrokeDisabled, &theme),
                    resolve_color_role(ColorRole::TextOnAccentFillDisabled, &theme),
                )
            } else {
                (
                    resolve_color_role(ColorRole::ControlAltFillDisabled, &theme),
                    resolve_color_role(ColorRole::ControlStrongStrokeDisabled, &theme),
                    resolve_color_role(ColorRole::TextFillDisabled, &theme),
                )
            }
        } else {
            let unchecked_bg = lerp_hsla(
                lerp_hsla(
                    resolve_color_role(ColorRole::ControlAltFillSecondary, &theme),
                    resolve_color_role(ColorRole::ControlAltFillTertiary, &theme),
                    hover_t,
                ),
                resolve_color_role(ColorRole::ControlAltFillQuarternary, &theme),
                press_t,
            );
            let unchecked_border = lerp_hsla(
                resolve_color_role(ColorRole::ControlStrongStrokeDefault, &theme),
                resolve_color_role(ColorRole::ControlStrongStrokeDisabled, &theme),
                press_t,
            );

            let checked_bg = lerp_hsla(
                lerp_hsla(
                    resolve_color_role(ColorRole::AccentFillDefault, &theme),
                    resolve_color_role(ColorRole::AccentFillSecondary, &theme),
                    hover_t,
                ),
                resolve_color_role(ColorRole::AccentFillTertiary, &theme),
                press_t,
            );
            let checked_glyph = lerp_hsla(
                resolve_color_role(ColorRole::TextOnAccentFillPrimary, &theme),
                resolve_color_role(ColorRole::TextOnAccentFillSecondary, &theme),
                press_t,
            );

            (
                lerp_hsla(unchecked_bg, checked_bg, active_t),
                lerp_hsla(unchecked_border, checked_bg, active_t),
                checked_glyph,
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

        let box_size = metrics.checkbox_size;
        let glyph_size = (box_size * 0.6).round();
        let radius = control_radius();

        let indicator_id = ElementId::NamedChild(self.id.clone().into(), "indicator".into());
        let mut indicator = div()
            .id(indicator_id)
            .test_support()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .size(px(box_size))
            .rounded(radius)
            .bg(box_bg)
            .border_1()
            .border_color(box_border);

        if check_reveal > 0.01 {
            let reveal_t = check_reveal.clamp(0.0, 1.0);
            let icon = Icon::new(IconName::Checkmark)
                .size(px(glyph_size))
                .color(glyph_color);
            if reveal_t >= 0.999 {
                indicator = indicator.child(icon);
            } else {
                let mut clip = div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .w(px(glyph_size * reveal_t))
                    .overflow_hidden()
                    .opacity(reveal_t);
                if is_rtl {
                    clip = clip
                        .right_0()
                        .child(div().absolute().top_0().right_0().child(icon));
                } else {
                    clip = clip.left_0().child(icon);
                }
                indicator = indicator.child(div().relative().size(px(glyph_size)).child(clip));
            }
        }
        if indeterminate_reveal > 0.01 {
            let reveal_t = indeterminate_reveal.clamp(0.0, 1.0);
            let icon = Icon::new(IconName::IndeterminateDash)
                .size(px(glyph_size))
                .color(glyph_color);
            if reveal_t >= 0.999 {
                indicator = indicator.child(icon);
            } else {
                let clip_w = glyph_size * reveal_t;
                let inset_x = (glyph_size - clip_w) * 0.5;
                indicator = indicator.child(
                    div().relative().size(px(glyph_size)).child(
                        div()
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .left(px(inset_x))
                            .w(px(clip_w))
                            .overflow_hidden()
                            .opacity(reveal_t)
                            .child(div().absolute().top_0().left(px(-inset_x)).child(icon)),
                    ),
                );
            }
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
            .gap(px(metrics.item_spacing))
            .min_h(px(metrics.control_height))
            .px(px(2.0))
            .rounded(radius)
            .cursor(gpui::CursorStyle::Arrow);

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
