//! WinUI 3 [`ToggleSwitch`] control with 40×20 pill track, scaling thumb, and On/Off label.

use std::rc::Rc;

use gpui::{
    AccessibleAction, App, ClickEvent, Corners, DispatchPhase, ElementId, Entity, FocusHandle,
    InteractiveElement as _, IntoElement, KeyboardClickEvent, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, ParentElement as _, RenderOnce, SharedString,
    StatefulInteractiveElement as _, Styled, Window, canvas, div, px,
};
use gpui_base::TestSupportExt as _;
use gpui_winui_foundation::{
    ColorRole, Direction, FocusVisual, InteractionSource, MotionSpec, ThemeMode, TypeRole, animate,
    current_winui_strings, current_winui_theme, resolve_color_role, text_style,
};

use crate::chrome::{
    PointerState, attach_pointer_tracking, control_corners, control_radius, fast_motion_spec,
    faster_motion_spec, interaction_state, is_keyboard_focus_visible, lerp_hsla,
    paint_control_chrome, record_interaction, resolve_focus_handle,
};

type SwitchChangeHandler = Rc<dyn Fn(bool, &ClickEvent, &mut Window, &mut App)>;

const DRAG_THRESHOLD_PX: f32 = 4.0;

#[derive(Clone, Copy, Debug, Default)]
struct ToggleDragState {
    active: bool,
    dragged: bool,
    start_x: f32,
    start_checked: bool,
    drag_progress: f32,
    suppress_next_click: bool,
}

/// WinUI 3 toggle switch (`40 × 20 epx` pill track, animated scaling thumb, optional header,
/// and localized On/Off status text from [`gpui_winui_foundation::WinUiStrings`]).
#[derive(IntoElement)]
pub struct ToggleSwitch {
    id: ElementId,
    header: Option<SharedString>,
    checked: bool,
    on_content: Option<SharedString>,
    off_content: Option<SharedString>,
    show_content: bool,
    disabled: bool,
    on_change: Option<SwitchChangeHandler>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    focus_handle: Option<FocusHandle>,
    interaction_source: Option<Entity<InteractionSource>>,
}

impl ToggleSwitch {
    /// Creates an off [`ToggleSwitch`] using localized On/Off text from `WinUiStrings` by default.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            header: None,
            checked: false,
            on_content: None,
            off_content: None,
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

    /// Customizes the localized text displayed when the switch is on (defaults to `WinUiStrings::toggle_on`).
    pub fn on_content(mut self, content: impl Into<SharedString>) -> Self {
        self.on_content = Some(content.into());
        self
    }

