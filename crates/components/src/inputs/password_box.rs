use std::rc::Rc;

use gpui::{
    AccessibleAction, App, Corners, ElementId, Entity, FocusHandle, Focusable as _,
    InteractiveElement, IntoElement, KeyDownEvent, KeyUpEvent, MouseButton, ParentElement,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled, TextAlign, Toggled,
    Window, canvas, div, px,
};
use gpui_base::{
    RoleOverride, TestSupportExt as _,
    input::{InputAccessibility, InputBase, InputState},
};
use gpui_winui_foundation::{
    A11yDisabledExt as _, ColorRole, Direction, FocusVisual, MotionSpec, TypeRole, animate,
    current_winui_strings, current_winui_theme, resolve_color_role, text_style,
};
use gpui_winui_icons::IconName;

use crate::{
    chrome::{PointerState, faster_motion_spec, lerp_hsla},
    display::Icon,
    inputs::chrome::{
        animated_input_surface_fill, animated_text_control_border, apply_input_shell_padding,
        apply_logical_row, attach_hover_tracking, derived_child_a11y_id, derived_child_label,
        inline_button_size, input_corner_radius, input_min_height, input_min_width, input_slot_gap,
        text_control_border_overlay, wrap_field_chrome,
    },
};

/// Controls whether and how a [`PasswordBox`] reveals its obscured characters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PasswordRevealMode {
    /// Displays an inline hold-to-peek reveal button (`Eye` / `EyeOff`) that reveals characters
    /// while pressed (pointer-down or Space/Enter/Alt+F8 key-hold) and immediately re-masks on
    /// release, pointer leave, or blur (default).
    #[default]
    Peek,
    /// Always masks characters and hides the reveal button.
    Hidden,
    /// Displays characters unmasked and hides the reveal button.
    Visible,
}

#[derive(Default)]
struct PasswordPeekState {
    revealed: bool,
    pointer_held: bool,
    key_held: bool,
    was_focused: bool,
    synced_label: Option<SharedString>,
    synced_placeholder: Option<SharedString>,
    synced_id: Option<SharedString>,
    synced_disabled: bool,
    synced_a11y_active: bool,
    synced_once: bool,
}

type RevealChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// WinUI 3 masked secret input backed by `gpui_base::input::InputState`.
///
/// Configures `InputAccessibility::with_value_exposed(false)` so password text is never leaked
/// to Windows UI Automation or screen readers, even while temporarily revealed in
/// [`PasswordRevealMode::Peek`].
#[derive(IntoElement)]
pub struct PasswordBox {
    id: ElementId,
    state: Entity<InputState>,
    reveal_mode: PasswordRevealMode,
    revealed: Option<bool>,
    on_reveal_change: Option<RevealChangeHandler>,
    header: Option<SharedString>,
    placeholder: Option<SharedString>,
    description: Option<SharedString>,
    error: Option<SharedString>,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    focus_handle: Option<FocusHandle>,
}

impl PasswordBox {
    /// Creates a [`PasswordBox`] bound to a caller-owned `TextBoxState` (`InputState`).
    pub fn new(id: impl Into<ElementId>, state: &Entity<InputState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            reveal_mode: PasswordRevealMode::Peek,
            revealed: None,
            on_reveal_change: None,
            header: None,
            placeholder: None,
            description: None,
            error: None,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
            focus_handle: None,
        }
    }

    /// Sets the [`PasswordRevealMode`] (`Peek`, `Hidden`, or `Visible`).
    pub fn reveal_mode(mut self, mode: PasswordRevealMode) -> Self {
        self.reveal_mode = mode;
        self
    }

    /// Explicitly controls whether the password is currently revealed in [`PasswordRevealMode::Peek`].
    pub fn revealed(mut self, revealed: bool) -> Self {
        self.revealed = Some(revealed);
        self
    }

    /// Callback invoked when the revealed state changes in [`PasswordRevealMode::Peek`]
    /// (for example on press-and-hold reveal and release/leave/blur hide).
    pub fn on_reveal_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_reveal_change = Some(Rc::new(handler));
        self
    }

    /// Sets the WinUI 3 header label displayed above the password box.
    pub fn header(mut self, header: impl Into<SharedString>) -> Self {
        self.header = Some(header.into());
        self
    }

    /// Sets the placeholder text displayed when empty.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Sets helper description text displayed below the password box.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets validation error text below the password box and applies critical border styling.
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = Some(error.into());
        self
    }

    /// Disables editing and interaction while projecting AccessKit disabled state.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the accessible name exposed to Windows UIA / AccessKit.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` exposed via AccessKit `author_id`.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Associates an external caller-owned [`FocusHandle`] with this password box.
    pub fn track_focus(mut self, handle: &FocusHandle) -> Self {
        self.focus_handle = Some(handle.clone());
        self
    }
}

