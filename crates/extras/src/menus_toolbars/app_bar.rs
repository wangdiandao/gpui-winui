//! WinUI 3 `AppBarButton`, `AppBarToggleButton`, and `AppBarSeparator` toolbar controls.

use std::rc::Rc;

use gpui::{
    AccessibleAction, App, ElementId, FocusHandle, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled, Toggled,
    Window, div, px,
};
use gpui_base::TestSupportExt as _;
use gpui_winui_components::display::{Icon, TextBlock};
use gpui_winui_foundation::{
    A11yDisabledExt as _, ColorRole, ControlColors, Density, TypeRole, current_winui_theme,
    resolve_color_role,
};
use gpui_winui_icons::IconName;

use crate::support::{
    apply_a11y, focus_visual_overlay, is_activation_key, is_keyboard_focused, row_for_direction,
};

type ClickHandler = Rc<dyn Fn(&(), &mut Window, &mut App)>;
type ToggleHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// Label placement for [`AppBarButton`], [`AppBarToggleButton`], and [`super::CommandBar`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DefaultLabelPosition {
    /// Displays the label underneath the icon (WinUI 3 default for full command bars).
    #[default]
    Bottom,
    /// Displays the label beside the icon in logical reading order.
    Right,
    /// Collapses the visible label to an icon-only button while retaining the accessible name.
    Collapsed,
}

/// WinUI 3 Fluent toolbar action button with icon, optional label placement, subtle hover/press
/// chrome, and two-layer keyboard focus visual.
#[derive(IntoElement)]
pub struct AppBarButton {
    id: ElementId,
    label: SharedString,
    icon: Option<IconName>,
    label_position: DefaultLabelPosition,
    is_compact: bool,
    disabled: bool,
    focus_handle: Option<FocusHandle>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_click: Option<ClickHandler>,
}

impl AppBarButton {
    /// Creates a new [`AppBarButton`] with the given `id` and `label`.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            label_position: DefaultLabelPosition::Bottom,
            is_compact: false,
            disabled: false,
            focus_handle: None,
            accessibility_label: None,
            accessibility_id: None,
            on_click: None,
        }
    }

    /// Sets the Fluent icon displayed inside the button.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets the [`DefaultLabelPosition`] (`Bottom`, `Right`, or `Collapsed`).
    pub fn label_position(mut self, position: DefaultLabelPosition) -> Self {
        self.label_position = position;
        self
    }

    /// Enables WinUI compact icon-only mode (equivalent to [`DefaultLabelPosition::Collapsed`]).
    pub fn is_compact(mut self, compact: bool) -> Self {
        self.is_compact = compact;
        self
    }

    /// Disables pointer and keyboard activation.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Attaches a caller-owned [`FocusHandle`].
    pub fn track_focus(mut self, handle: &FocusHandle) -> Self {
        self.focus_handle = Some(handle.clone());
        self
    }

    /// Overrides the accessible label exposed to Windows UIA (defaults to `label`).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for this toolbar button.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Registers an activation callback invoked on click or Enter/Space.
    pub fn on_click(mut self, callback: impl Fn(&(), &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(callback));
        self
    }
}

