//! WinUI 3 [`ToggleSwitch`] control with 40×20 pill track, scaling thumb, and On/Off label.

use std::rc::Rc;

use gpui::{
    AccessibleAction, App, ClickEvent, Corners, ElementId, Entity, FocusHandle, IntoElement,
    KeyboardClickEvent, ParentElement as _, RenderOnce, SharedString,
    StatefulInteractiveElement as _, Styled, Window, div, px,
};
use gpui_winui_foundation::{
    ColorRole, Direction, EasingCurve, FocusVisual, InteractionSource, MotionDuration, MotionSpec,
    ThemeMode, TypeRole, animate, current_winui_theme, resolve_color_role, text_style,
};

use crate::chrome::{
    PointerState, attach_pointer_tracking, control_corners, interaction_state,
    is_keyboard_focus_visible, paint_control_chrome, record_interaction, resolve_focus_handle,
};

type SwitchChangeHandler = Rc<dyn Fn(bool, &ClickEvent, &mut Window, &mut App)>;

/// WinUI 3 toggle switch (`40 × 20 epx` pill track, animated scaling thumb, optional header,
/// and On/Off status text).
#[derive(IntoElement)]
pub struct ToggleSwitch {
    id: ElementId,
    header: Option<SharedString>,
    checked: bool,
    on_content: SharedString,
    off_content: SharedString,
    show_content: bool,
    disabled: bool,
    on_change: Option<SwitchChangeHandler>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    focus_handle: Option<FocusHandle>,
    interaction_source: Option<Entity<InteractionSource>>,
}