    /// Customizes the localized text displayed when the switch is off (defaults to `WinUiStrings::toggle_off`).
    pub fn off_content(mut self, content: impl Into<SharedString>) -> Self {
        self.off_content = Some(content.into());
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
        let strings = current_winui_strings(window, cx);
        let metrics = theme.layout.metrics();
        let is_rtl = theme.layout.direction == Direction::Rtl;
        let pointer_state = PointerState::use_state(&self.id, window, cx);
        let (hovered, pressed) = PointerState::snapshot(&pointer_state, self.disabled, cx);
        let drag_state =
            window.use_keyed_state((self.id.clone(), "winui-toggle-drag"), cx, |_, _| {
                ToggleDragState::default()
            });
        if self.disabled {
            let cur = *drag_state.read(cx);
            if cur.active || cur.dragged || cur.suppress_next_click {
                drag_state.update(cx, |s, _| *s = ToggleDragState::default());
            }
        }
        let drag_snapshot = *drag_state.read(cx);
        let effective_pressed = pressed || (!self.disabled && drag_snapshot.active);
        let focus_handle = resolve_focus_handle(&self.id, self.focus_handle.as_ref(), window, cx);
        let focus_visible = is_keyboard_focus_visible(&focus_handle, self.disabled, window);

        record_interaction(
            self.interaction_source.as_ref(),
            &self.id,
            interaction_state(
                hovered,
                effective_pressed,
                focus_visible,
                self.disabled,
                drag_snapshot.dragged,
            ),
            window,
            cx,
        );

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

        let animated_progress = animate(
            (self.id.clone(), "thumb-travel"),
            if self.checked { 1.0 } else { 0.0 },
            fast_spec,
            window,
            cx,
        );
        let progress = if !self.disabled && drag_snapshot.dragged {
            drag_snapshot.drag_progress
        } else {
            animated_progress
        };
        let hover_t = animate(
            ElementId::NamedChild(self.id.clone().into(), "hover-mix".into()),
            if !self.disabled && (hovered || effective_pressed) {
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
            if !self.disabled && effective_pressed {
                1.0
            } else {
                0.0
            },
            faster_spec,
            window,
            cx,
        );

        let (track_bg, track_border, thumb_color) = if self.disabled {
            if self.checked {
                (
                    resolve_color_role(ColorRole::AccentFillDisabled, &theme),
                    resolve_color_role(ColorRole::AccentFillDisabled, &theme),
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
            let off_bg = lerp_hsla(
                lerp_hsla(
                    resolve_color_role(ColorRole::ControlAltFillSecondary, &theme),
                    resolve_color_role(ColorRole::ControlAltFillTertiary, &theme),
                    hover_t,
                ),
                resolve_color_role(ColorRole::ControlAltFillQuarternary, &theme),
                press_t,
            );
            let off_border = resolve_color_role(ColorRole::ControlStrongStrokeDefault, &theme);
            let off_thumb = resolve_color_role(ColorRole::TextFillSecondary, &theme);

            let on_bg = lerp_hsla(
                lerp_hsla(
                    resolve_color_role(ColorRole::AccentFillDefault, &theme),
                    resolve_color_role(ColorRole::AccentFillSecondary, &theme),
                    hover_t,
                ),
                resolve_color_role(ColorRole::AccentFillTertiary, &theme),
                press_t,
            );
            let on_border = if theme.mode() == ThemeMode::HighContrast {
                resolve_color_role(ColorRole::ControlStrokeOnAccentDefault, &theme)
            } else {
                on_bg
            };
            let on_thumb = resolve_color_role(ColorRole::TextOnAccentFillPrimary, &theme);

            (
                lerp_hsla(off_bg, on_bg, progress),
                lerp_hsla(off_border, on_border, progress),
                lerp_hsla(off_thumb, on_thumb, progress),
            )
        };

        // WinUI 3 thumb morph: 12 epx rest -> 14 epx hover -> 17×14 elongated pressed pill,
        // scaled proportionally under Compact density and animated over 167 ms.
        let track_w = metrics.toggle_width;
        let track_h = metrics.toggle_height;
        let scale = track_h / 20.0;
        let (target_thumb_w, target_thumb_h) = if self.disabled {
            (12.0 * scale, 12.0 * scale)
        } else if effective_pressed {
            (17.0 * scale, 14.0 * scale)
        } else if hovered {
            (14.0 * scale, 14.0 * scale)
        } else {
            (12.0 * scale, 12.0 * scale)
        };
        let thumb_w = animate(
            ElementId::NamedChild(self.id.clone().into(), "thumb-width".into()),
            target_thumb_w,
            fast_spec,
            window,
            cx,
        );
        let thumb_h = animate(
            ElementId::NamedChild(self.id.clone().into(), "thumb-height".into()),
            target_thumb_h,
            fast_spec,
            window,
            cx,
        );

        let inset = (track_h - thumb_h) * 0.5;
        let travel = (track_w - thumb_w - inset * 2.0).max(0.0);
        let logical_x = inset + travel * progress;
        let physical_left = if is_rtl {
            track_w - thumb_w - logical_x
        } else {
            logical_x
        };

        let track_id = ElementId::NamedChild(self.id.clone().into(), "track".into());
        let thumb_id = ElementId::NamedChild(self.id.clone().into(), "thumb".into());
        let track = div()
            .id(track_id)
            .test_support()
            .relative()
            .flex_shrink_0()
            .w(px(track_w))
            .h(px(track_h))
            .rounded_full()
            .bg(track_bg)
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded_full()
                    .border_1()
                    .border_color(track_border),
            )
            .child(
                div()
                    .id(thumb_id)
                    .test_support()
                    .absolute()
                    .top(px((track_h - thumb_h) * 0.5))
                    .left(px(physical_left))
                    .w(px(thumb_w))
                    .h(px(thumb_h))
                    .rounded_full()
                    .bg(thumb_color),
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
            self.on_content
                .unwrap_or_else(|| SharedString::from(strings.toggle_on.as_ref().to_owned()))
        } else {
            self.off_content
                .unwrap_or_else(|| SharedString::from(strings.toggle_off.as_ref().to_owned()))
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
            .rounded(control_radius())
            .cursor(gpui::CursorStyle::Arrow);

        if is_rtl {
            switch = switch.flex_row_reverse();
        } else {
            switch = switch.flex_row();
        }
        if let Some(a11y_id) = self.accessibility_id {
            switch = switch.accessibility_id(a11y_id);
        }
        let drag_on_change = self.on_change.clone();
        if let Some(on_change) = self.on_change {
            let a11y_change = on_change.clone();
            let click_drag_state = drag_state.clone();
            let next_checked = !self.checked;
            switch = switch.on_change(move |checked, ev, window, cx| {
                let suppressed = click_drag_state
                    .update(cx, |s, _| std::mem::take(&mut s.suppress_next_click));
                if !suppressed {
                    on_change(checked, ev, window, cx);
                }
            });
            if !self.disabled {
                switch = switch.on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    let ev = ClickEvent::Keyboard(KeyboardClickEvent::default());
                    a11y_change(next_checked, &ev, window, cx);
                    window.refresh();
                });
            }
        }
        switch = attach_pointer_tracking(switch, pointer_state.clone(), self.disabled);
        if !self.disabled {
            let down_drag = drag_state.clone();
            let start_checked = self.checked;
            switch = switch.on_mouse_down(
                MouseButton::Left,
                move |event: &MouseDownEvent, _window, cx| {
                    down_drag.update(cx, |s, _| {
                        s.active = true;
                        s.dragged = false;
                        s.start_x = f32::from(event.position.x);
                        s.start_checked = start_checked;
                        s.drag_progress = if start_checked { 1.0 } else { 0.0 };
                        s.suppress_next_click = false;
                    });
                },
            );
        }
        if !self.disabled && drag_snapshot.active {
            let move_drag = drag_state.clone();
            let up_drag = drag_state;
            let up_pointer = pointer_state;
            let drag_travel = travel.max(1.0);
            let drag_listener = canvas(
                |bounds, _, _| bounds,
                move |_bounds, _, window, _cx| {
                    let move_drag = move_drag.clone();
                    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                        if phase != DispatchPhase::Bubble {
                            return;
                        }
                        let changed = move_drag.update(cx, |s, _| {
                            if !s.active {
                                return false;
                            }
                            let raw_dx = f32::from(event.position.x) - s.start_x;
                            let logical_dx = if is_rtl { -raw_dx } else { raw_dx };
                            if !s.dragged && logical_dx.abs() >= DRAG_THRESHOLD_PX {
                                s.dragged = true;
                            }
                            if s.dragged {
                                let base = if s.start_checked { 1.0 } else { 0.0 };
                                let next = (base + logical_dx / drag_travel).clamp(0.0, 1.0);
                                let diff = (next - s.drag_progress).abs() > 1e-4;
                                s.drag_progress = next;
                                diff || true
                            } else {
                                false
                            }
                        });
                        if changed {
                            window.refresh();
                        }
                    });
                    let up_drag = up_drag.clone();
                    let up_pointer = up_pointer.clone();
                    let drag_on_change = drag_on_change.clone();
                    window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                        if phase != DispatchPhase::Capture || event.button != MouseButton::Left {
                            return;
                        }
                        let completed = up_drag.update(cx, |s, _| {
                            if !s.active {
                                return None;
                            }
                            let was_dragged = s.dragged;
                            let final_progress = s.drag_progress;
                            let start_checked = s.start_checked;
                            s.active = false;
                            s.dragged = false;
                            if was_dragged {
                                s.suppress_next_click = true;
                            }
                            Some((was_dragged, final_progress >= 0.5, start_checked))
                        });
                        if let Some((was_dragged, next_checked, start_checked)) = completed {
                            up_pointer.update(cx, |p, _| p.pressed = false);
                            if was_dragged
                                && next_checked != start_checked
                                && let Some(on_change) = &drag_on_change
                            {
                                let ev = ClickEvent::Keyboard(KeyboardClickEvent::default());
                                on_change(next_checked, &ev, window, cx);
                            }
                            window.refresh();
                        }
                    });
                },
            )
            .absolute()
            .inset_0();
            switch = switch.child(drag_listener);
        }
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