impl RenderOnce for AppBarButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let direction = theme.layout.direction;
        let dense = theme.layout.density == Density::Compact;
        let effective_pos = if self.is_compact {
            DefaultLabelPosition::Collapsed
        } else {
            self.label_position
        };

        let focus_handle = self.focus_handle.unwrap_or_else(|| {
            window
                .use_keyed_state(
                    ElementId::Name(format!("{}-abb-focus", self.id).into()),
                    cx,
                    |_, cx| cx.focus_handle(),
                )
                .read(cx)
                .clone()
        });
        let focus_visible = !self.disabled && is_keyboard_focused(&focus_handle, window);

        let rest = ControlColors::subtle(&theme, false, false, self.disabled);
        let hover = ControlColors::subtle(&theme, true, false, self.disabled);
        let active = ControlColors::subtle(&theme, false, true, self.disabled);
        let fg_role = if self.disabled {
            ColorRole::TextFillDisabled
        } else {
            ColorRole::TextFillPrimary
        };

        let a11y_label = self
            .accessibility_label
            .unwrap_or_else(|| self.label.clone());

        let mut el = apply_a11y(
            div().id(self.id).test_support(),
            Role::Button,
            Some(a11y_label),
            None,
            self.accessibility_id,
        )
        .relative()
        .rounded(px(4.0))
        .bg(rest.background)
        .text_color(rest.foreground)
        .border(rest.border.stroke_width)
        .border_color(rest.border.top)
        .items_center()
        .justify_center();

        el = match effective_pos {
            DefaultLabelPosition::Bottom => el
                .min_w(px(if dense { 46.0 } else { 56.0 }))
                .min_h(px(if dense { 42.0 } else { 52.0 }))
                .px(px(if dense { 6.0 } else { 8.0 }))
                .py(px(if dense { 4.0 } else { 6.0 }))
                .flex()
                .flex_col()
                .gap(px(2.0)),
            DefaultLabelPosition::Right => row_for_direction(
                el.h(px(theme.layout.metrics().control_height))
                    .px(px(if dense { 8.0 } else { 10.0 }))
                    .gap(px(6.0)),
                direction,
            ),
            DefaultLabelPosition::Collapsed => el
                .w(px(if dense { 32.0 } else { 38.0 }))
                .h(px(theme.layout.metrics().control_height))
                .flex(),
        };

        if let Some(icon) = self.icon {
            el = el.child(Icon::new(icon).size(px(16.0)).color_spec(fg_role));
        }
        match effective_pos {
            DefaultLabelPosition::Bottom => {
                el = el.child(
                    TextBlock::new(self.label)
                        .type_role(TypeRole::Caption)
                        .color(fg_role),
                );
            }
            DefaultLabelPosition::Right => {
                el = el.child(
                    TextBlock::new(self.label)
                        .type_role(TypeRole::Body)
                        .color(fg_role),
                );
            }
            DefaultLabelPosition::Collapsed => {
                if self.icon.is_none() {
                    el = el.child(
                        TextBlock::new(self.label)
                            .type_role(TypeRole::Caption)
                            .color(fg_role),
                    );
                }
            }
        }

        if !self.disabled {
            let on_click = self.on_click.clone();
            let on_a11y = self.on_click.clone();
            let on_key = self.on_click;
            el = el
                .track_focus(&focus_handle)
                .cursor_pointer()
                .hover(move |s| s.bg(hover.background))
                .active(move |s| s.bg(active.background))
                .on_click(move |_, window, cx| {
                    if let Some(cb) = on_click.as_ref() {
                        cb(&(), window, cx);
                    }
                    window.refresh();
                })
                .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    if let Some(cb) = on_a11y.as_ref() {
                        cb(&(), window, cx);
                    }
                    window.refresh();
                })
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if is_activation_key(event.keystroke.key.as_str()) {
                        if let Some(cb) = on_key.as_ref() {
                            cb(&(), window, cx);
                        }
                        window.refresh();
                        cx.stop_propagation();
                    }
                });
        }

        if let Some(overlay) = focus_visual_overlay(focus_visible, px(4.0), &theme) {
            el = el.child(overlay);
        }

        el.a11y_disabled(self.disabled)
    }
}

/// WinUI 3 Fluent toolbar toggle button switching between subtle rest and Accent checked fill.
#[derive(IntoElement)]
pub struct AppBarToggleButton {
    id: ElementId,
    label: SharedString,
    icon: Option<IconName>,
    checked: bool,
    label_position: DefaultLabelPosition,
    is_compact: bool,
    disabled: bool,
    focus_handle: Option<FocusHandle>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_change: Option<ToggleHandler>,
}

impl AppBarToggleButton {
    /// Creates a new unchecked [`AppBarToggleButton`].
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            checked: false,
            label_position: DefaultLabelPosition::Bottom,
            is_compact: false,
            disabled: false,
            focus_handle: None,
            accessibility_label: None,
            accessibility_id: None,
            on_change: None,
        }
    }

    /// Sets the Fluent icon displayed inside the toggle button.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets the controlled checked state.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Sets the [`DefaultLabelPosition`] (`Bottom`, `Right`, or `Collapsed`).
    pub fn label_position(mut self, position: DefaultLabelPosition) -> Self {
        self.label_position = position;
        self
    }

    /// Enables WinUI compact icon-only mode.
    pub fn is_compact(mut self, compact: bool) -> Self {
        self.is_compact = compact;
        self
    }

    /// Disables user interaction.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Attaches a caller-owned [`FocusHandle`].
    pub fn track_focus(mut self, handle: &FocusHandle) -> Self {
        self.focus_handle = Some(handle.clone());
        self
    }

    /// Overrides the accessible label exposed to Windows UIA (defaults to `label`).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for this toggle button.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Registers a controlled callback invoked with the next checked boolean.
    pub fn on_change(mut self, callback: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(callback));
        self
    }
}