impl ToggleSwitch {
    /// Creates an off [`ToggleSwitch`] with default `"On"` / `"Off"` status content.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            header: None,
            checked: false,
            on_content: SharedString::from("On"),
            off_content: SharedString::from("Off"),
            show_content: true,
            disabled: false,
            on_change: None,
            accessibility_label: None,
            accessibility_id: None,
            focus_handle: None,
            interaction_source: None,
        }
    }

    /// Sets an optional header rendered above the toggle switch.
    pub fn header(mut self, header: impl Into<SharedString>) -> Self {
        self.header = Some(header.into());
        self
    }

    /// Sets the controlled on/off state.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Customizes the localized text displayed when the switch is on (defaults to `"On"`).
    pub fn on_content(mut self, content: impl Into<SharedString>) -> Self {
        self.on_content = content.into();
        self
    }

    /// Customizes the localized text displayed when the switch is off (defaults to `"Off"`).
    pub fn off_content(mut self, content: impl Into<SharedString>) -> Self {
        self.off_content = content.into();
        self
    }

    /// Controls whether the On/Off label beside the track is shown (defaults to `true`).
    pub fn show_content(mut self, show: bool) -> Self {
        self.show_content = show;
        self
    }

    /// Disables pointer and keyboard activation.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Registers a callback invoked with the requested next `checked` value.
    pub fn on_change(
        mut self,
        handler: impl Fn(bool, &ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Sets the accessible name exposed to Windows UIA (defaults to header or On/Off label).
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

impl RenderOnce for ToggleSwitch {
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

        let motion_spec = MotionSpec::resolve(
            MotionDuration::Fast,
            EasingCurve::FastOutSlowIn,
            theme.motion.reduced_motion,
        );
        let progress = animate(
            (self.id.clone(), "thumb-travel"),
            if self.checked { 1.0 } else { 0.0 },
            motion_spec,
            window,
            cx,
        );

        let (track_bg_role, track_border_role, thumb_role) = if self.checked {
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
                    ColorRole::TextOnAccentFillPrimary,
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
                    if theme.mode() == ThemeMode::HighContrast {
                        ColorRole::ControlStrokeOnAccentDefault
                    } else {
                        ColorRole::AccentFillDefault
                    },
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
                ColorRole::TextFillSecondary,
            )
        } else if hovered {
            (
                ColorRole::ControlAltFillTertiary,
                ColorRole::ControlStrongStrokeDefault,
                ColorRole::TextFillSecondary,
            )
        } else {
            (
                ColorRole::ControlAltFillSecondary,
                ColorRole::ControlStrongStrokeDefault,
                ColorRole::TextFillSecondary,
            )
        };

        // WinUI 3 thumb sizing: 12px rest -> 14px hover -> 17x14 elongated press.
        let (thumb_w, thumb_h) = if self.disabled {
            (12.0_f32, 12.0_f32)
        } else if pressed {
            (17.0_f32, 14.0_f32)
        } else if hovered {
            (14.0_f32, 14.0_f32)
        } else {
            (12.0_f32, 12.0_f32)
        };

        let track_w = 40.0_f32;
        let track_h = 20.0_f32;
        let inset = (track_h - thumb_h) * 0.5;
        let travel = (track_w - thumb_w - inset * 2.0).max(0.0);
        let logical_x = inset + travel * progress;
        let physical_left = if is_rtl {
            track_w - thumb_w - logical_x
        } else {
            logical_x
        };

        let track = div()
            .relative()
            .flex_shrink_0()
            .w(px(track_w))
            .h(px(track_h))
            .rounded_full()
            .bg(resolve_color_role(track_bg_role, &theme))
            .border_1()
            .border_color(resolve_color_role(track_border_role, &theme))
            .child(
                div()
                    .absolute()
                    .top(px((track_h - thumb_h) * 0.5 - 1.0))
                    .left(px(physical_left - 1.0))
                    .w(px(thumb_w))
                    .h(px(thumb_h))
                    .rounded_full()
                    .bg(resolve_color_role(thumb_role, &theme)),
            );

        let text_color = resolve_color_role(
            if self.disabled {
                ColorRole::TextFillDisabled
            } else {
                ColorRole::TextFillPrimary
            },
            &theme,
        );
        let state_text = if self.checked {
            self.on_content.clone()
        } else {
            self.off_content.clone()
        };
        let a11y_label = self
            .accessibility_label
            .or_else(|| self.header.clone())
            .unwrap_or_else(|| state_text.clone());
        let focus_visual = focus_visible.then(|| FocusVisual::from_theme(&theme));

        let mut switch = gpui_base::Switch::new(self.id)
            .checked(self.checked)
            .disabled(self.disabled)
            .track_focus(&focus_handle)
            .accessibility_label(a11y_label)
            .relative()
            .flex()
            .items_center()
            .gap(px(12.0))
            .min_h(px(metrics.control_height))
            .px(px(2.0))
            .rounded(px(4.0))
            .cursor(if self.disabled {
                gpui::CursorStyle::Arrow
            } else {
                gpui::CursorStyle::PointingHand
            });

        if is_rtl {
            switch = switch.flex_row_reverse();
        } else {
            switch = switch.flex_row();
        }
        if let Some(a11y_id) = self.accessibility_id {
            switch = switch.accessibility_id(a11y_id);
        }
        if let Some(on_change) = self.on_change {
            let a11y_change = on_change.clone();
            let next_checked = !self.checked;
            switch = switch.on_change(move |checked, ev, window, cx| {
                on_change(checked, ev, window, cx);
            });
            if !self.disabled {
                switch = switch.on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    let ev = ClickEvent::Keyboard(KeyboardClickEvent::default());
                    a11y_change(next_checked, &ev, window, cx);
                    window.refresh();
                });
            }
        }
        switch = attach_pointer_tracking(switch, pointer_state, self.disabled);
        switch = switch.child(track);
        if self.show_content {
            switch = switch.child(
                text_style(div(), TypeRole::Body, window, cx)
                    .text_color(text_color)
                    .child(state_text),
            );
        }
        let corners: Corners<gpui::Pixels> = control_corners();
        let switch = switch.child(paint_control_chrome(None, corners, focus_visual));

        if let Some(header) = self.header {
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    text_style(div(), TypeRole::Body, window, cx)
                        .text_color(text_color)
                        .child(header),
                )
                .child(switch)
                .into_any_element()
        } else {
            switch.into_any_element()
        }
    }
}
