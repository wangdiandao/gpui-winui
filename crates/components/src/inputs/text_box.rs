use gpui::{
    AnyElement, App, ElementId, Entity, FocusHandle, Focusable as _, InteractiveElement,
    IntoElement, MouseButton, ParentElement, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled, TextAlign, Window, div, px,
};
use gpui_base::{
    RoleOverride,
    input::{InputAccessibility, InputBase, InputState, TextareaState},
};
use gpui_winui_foundation::{
    ColorRole, Direction, TypeRole, current_winui_strings, current_winui_theme, resolve_color_role,
    text_style,
};
use gpui_winui_icons::IconName;

use crate::{
    chrome::PointerState,
    inputs::chrome::{
        animated_input_surface_fill, animated_text_control_border, apply_input_shell_padding,
        apply_logical_row, attach_hover_tracking, derived_child_a11y_id, derived_child_label,
        inline_icon_button, input_corner_radius, input_min_height, input_min_width, input_slot_gap,
        text_control_border_overlay, wrap_field_chrome,
    },
    popup_scope::take_pending_nav_search_focus,
};

enum TextBoxBacking {
    SingleLine(Entity<InputState>),
    MultiLine(Entity<TextareaState>),
}

/// WinUI 3 single-line or multi-line text input with `TextControlElevationBorder`.
///
/// Renders a 1 epx resting bottom stroke that animates smoothly to a 2 epx `AccentFillDefault`
/// bar when focused (or `SystemFillCritical` when `.error(...)` is set). Supports optional
/// header, placeholder, description/validation error text, leading/trailing content slots, and
/// an inline clear (`×`) button when focused and non-empty.
#[derive(IntoElement)]
pub struct TextBox {
    id: ElementId,
    backing: TextBoxBacking,
    accepts_return: bool,
    header: Option<SharedString>,
    placeholder: Option<SharedString>,
    description: Option<SharedString>,
    error: Option<SharedString>,
    clear_button: bool,
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
    disabled: bool,
    read_only: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    focus_handle: Option<FocusHandle>,
}

impl TextBox {
    /// Creates a single-line [`TextBox`] bound to a caller-owned `TextBoxState` (`InputState`).
    pub fn new(id: impl Into<ElementId>, state: &Entity<InputState>) -> Self {
        Self {
            id: id.into(),
            backing: TextBoxBacking::SingleLine(state.clone()),
            accepts_return: false,
            header: None,
            placeholder: None,
            description: None,
            error: None,
            clear_button: true,
            leading: None,
            trailing: None,
            disabled: false,
            read_only: false,
            accessibility_label: None,
            accessibility_id: None,
            focus_handle: None,
        }
    }

    /// Creates a multi-line [`TextBox`] bound to a caller-owned `MultiLineTextBoxState` (`TextareaState`).
    pub fn multiline(id: impl Into<ElementId>, state: &Entity<TextareaState>) -> Self {
        Self {
            id: id.into(),
            backing: TextBoxBacking::MultiLine(state.clone()),
            accepts_return: true,
            header: None,
            placeholder: None,
            description: None,
            error: None,
            clear_button: false,
            leading: None,
            trailing: None,
            disabled: false,
            read_only: false,
            accessibility_label: None,
            accessibility_id: None,
            focus_handle: None,
        }
    }

    /// Configures whether Enter inserts newlines (multiline semantics).
    pub fn accepts_return(mut self, accepts: bool) -> Self {
        self.accepts_return = accepts;
        self
    }

    /// Sets the WinUI 3 header label displayed above the text box.
    pub fn header(mut self, header: impl Into<SharedString>) -> Self {
        self.header = Some(header.into());
        self
    }

    /// Sets the placeholder text displayed when the input is empty.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Sets helper description text displayed below the text box.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets validation error text below the text box and applies critical border styling.
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = Some(error.into());
        self
    }

    /// Enables or disables the inline clear (`×`) button shown when focused and non-empty.
    pub fn clear_button(mut self, show: bool) -> Self {
        self.clear_button = show;
        self
    }

    /// Places a leading visual slot at the inline-start edge of the text box.
    pub fn leading(mut self, element: impl IntoElement) -> Self {
        self.leading = Some(element.into_any_element());
        self
    }

    /// Places a trailing visual slot at the inline-end edge of the text box.
    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing = Some(element.into_any_element());
        self
    }

    /// Disables editing and interaction while projecting AccessKit disabled state.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Prevents user edits while keeping text readable and selectable.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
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

    /// Associates an external caller-owned [`FocusHandle`] with this input shell.
    pub fn track_focus(mut self, handle: &FocusHandle) -> Self {
        self.focus_handle = Some(handle.clone());
        self
    }
}

