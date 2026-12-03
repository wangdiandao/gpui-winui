//! WinUI 3 [`ToggleButton`] controlled binary toggle button.

use std::rc::Rc;

use gpui::{
    AccessibleAction, AnyElement, App, ClickEvent, ElementId, Entity, FocusHandle, IntoElement,
    KeyboardClickEvent, ParentElement as _, RenderOnce, SharedString,
    StatefulInteractiveElement as _, Styled, Window, div, px,
};
use gpui_winui_foundation::{
    ControlColors, Direction, FocusVisual, InteractionSource, MotionSpec, TypeRole, animate,
    current_winui_theme, text_style,
};
use gpui_winui_icons::IconName;

use crate::{
    chrome::{
        PointerState, animated_control_colors, attach_pointer_tracking, control_corners,
        control_radius, faster_motion_spec, interaction_state, is_keyboard_focus_visible,
        lerp_control_colors, paint_control_chrome, record_interaction, resolve_focus_handle,
    },
    display::Icon,
};

type ToggleChangeHandler = Rc<dyn Fn(bool, &ClickEvent, &mut Window, &mut App)>;

/// WinUI 3 toggle button switching between Standard resting chrome (`checked == false`) and
/// Accent chrome (`checked == true`).
#[derive(IntoElement)]
pub struct ToggleButton {
    id: ElementId,
    label: Option<SharedString>,
    leading_icon: Option<IconName>,
    trailing_icon: Option<IconName>,
    content: Option<AnyElement>,
    checked: bool,
    disabled: bool,
    on_change: Option<ToggleChangeHandler>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    focus_handle: Option<FocusHandle>,
    interaction_source: Option<Entity<InteractionSource>>,
}

impl ToggleButton {
    /// Creates a new unchecked [`ToggleButton`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            leading_icon: None,
            trailing_icon: None,
            content: None,
            checked: false,
            disabled: false,
            on_change: None,
            accessibility_label: None,
            accessibility_id: None,
            focus_handle: None,
            interaction_source: None,
        }
    }

    /// Sets the button's visible text label.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Places a leading Fluent icon.
    pub fn leading_icon(mut self, icon: IconName) -> Self {
        self.leading_icon = Some(icon);
        self
    }

    /// Places a trailing Fluent icon.
    pub fn trailing_icon(mut self, icon: IconName) -> Self {
        self.trailing_icon = Some(icon);
        self
    }

    /// Replaces default icon/label content with custom elements.
    pub fn content(mut self, element: impl IntoElement) -> Self {
        self.content = Some(element.into_any_element());
        self
    }

    /// Sets the controlled checked state (`true` renders Accent styling and `Toggled::True`).
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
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

    /// Sets the accessible name exposed to Windows UIA.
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

impl RenderOnce for ToggleButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let metrics = theme.layout.metrics();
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

        let checked_spec = if self.disabled {
            MotionSpec::Instant
        } else {
            faster_motion_spec(&theme)
        };
        let checked_t = animate(
            ElementId::NamedChild(self.id.clone().into(), "checked-mix".into()),
            if self.checked { 1.0 } else { 0.0 },
            checked_spec,
            window,
            cx,
        );
        let std_colors = animated_control_colors(
            &self.id,
            ControlColors::standard(&theme, false, false, false),
            ControlColors::standard(&theme, true, false, false),
            ControlColors::standard(&theme, true, true, false),
            ControlColors::standard(&theme, false, false, true),
            hovered,
            pressed,
            self.disabled,
            &theme,
            window,
            cx,
        );
        let acc_colors = animated_control_colors(
            &ElementId::NamedChild(self.id.clone().into(), "accent".into()),
            ControlColors::accent(&theme, false, false, false),
            ControlColors::accent(&theme, true, false, false),
            ControlColors::accent(&theme, true, true, false),
            ControlColors::accent(&theme, false, false, true),
            hovered,
            pressed,
            self.disabled,
            &theme,
            window,
            cx,
        );
        let colors = lerp_control_colors(std_colors, acc_colors, checked_t);
        let focus_visual = focus_visible.then(|| FocusVisual::from_theme(&theme));
        let is_rtl = theme.layout.direction == Direction::Rtl;
        let content_gap = px(metrics.item_spacing.min(6.0));

        let mut inner = div()
            .flex()
            .items_center()
            .justify_center()
            .gap(content_gap);
        if is_rtl {
            inner = inner.flex_row_reverse();
        } else {
            inner = inner.flex_row();
        }
        if let Some(custom) = self.content {
            inner = inner.child(custom);
        } else {
            if let Some(icon) = self.leading_icon {
                inner = inner.child(
                    Icon::new(icon)
                        .filled(self.checked)
                        .size(px(16.0))
                        .color(colors.foreground),
                );
            }
            if let Some(label) = self.label.clone() {
                inner = inner.child(
                    text_style(div(), TypeRole::Body, window, cx)
                        .text_color(colors.foreground)
                        .child(label),
                );
            }
            if let Some(icon) = self.trailing_icon {
                inner = inner.child(Icon::new(icon).size(px(16.0)).color(colors.foreground));
            }
        }

        let a11y_label = self.accessibility_label.or(self.label);
        let mut toggle = gpui_base::Toggle::new(self.id)
            .pressed(self.checked)
            .disabled(self.disabled)
            .track_focus(&focus_handle)
            .relative()
            .min_h(px(metrics.control_height))
            .px(px(metrics.padding_horizontal))
            .py(px(metrics.padding_vertical))
            .rounded(control_radius())
            .bg(colors.background)
            .text_color(colors.foreground)
            .cursor(if self.disabled {
                gpui::CursorStyle::Arrow
            } else {
                gpui::CursorStyle::PointingHand
            });

        if let Some(label) = a11y_label {
            toggle = toggle.accessibility_label(label);
        }
        if let Some(a11y_id) = self.accessibility_id {
            toggle = toggle.accessibility_id(a11y_id);
        }
        if let Some(on_change) = self.on_change {
            let a11y_change = on_change.clone();
            let next_checked = !self.checked;
            toggle = toggle.on_change(move |next, event, window, cx| {
                on_change(next, event, window, cx);
            });
            if !self.disabled {
                toggle = toggle.on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    let ev = ClickEvent::Keyboard(KeyboardClickEvent::default());
                    a11y_change(next_checked, &ev, window, cx);
                    window.refresh();
                });
            }
        }

        toggle = attach_pointer_tracking(toggle, pointer_state, self.disabled);
        toggle.child(inner).child(paint_control_chrome(
            Some(colors.border),
            control_corners(),
            focus_visual,
        ))
    }
}