impl RenderOnce for AppBarToggleButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let direction = theme.layout.direction;
        let dense = theme.layout.density == Density::Compact;
        let effective_pos = if self.is_compact {
            DefaultLabelPosition::Collapsed
        } else {
            self.label_position
        };

        let focus_handle = self.focus_handle.unwrap_or_else(|| {
            window
                .use_keyed_state(
                    ElementId::Name(format!("{}-abtb-focus", self.id).into()),
                    cx,
                    |_, cx| cx.focus_handle(),
                )
                .read(cx)
                .clone()
        });
        let focus_visible = !self.disabled && is_keyboard_focused(&focus_handle, window);

        let (rest, hover, active, fg_role) = if self.checked {
            let r = ControlColors::accent(&theme, false, false, self.disabled);
            let h = ControlColors::accent(&theme, true, false, self.disabled);
            let a = ControlColors::accent(&theme, false, true, self.disabled);
            let fg = if self.disabled {
                ColorRole::TextOnAccentFillDisabled
            } else {
                ColorRole::TextOnAccentFillPrimary
            };
            (r, h, a, fg)
        } else {
            let r = ControlColors::subtle(&theme, false, false, self.disabled);
            let h = ControlColors::subtle(&theme, true, false, self.disabled);
            let a = ControlColors::subtle(&theme, false, true, self.disabled);
            let fg = if self.disabled {
                ColorRole::TextFillDisabled
            } else {
                ColorRole::TextFillPrimary
            };
            (r, h, a, fg)
        };

        let a11y_label = self
            .accessibility_label
            .unwrap_or_else(|| self.label.clone());

        let mut el = apply_a11y(
            div().id(self.id).test_support(),
            Role::Button,
            Some(a11y_label),
            None,
            self.accessibility_id,
        )
        .aria_toggled(if self.checked {
            Toggled::True
        } else {
            Toggled::False
        })
        .relative()
        .rounded(px(4.0))
        .bg(rest.background)
        .text_color(rest.foreground)
        .border(rest.border.stroke_width)
        .border_color(rest.border.top)
        .items_center()
        .justify_center();

        el = match effective_pos {
            DefaultLabelPosition::Bottom => el
                .min_w(px(if dense { 46.0 } else { 56.0 }))
                .min_h(px(if dense { 42.0 } else { 52.0 }))
                .px(px(if dense { 6.0 } else { 8.0 }))
                .py(px(if dense { 4.0 } else { 6.0 }))
                .flex()
                .flex_col()
                .gap(px(2.0)),
            DefaultLabelPosition::Right => row_for_direction(
                el.h(px(theme.layout.metrics().control_height))
                    .px(px(if dense { 8.0 } else { 10.0 }))
                    .gap(px(6.0)),
                direction,
            ),
            DefaultLabelPosition::Collapsed => el
                .w(px(if dense { 32.0 } else { 38.0 }))
                .h(px(theme.layout.metrics().control_height))
                .flex(),
        };

        if let Some(icon) = self.icon {
            el = el.child(
                Icon::new(icon)
                    .filled(self.checked)
                    .size(px(16.0))
                    .color_spec(fg_role),
            );
        }
        match effective_pos {
            DefaultLabelPosition::Bottom => {
                el = el.child(
                    TextBlock::new(self.label)
                        .type_role(TypeRole::Caption)
                        .color(fg_role),
                );
            }
            DefaultLabelPosition::Right => {
                el = el.child(
                    TextBlock::new(self.label)
                        .type_role(TypeRole::Body)
                        .color(fg_role),
                );
            }
            DefaultLabelPosition::Collapsed => {
                if self.icon.is_none() {
                    el = el.child(
                        TextBlock::new(self.label)
                            .type_role(TypeRole::Caption)
                            .color(fg_role),
                    );
                }
            }
        }

        if !self.disabled {
            let next = !self.checked;
            let on_change = self.on_change.clone();
            let on_a11y = self.on_change.clone();
            let on_key = self.on_change;
            el = el
                .track_focus(&focus_handle)
                .cursor_pointer()
                .hover(move |s| s.bg(hover.background))
                .active(move |s| s.bg(active.background))
                .on_click(move |_, window, cx| {
                    if let Some(cb) = on_change.as_ref() {
                        cb(&next, window, cx);
                    }
                    window.refresh();
                })
                .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    if let Some(cb) = on_a11y.as_ref() {
                        cb(&next, window, cx);
                    }
                    window.refresh();
                })
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if is_activation_key(event.keystroke.key.as_str()) {
                        if let Some(cb) = on_key.as_ref() {
                            cb(&next, window, cx);
                        }
                        window.refresh();
                        cx.stop_propagation();
                    }
                });
        }

        if let Some(overlay) = focus_visual_overlay(focus_visible, px(4.0), &theme) {
            el = el.child(overlay);
        }

        el.a11y_disabled(self.disabled)
    }
}

/// Vertical hairline separator placed between groups of [`AppBarButton`]s in a toolbar.
#[derive(Default, IntoElement)]
pub struct AppBarSeparator {
    compact: bool,
}

impl AppBarSeparator {
    /// Creates a new [`AppBarSeparator`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Uses a shorter compact separator height.
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }
}

impl RenderOnce for AppBarSeparator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let divider = resolve_color_role(ColorRole::DividerStrokeDefault, &theme);
        let height = if self.compact || theme.layout.density == Density::Compact {
            px(18.0)
        } else {
            px(24.0)
        };
        div()
            .w(px(1.0))
            .h(height)
            .mx(px(4.0))
            .flex_shrink_0()
            .bg(divider)
    }
}
