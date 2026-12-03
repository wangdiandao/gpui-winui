use std::rc::Rc;

use gpui::{
    App, ElementId, Entity, FocusHandle, Focusable as _, InteractiveElement, IntoElement,
    MouseButton, ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled, Window, div, px,
};
use gpui_base::{
    LogicalStyledExt as _, RoleOverride,
    input::{InputAccessibility, InputBase, InputState},
};
use gpui_winui_foundation::{
    ColorRole, TypeRole, current_winui_strings, current_winui_theme, resolve_color_role, text_style,
};
use gpui_winui_icons::IconName;

use crate::inputs::chrome::{
    derived_child_a11y_id, derived_child_label, inline_icon_button, input_surface_fills,
    text_control_border, text_control_border_overlay, wrap_field_chrome,
};

/// Controls whether and how a [`PasswordBox`] reveals its obscured characters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PasswordRevealMode {
    /// Displays an inline reveal button (`Eye` / `EyeOff`) that reveals characters while toggled
    /// and automatically re-masks when focus leaves the control (default).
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
    was_focused: bool,
    synced_label: Option<SharedString>,
    synced_id: Option<SharedString>,
    synced_disabled: bool,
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

    /// Callback invoked when the user toggles the reveal button in [`PasswordRevealMode::Peek`].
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

impl RenderOnce for PasswordBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let strings = current_winui_strings(window, cx);
        let metrics = theme.layout.metrics();
        let disabled = self.disabled;
        let effective_label = self
            .accessibility_label
            .clone()
            .or_else(|| self.header.clone())
            .or_else(|| Some(SharedString::new_static("Password")));

        let is_focused = self.state.read(cx).focus_handle(cx).is_focused(window) && !disabled;
        let peek_state =
            window.use_keyed_state((self.id.clone(), "winui-password-peek"), cx, |_, _| {
                PasswordPeekState::default()
            });

        let is_revealed = match self.reveal_mode {
            PasswordRevealMode::Hidden => false,
            PasswordRevealMode::Visible => true,
            PasswordRevealMode::Peek => {
                if let Some(controlled) = self.revealed {
                    controlled
                } else {
                    peek_state.update(cx, |peek, _| {
                        // Automatically re-mask when focus leaves the password box.
                        if peek.was_focused && !is_focused {
                            peek.revealed = false;
                        }
                        peek.was_focused = is_focused;
                        peek.revealed
                    })
                }
            }
        };

        let should_mask = !is_revealed;
        let placeholder_sync = self.placeholder.clone();
        let state_placeholder = self.state.read(cx).presentation().placeholder().clone();
        let a11y_placeholder = placeholder_sync
            .clone()
            .or_else(|| (!state_placeholder.is_empty()).then_some(state_placeholder.clone()));
        let a11y_label = effective_label.clone();
        let a11y_id = self.accessibility_id.clone();

        let a11y_changed = peek_state.update(cx, |peek, _| {
            let changed = !peek.synced_once
                || peek.synced_label != a11y_label
                || peek.synced_id != a11y_id
                || peek.synced_disabled != disabled;
            peek.synced_once = true;
            peek.synced_label = a11y_label.clone();
            peek.synced_id = a11y_id.clone();
            peek.synced_disabled = disabled;
            changed
        });

        self.state.update(cx, |s, cx| {
            s.set_disabled(disabled, cx);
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

        let (rest_fill, hover_fill) = input_surface_fills(&theme, is_focused, disabled);
        let text_color = resolve_color_role(
            if disabled {
                ColorRole::TextFillDisabled
            } else {
                ColorRole::TextFillPrimary
            },
            &theme,
        );
        let border = text_control_border(&theme, is_focused, disabled, self.error.is_some());
        let radius = px(4.0);
        let min_height = px(metrics.control_height);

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
                strings.show_password.as_ref()
            };
            let reveal_label = derived_child_label(effective_label.as_ref(), action_text);
            let reveal_a11y_id = derived_child_a11y_id(self.accessibility_id.as_ref(), "reveal");
            let peek_entity = peek_state.clone();
            let input_entity = self.state.clone();
            let on_reveal_change = self.on_reveal_change.clone();
            let controlled = self.revealed.is_some();
            let next_revealed = !is_revealed;

            inline_icon_button(
                (self.id.clone(), "reveal"),
                icon,
                px(14.0),
                reveal_label,
                reveal_a11y_id,
                Some(is_revealed),
                disabled,
                &theme,
                None,
                window,
                move |window, cx| {
                    if !controlled {
                        peek_entity.update(cx, |peek, cx| {
                            peek.revealed = next_revealed;
                            cx.notify();
                        });
                    }
                    input_entity.update(cx, |s, cx| {
                        s.set_masked(!next_revealed, window, cx);
                    });
                    if let Some(ref cb) = on_reveal_change {
                        cb(next_revealed, window, cx);
                    }
                },
            )
            .into_any_element()
        });

        let mut frame = InputBase::new(self.id)
            .focused(is_focused)
            .disabled(disabled)
            .relative()
            .w_full()
            .min_w_0()
            .min_h(min_height)
            .px(px(metrics.padding_horizontal.max(8.0)))
            .py(px(metrics.padding_vertical.min(4.0)))
            .rounded(radius)
            .bg(rest_fill)
            .text_color(text_color)
            .flex_row_dir(cx)
            .items_center()
            .gap(px(6.0));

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
            frame = frame.hover(move |s| s.bg(hover_fill)).on_mouse_down(
                MouseButton::Left,
                move |_, window, cx| {
                    if !window.default_prevented() {
                        state_focus.update(cx, |s, cx| s.focus(window, cx));
                    }
                },
            );
        }

        let editor_wrap = text_style(div().flex_1().min_w_0(), TypeRole::Body, window, cx)
            .text_color(text_color)
            .child(self.state);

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
            frame.into_any_element(),
        )
    }
}