impl RenderOnce for TextBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let strings = current_winui_strings(window, cx);
        let disabled = self.disabled;
        let read_only = self.read_only;
        let effective_label = self
            .accessibility_label
            .clone()
            .or_else(|| self.header.clone());
        let is_multiline =
            matches!(self.backing, TextBoxBacking::MultiLine(_)) || self.accepts_return;
        let role = if is_multiline {
            Role::MultilineTextInput
        } else {
            Role::TextInput
        };

        let is_rtl = theme.layout.direction == Direction::Rtl;
        if !disabled && take_pending_nav_search_focus() {
            match &self.backing {
                TextBoxBacking::SingleLine(state) => {
                    state.update(cx, |s, cx| s.focus(window, cx));
                }
                TextBoxBacking::MultiLine(state) => {
                    state.update(cx, |s, cx| s.focus(window, cx));
                }
            }
        }

        let (entity_id, is_focused, current_value, inner_editor) = match &self.backing {
            TextBoxBacking::SingleLine(state) => {
                let placeholder_sync = self.placeholder.clone();
                let a11y_label = effective_label.clone();
                let a11y_id = self.accessibility_id.clone();
                let state_placeholder = state.read(cx).presentation().placeholder().clone();
                let a11y_placeholder = placeholder_sync.clone().or_else(|| {
                    (!state_placeholder.is_empty()).then_some(state_placeholder.clone())
                });
                state.update(cx, |s, cx| {
                    s.set_disabled(disabled, cx);
                    s.set_readonly(read_only, cx);
                    s.set_text_align(
                        if is_rtl {
                            TextAlign::Right
                        } else {
                            TextAlign::Left
                        },
                        cx,
                    );
                    if let Some(ref ph) = placeholder_sync
                        && s.presentation().placeholder() != ph
                    {
                        s.set_placeholder(ph.clone(), window, cx);
                    }
                    if disabled {
                        s.set_accessibility(InputAccessibility::new(None));
                    } else {
                        s.set_accessibility(
                            InputAccessibility::new(Some(role))
                                .with_label(a11y_label)
                                .with_placeholder(a11y_placeholder)
                                .with_accessibility_id(a11y_id)
                                .with_value_exposed(true),
                        );
                    }
                });
                let focused = state.read(cx).focus_handle(cx).is_focused(window);
                let value = state.read(cx).value();
                (
                    state.entity_id(),
                    focused,
                    value,
                    state.clone().into_any_element(),
                )
            }
            TextBoxBacking::MultiLine(state) => {
                let placeholder_sync = self.placeholder.clone();
                let a11y_label = effective_label.clone();
                let a11y_id = self.accessibility_id.clone();
                let state_placeholder = state.read(cx).presentation().placeholder().clone();
                let a11y_placeholder = placeholder_sync.clone().or_else(|| {
                    (!state_placeholder.is_empty()).then_some(state_placeholder.clone())
                });
                state.update(cx, |s, cx| {
                    s.set_disabled(disabled, cx);
                    s.set_readonly(read_only, cx);
                    if let Some(ref ph) = placeholder_sync
                        && s.presentation().placeholder() != ph
                    {
                        s.set_placeholder(ph.clone(), window, cx);
                    }
                    if disabled {
                        s.set_accessibility(InputAccessibility::new(None));
                    } else {
                        s.set_accessibility(
                            InputAccessibility::new(Some(role))
                                .with_label(a11y_label)
                                .with_placeholder(a11y_placeholder)
                                .with_accessibility_id(a11y_id)
                                .with_value_exposed(true),
                        );
                    }
                });
                let focused = state.read(cx).focus_handle(cx).is_focused(window);
                let value = state.read(cx).value();
                (
                    state.entity_id(),
                    focused,
                    value,
                    state.clone().into_any_element(),
                )
            }
        };
        let is_non_empty = !current_value.is_empty();

        let focused = is_focused && !disabled;
        let shell_pointer = PointerState::use_state(&self.id, window, cx);
        let (shell_hovered, _) = PointerState::snapshot(&shell_pointer, disabled, cx);
        let surface_fill = animated_input_surface_fill(
            &self.id,
            &theme,
            shell_hovered,
            focused,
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
            focused,
            disabled,
            self.error.is_some(),
            window,
            cx,
        );
        let radius = input_corner_radius();
        let min_height = input_min_height(&theme, is_multiline);
        let min_width = input_min_width(&theme);
        let slot_gap = input_slot_gap(&theme);

        let show_clear = self.clear_button && focused && is_non_empty && !disabled && !read_only;
        let clear_button = show_clear.then(|| {
            let clear_label = derived_child_label(effective_label.as_ref(), strings.clear.as_ref());
            let clear_a11y_id = derived_child_a11y_id(self.accessibility_id.as_ref(), "clear");
            let clear_id = (self.id.clone(), "clear");
            let backing_clear = match &self.backing {
                TextBoxBacking::SingleLine(s) => Err(s.clone()),
                TextBoxBacking::MultiLine(s) => Ok(s.clone()),
            };
            inline_icon_button(
                clear_id,
                IconName::Dismiss,
                px(12.0),
                clear_label,
                clear_a11y_id,
                None,
                disabled,
                &theme,
                None,
                window,
                cx,
                move |window, cx| match &backing_clear {
                    Err(single) => single.update(cx, |s, cx| {
                        s.clean(window, cx);
                        s.focus(window, cx);
                    }),
                    Ok(multi) => multi.update(cx, |s, cx| {
                        s.clean(window, cx);
                        s.focus(window, cx);
                    }),
                },
            )
            .into_any_element()
        });

        let mut frame = apply_input_shell_padding(
            apply_logical_row(
                InputBase::new(self.id)
                    .focused(focused)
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
            is_multiline,
        )
        .gap(slot_gap);

        if disabled {
            frame = frame.role(role).aria_value(current_value);
            if let Some(label) = effective_label {
                frame = frame.accessibility_label(label);
            }
            if let Some(id) = self.accessibility_id {
                frame = frame.accessibility_id(id);
            }
        } else {
            frame = frame
                .role(RoleOverride::Presentational)
                .semantic_owner(entity_id);
        }

        frame = if is_multiline {
            frame.items_start()
        } else {
            frame.items_center()
        };

        if let Some(handle) = self.focus_handle {
            let owns_same = match &self.backing {
                TextBoxBacking::SingleLine(s) => s.read(cx).focus_handle(cx) == handle,
                TextBoxBacking::MultiLine(s) => s.read(cx).focus_handle(cx) == handle,
            };
            if !owns_same {
                frame = frame.track_focus(&handle);
            }
        }

        if !disabled {
            let backing_focus = match &self.backing {
                TextBoxBacking::SingleLine(s) => Err(s.clone()),
                TextBoxBacking::MultiLine(s) => Ok(s.clone()),
            };
            frame = attach_hover_tracking(frame, shell_pointer, false).on_mouse_down(
                MouseButton::Left,
                move |_, window, cx| {
                    if !window.default_prevented() {
                        match &backing_focus {
                            Err(single) => single.update(cx, |s, cx| s.focus(window, cx)),
                            Ok(multi) => multi.update(cx, |s, cx| s.focus(window, cx)),
                        }
                    }
                },
            );
        }

        if let Some(leading) = self.leading {
            frame = frame.child(div().flex_shrink_0().flex().items_center().child(leading));
        }

        let mut editor_wrap = text_style(div().flex_1().min_w_0(), TypeRole::Body, window, cx)
            .text_color(text_color)
            .child(inner_editor);
        if is_rtl {
            editor_wrap = editor_wrap.text_right();
        }
        frame = frame.child(editor_wrap);

        if let Some(clear) = clear_button {
            frame = frame.child(clear);
        }
        if let Some(trailing) = self.trailing {
            frame = frame.child(div().flex_shrink_0().flex().items_center().child(trailing));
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