fn apply_peek_reveal(
    peek_entity: &Entity<PasswordPeekState>,
    input_entity: &Entity<InputState>,
    controlled: bool,
    next_revealed: bool,
    on_reveal_change: &Option<RevealChangeHandler>,
    window: &mut Window,
    cx: &mut App,
) {
    let changed = if controlled {
        let was_revealed = !input_entity.read(cx).presentation().is_masked();
        was_revealed != next_revealed
    } else {
        peek_entity.update(cx, |peek, cx| {
            let changed = peek.revealed != next_revealed;
            peek.revealed = next_revealed;
            if changed {
                cx.notify();
            }
            changed
        })
    };
    if !controlled {
        input_entity.update(cx, |s, cx| {
            if s.presentation().is_masked() != !next_revealed {
                s.set_masked(!next_revealed, window, cx);
            }
        });
    }
    if changed {
        if let Some(cb) = on_reveal_change {
            cb(next_revealed, window, cx);
        }
        window.refresh();
    }
}

impl RenderOnce for PasswordBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let strings = current_winui_strings(window, cx);
        let disabled = self.disabled;
        let is_rtl = theme.layout.direction == Direction::Rtl;
        let explicit_label = self
            .accessibility_label
            .clone()
            .filter(|s| !s.trim().is_empty())
            .or_else(|| self.header.clone().filter(|s| !s.trim().is_empty()));
        let effective_label = explicit_label
            .clone()
            .or_else(|| Some(SharedString::from(strings.password.as_ref().to_owned())));

        let reveal_focus = window
            .use_keyed_state(
                (self.id.clone(), "winui-password-reveal-focus"),
                cx,
                |_, cx| cx.focus_handle().tab_stop(true),
            )
            .read(cx)
            .clone()
            .tab_stop(!disabled);

        let input_focused = self.state.read(cx).focus_handle(cx).is_focused(window) && !disabled;
        let reveal_focused = reveal_focus.is_focused(window) && !disabled;
        let is_focused = input_focused || reveal_focused;

        let peek_state =
            window.use_keyed_state((self.id.clone(), "winui-password-peek"), cx, |_, _| {
                PasswordPeekState::default()
            });

        let (is_revealed, auto_hid) = match self.reveal_mode {
            PasswordRevealMode::Hidden => {
                peek_state.update(cx, |peek, _| {
                    peek.revealed = false;
                    peek.pointer_held = false;
                    peek.key_held = false;
                    peek.was_focused = is_focused;
                });
                (false, false)
            }
            PasswordRevealMode::Visible => {
                peek_state.update(cx, |peek, _| {
                    peek.revealed = false;
                    peek.pointer_held = false;
                    peek.key_held = false;
                    peek.was_focused = is_focused;
                });
                (true, false)
            }
            PasswordRevealMode::Peek => {
                if let Some(controlled) = self.revealed {
                    peek_state.update(cx, |peek, _| {
                        if disabled || (peek.was_focused && !is_focused) {
                            peek.pointer_held = false;
                            peek.key_held = false;
                        }
                        peek.was_focused = is_focused;
                    });
                    (controlled && !disabled, false)
                } else {
                    peek_state.update(cx, |peek, _| {
                        let mut hid = false;
                        // Immediately re-mask when disabled or focus leaves the password box.
                        if disabled || (peek.was_focused && !is_focused) {
                            if peek.revealed {
                                hid = true;
                            }
                            peek.revealed = false;
                            peek.pointer_held = false;
                            peek.key_held = false;
                        }
                        peek.was_focused = is_focused;
                        (peek.revealed, hid)
                    })
                }
            }
        };

        if auto_hid && let Some(ref cb) = self.on_reveal_change {
            cb(false, window, cx);
        }

        let should_mask = !is_revealed;
        let placeholder_sync = self.placeholder.clone();
        let state_placeholder = self.state.read(cx).presentation().placeholder().clone();
        let a11y_placeholder = placeholder_sync
            .clone()
            .or_else(|| (!state_placeholder.is_empty()).then_some(state_placeholder.clone()));
        let a11y_label = effective_label.clone();
        let a11y_id = self.accessibility_id.clone();

        let a11y_active = window.is_a11y_active();
        let a11y_changed = peek_state.update(cx, |peek, _| {
            let changed = !peek.synced_once
                || peek.synced_label != a11y_label
                || peek.synced_placeholder != a11y_placeholder
                || peek.synced_id != a11y_id
                || peek.synced_disabled != disabled
                || peek.synced_a11y_active != a11y_active;
            peek.synced_once = true;
            peek.synced_label = a11y_label.clone();
            peek.synced_placeholder = a11y_placeholder.clone();
            peek.synced_id = a11y_id.clone();
            peek.synced_disabled = disabled;
            peek.synced_a11y_active = a11y_active;
            changed
        });

        self.state.update(cx, |s, cx| {
            s.set_disabled(disabled, cx);
            s.set_text_align(
                if is_rtl {
                    TextAlign::Right
                } else {
                    TextAlign::Left
                },
                cx,
            );
            if s.presentation().is_masked() != should_mask {
                s.set_masked(should_mask, window, cx);
            }
            if let Some(ref ph) = placeholder_sync
                && s.presentation().placeholder() != ph
            {
                s.set_placeholder(ph.clone(), window, cx);
            }
            // CRITICAL: Never expose password value to UIA / AccessKit.
            if disabled {
                s.set_accessibility(InputAccessibility::new(None).with_value_exposed(false));
            } else {
                s.set_accessibility(
                    InputAccessibility::new(Some(Role::PasswordInput))
                        .with_label(a11y_label.clone())
                        .with_placeholder(a11y_placeholder.clone())
                        .with_accessibility_id(a11y_id.clone())
                        .with_value_exposed(false),
                );
            }
            if a11y_changed {
                cx.notify();
            }
        });

        let shell_pointer = PointerState::use_state(&self.id, window, cx);
        let (shell_hovered, _) = PointerState::snapshot(&shell_pointer, disabled, cx);
        let surface_fill = animated_input_surface_fill(
            &self.id,
            &theme,
            shell_hovered,
            is_focused,
            disabled,
            window,
            cx,
        );
        let text_color = resolve_color_role(
            if disabled {
                ColorRole::TextFillDisabled
            } else {
                ColorRole::TextFillPrimary
            },
            &theme,
        );
        let border = animated_text_control_border(
            &self.id,
            &theme,
            is_focused,
            disabled,
            self.error.is_some(),
            window,
            cx,
        );
        let radius = input_corner_radius();
        let min_height = input_min_height(&theme, false);
        let min_width = input_min_width(&theme);
        let slot_gap = input_slot_gap(&theme);

        let show_reveal_button = self.reveal_mode == PasswordRevealMode::Peek;
        let reveal_button = show_reveal_button.then(|| {
            let icon = if is_revealed {
                IconName::EyeOff
            } else {
                IconName::Eye
            };
            let action_text = if is_revealed {
                strings.hide_password.as_ref()
            } else {
                strings.reveal_password.as_ref()
            };
            let reveal_label = derived_child_label(explicit_label.as_ref(), action_text);
            let reveal_a11y_id = derived_child_a11y_id(self.accessibility_id.as_ref(), "reveal");
            let reveal_id: ElementId = (self.id.clone(), "reveal").into();
            let reveal_pointer = PointerState::use_state(&reveal_id, window, cx);
            let (reveal_hovered, reveal_pressed) =
                PointerState::snapshot(&reveal_pointer, disabled, cx);
            let reveal_spec = if disabled {
                MotionSpec::Instant
            } else {
                faster_motion_spec(&theme)
            };
            let reveal_hover_t = animate(
                ElementId::NamedChild(reveal_id.clone().into(), "hover-mix".into()),
                if !disabled && (reveal_hovered || reveal_pressed || is_revealed) {
                    1.0
                } else {
                    0.0
                },
                reveal_spec,
                window,
                cx,
            );
            let reveal_press_t = animate(
                ElementId::NamedChild(reveal_id.clone().into(), "press-mix".into()),
                if !disabled && (reveal_pressed || is_revealed) {
                    1.0
                } else {
                    0.0
                },
                reveal_spec,
                window,
                cx,
            );
            let (reveal_bg, reveal_fg) = if disabled {
                (
                    resolve_color_role(ColorRole::SubtleFillDisabled, &theme),
                    resolve_color_role(ColorRole::TextFillDisabled, &theme),
                )
            } else {
                let rest_bg = resolve_color_role(ColorRole::SubtleFillTransparent, &theme);
                let hover_bg = resolve_color_role(ColorRole::SubtleFillSecondary, &theme);
                let active_bg = resolve_color_role(ColorRole::SubtleFillTertiary, &theme);
                let rest_fg = resolve_color_role(ColorRole::TextFillSecondary, &theme);
                let press_fg = resolve_color_role(ColorRole::TextFillTertiary, &theme);
                (
                    lerp_hsla(
                        lerp_hsla(rest_bg, hover_bg, reveal_hover_t),
                        active_bg,
                        reveal_press_t,
                    ),
                    lerp_hsla(rest_fg, press_fg, reveal_press_t),
                )
            };
            let focus_visible = !disabled && reveal_focused && window.last_input_was_keyboard();
            let focus_visual = FocusVisual::from_theme(&theme);
            let btn_size = inline_button_size(&theme);
            let controlled = self.revealed.is_some();

            let mut btn = div()
                .id(reveal_id)
                .test_support()
                .relative()
                .role(Role::Button)
                .aria_label(reveal_label)
                .aria_toggled(if is_revealed {
                    Toggled::True
                } else {
                    Toggled::False
                })
                .track_focus(&reveal_focus)
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .size(btn_size)
                .rounded(radius)
                .bg(reveal_bg)
                .text_color(reveal_fg)
                .cursor(gpui::CursorStyle::Arrow);

            if let Some(a11y_id) = reveal_a11y_id {
                btn = btn.accessibility_id(a11y_id);
            }

            if !disabled {
                let ptr_down = reveal_pointer.clone();
                let ptr_up = reveal_pointer.clone();
                let ptr_up_out = reveal_pointer.clone();
                let ptr_hover = reveal_pointer;

                let peek_down = peek_state.clone();
                let input_down = self.state.clone();
                let cb_down = self.on_reveal_change.clone();

                let peek_up = peek_state.clone();
                let input_up = self.state.clone();
                let cb_up = self.on_reveal_change.clone();

                let peek_up_out = peek_state.clone();
                let input_up_out = self.state.clone();
                let cb_up_out = self.on_reveal_change.clone();

                let peek_hover = peek_state.clone();
                let input_hover = self.state.clone();
                let cb_hover = self.on_reveal_change.clone();

                let peek_kd = peek_state.clone();
                let input_kd = self.state.clone();
                let cb_kd = self.on_reveal_change.clone();

                let peek_ku = peek_state.clone();
                let input_ku = self.state.clone();
                let cb_ku = self.on_reveal_change.clone();

                let peek_a11y = peek_state.clone();
                let input_a11y = self.state.clone();
                let cb_a11y = self.on_reveal_change.clone();

                btn = btn
                    // WinUI 3 PasswordRevealMode::Peek: press-and-hold pointer reveal.
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        window.prevent_default();
                        cx.stop_propagation();
                        ptr_down.update(cx, |s, _| s.pressed = true);
                        input_down.update(cx, |s, cx| s.focus(window, cx));
                        peek_down.update(cx, |peek, _| {
                            peek.pointer_held = true;
                        });
                        apply_peek_reveal(
                            &peek_down,
                            &input_down,
                            controlled,
                            true,
                            &cb_down,
                            window,
                            cx,
                        );
                    })
                    .on_mouse_up(MouseButton::Left, move |_, window, cx| {
                        cx.stop_propagation();
                        ptr_up.update(cx, |s, _| s.pressed = false);
                        let still_held = peek_up.update(cx, |peek, _| {
                            peek.pointer_held = false;
                            peek.key_held
                        });
                        if !still_held {
                            apply_peek_reveal(
                                &peek_up, &input_up, controlled, false, &cb_up, window, cx,
                            );
                        }
                    })
                    .on_mouse_up_out(MouseButton::Left, move |_, window, cx| {
                        ptr_up_out.update(cx, |s, _| s.pressed = false);
                        let still_held = peek_up_out.update(cx, |peek, _| {
                            peek.pointer_held = false;
                            peek.key_held
                        });
                        if !still_held {
                            apply_peek_reveal(
                                &peek_up_out,
                                &input_up_out,
                                controlled,
                                false,
                                &cb_up_out,
                                window,
                                cx,
                            );
                        }
                    })
                    .on_hover(move |hovered, window, cx| {
                        let ptr_changed = ptr_hover.update(cx, |s, _| {
                            let changed = s.hovered != *hovered || (!*hovered && s.pressed);
                            s.hovered = *hovered;
                            if !*hovered {
                                s.pressed = false;
                            }
                            changed
                        });
                        if !*hovered {
                            let (was_pointer_held, still_key_held) =
                                peek_hover.update(cx, |peek, _| {
                                    let was = peek.pointer_held;
                                    peek.pointer_held = false;
                                    (was, peek.key_held)
                                });
                            if was_pointer_held && !still_key_held {
                                apply_peek_reveal(
                                    &peek_hover,
                                    &input_hover,
                                    controlled,
                                    false,
                                    &cb_hover,
                                    window,
                                    cx,
                                );
                            }
                        }
                        if ptr_changed {
                            window.refresh();
                        }
                    })
                    // Keyboard hold-to-peek when the reveal button has focus (Space / Enter).
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        match event.keystroke.key.as_str() {
                            "space" | "enter" => {
                                cx.stop_propagation();
                                peek_kd.update(cx, |peek, _| {
                                    peek.key_held = true;
                                });
                                apply_peek_reveal(
                                    &peek_kd, &input_kd, controlled, true, &cb_kd, window, cx,
                                );
                            }
                            "escape" => {
                                let was_revealed = peek_kd.read(cx).revealed;
                                if was_revealed {
                                    cx.stop_propagation();
                                    peek_kd.update(cx, |peek, _| {
                                        peek.pointer_held = false;
                                        peek.key_held = false;
                                    });
                                    apply_peek_reveal(
                                        &peek_kd, &input_kd, controlled, false, &cb_kd, window, cx,
                                    );
                                }
                            }
                            _ => {}
                        }
                    })
                    .on_key_up(move |event: &KeyUpEvent, window, cx| {
                        if matches!(event.keystroke.key.as_str(), "space" | "enter") {
                            cx.stop_propagation();
                            let still_held = peek_ku.update(cx, |peek, _| {
                                peek.key_held = false;
                                peek.pointer_held
                            });
                            if !still_held {
                                apply_peek_reveal(
                                    &peek_ku, &input_ku, controlled, false, &cb_ku, window, cx,
                                );
                            }
                        }
                    })
                    // Assistive tech fallback: atomic UIA Click toggles peek (auto-hides on blur).
                    .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                        let next = !if controlled {
                            !input_a11y.read(cx).presentation().is_masked()
                        } else {
                            peek_a11y.read(cx).revealed
                        };
                        apply_peek_reveal(
                            &peek_a11y,
                            &input_a11y,
                            controlled,
                            next,
                            &cb_a11y,
                            window,
                            cx,
                        );
                    });
            }

            if focus_visible {
                btn = btn.child(
                    canvas(
                        |bounds, _, _| bounds,
                        move |bounds, _, window, _| {
                            focus_visual.paint(bounds, Corners::all(radius), window);
                        },
                    )
                    .absolute()
                    .inset_0(),
                );
            }

            btn.child(Icon::new(icon).size(px(12.0)).color(reveal_fg))
                .a11y_disabled(disabled)
                .into_any_element()
        });

        let mut frame = apply_input_shell_padding(
            apply_logical_row(
                InputBase::new(self.id)
                    .focused(is_focused)
                    .disabled(disabled)
                    .relative()
                    .w_full()
                    .min_w(min_width)
                    .min_h(min_height)
                    .rounded(radius)
                    .bg(surface_fill)
                    .text_color(text_color),
                theme.layout.direction,
            ),
            &theme,
            false,
        )
        .items_center()
        .gap(slot_gap);

        if disabled {
            frame = frame.role(Role::PasswordInput);
            if let Some(label) = effective_label {
                frame = frame.accessibility_label(label);
            }
            if let Some(id) = self.accessibility_id {
                frame = frame.accessibility_id(id);
            }
        } else {
            frame = frame
                .role(RoleOverride::Presentational)
                .semantic_owner(self.state.entity_id());
        }

        if let Some(handle) = self.focus_handle
            && self.state.read(cx).focus_handle(cx) != handle
        {
            frame = frame.track_focus(&handle);
        }

        if !disabled {
            let state_focus = self.state.clone();
            frame = attach_hover_tracking(frame, shell_pointer, false).on_mouse_down(
                MouseButton::Left,
                move |_, window, cx| {
                    if !window.default_prevented() {
                        state_focus.update(cx, |s, cx| s.focus(window, cx));
                    }
                },
            );

            // Official Windows/WinUI 3 Alt+F8 hold-to-peek shortcut while editing in Peek mode.
            if self.reveal_mode == PasswordRevealMode::Peek {
                let controlled = self.revealed.is_some();
                let peek_kd = peek_state.clone();
                let input_kd = self.state.clone();
                let cb_kd = self.on_reveal_change.clone();

                let peek_ku = peek_state.clone();
                let input_ku = self.state.clone();
                let cb_ku = self.on_reveal_change.clone();

                frame = frame
                    .capture_key_down(move |event: &KeyDownEvent, window, cx| {
                        if event.keystroke.key == "f8"
                            && event.keystroke.modifiers.alt
                            && !event.keystroke.modifiers.control
                            && !event.keystroke.modifiers.platform
                        {
                            cx.stop_propagation();
                            peek_kd.update(cx, |peek, _| {
                                peek.key_held = true;
                            });
                            apply_peek_reveal(
                                &peek_kd, &input_kd, controlled, true, &cb_kd, window, cx,
                            );
                        }
                    })
                    .on_key_up(move |event: &KeyUpEvent, window, cx| {
                        if matches!(event.keystroke.key.as_str(), "f8" | "alt") {
                            let (was_key_held, still_pointer_held) =
                                peek_ku.update(cx, |peek, _| {
                                    let was = peek.key_held;
                                    peek.key_held = false;
                                    (was, peek.pointer_held)
                                });
                            if was_key_held && !still_pointer_held {
                                apply_peek_reveal(
                                    &peek_ku, &input_ku, controlled, false, &cb_ku, window, cx,
                                );
                            }
                        }
                    });
            }
        }

        let mut editor_wrap = text_style(div().flex_1().min_w_0(), TypeRole::Body, window, cx)
            .text_color(text_color)
            .child(self.state);
        if is_rtl {
            editor_wrap = editor_wrap.text_right();
        }

        frame = frame.child(editor_wrap);
        if let Some(btn) = reveal_button {
            frame = frame.child(btn);
        }
        frame = frame.child(text_control_border_overlay(border, radius));

        wrap_field_chrome(
            self.header,
            self.description,
            self.error,
            disabled,
            &theme,
            frame.into_any_element(),
        )
    }
}
