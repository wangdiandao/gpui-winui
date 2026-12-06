//! WinUI 3 `AppBarButton`, `AppBarToggleButton`, `AppBarSeparator`, and `AppBarElementContainer`
//! toolbar controls.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    AccessibleAction, AnyElement, App, Corners, ElementId, FocusHandle, InteractiveElement,
    IntoElement, KeyDownEvent, ParentElement, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled, Toggled, Window, div, px,
};
use gpui_base::TestSupportExt as _;
use gpui_winui_components::display::{Icon, TextBlock};
use gpui_winui_foundation::{
    A11yDisabledExt as _, ColorRole, ControlColors, Density, TypeRole, current_winui_strings,
    current_winui_theme, resolve_color_role,
};
use gpui_winui_icons::IconName;

use crate::{
    menus_toolbars::commands::{CommandBinding, StandardUICommand, XamlUICommand},
    support::{
        PointerState, animated_control_colors, apply_a11y, attach_pointer_tracking,
        is_activation_key, is_keyboard_focused, paint_control_chrome, row_for_direction,
    },
};

type ClickHandler = Rc<dyn Fn(&(), &mut Window, &mut App)>;
type ToggleHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;
type ElementBuilder = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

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

/// WinUI 3 Fluent toolbar action button with icon, optional label placement, optional
/// [`XamlUICommand`] / [`StandardUICommand`] binding, subtle hover/press chrome, and two-layer
/// keyboard focus visual.
#[derive(IntoElement)]
pub struct AppBarButton {
    id: ElementId,
    label: Option<SharedString>,
    description: Option<SharedString>,
    icon: Option<IconName>,
    keyboard_accelerator: Option<SharedString>,
    command: Option<CommandBinding>,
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
            label: Some(label.into()),
            description: None,
            icon: None,
            keyboard_accelerator: None,
            command: None,
            label_position: DefaultLabelPosition::Bottom,
            is_compact: false,
            disabled: false,
            focus_handle: None,
            accessibility_label: None,
            accessibility_id: None,
            on_click: None,
        }
    }

    /// Creates a new [`AppBarButton`] bound to a [`XamlUICommand`].
    pub fn from_command(id: impl Into<ElementId>, command: XamlUICommand) -> Self {
        Self {
            id: id.into(),
            label: None,
            description: None,
            icon: None,
            keyboard_accelerator: None,
            command: Some(CommandBinding::Xaml(command)),
            label_position: DefaultLabelPosition::Bottom,
            is_compact: false,
            disabled: false,
            focus_handle: None,
            accessibility_label: None,
            accessibility_id: None,
            on_click: None,
        }
    }

    /// Creates a new [`AppBarButton`] bound to a localized [`StandardUICommand`].
    pub fn from_standard_command(id: impl Into<ElementId>, command: StandardUICommand) -> Self {
        Self {
            id: id.into(),
            label: None,
            description: None,
            icon: None,
            keyboard_accelerator: None,
            command: Some(CommandBinding::Standard(command)),
            label_position: DefaultLabelPosition::Bottom,
            is_compact: false,
            disabled: false,
            focus_handle: None,
            accessibility_label: None,
            accessibility_id: None,
            on_click: None,
        }
    }

    /// Binds a [`XamlUICommand`] supplying default label, description, icon, accelerator,
    /// executability, and execution callback.
    pub fn command(mut self, command: XamlUICommand) -> Self {
        self.command = Some(CommandBinding::Xaml(command));
        self
    }

    /// Binds a localized [`StandardUICommand`] resolved from `WinUiStrings` at render time.
    pub fn standard_command(mut self, command: StandardUICommand) -> Self {
        self.command = Some(CommandBinding::Standard(command));
        self
    }

    /// Sets the Fluent icon displayed inside the button (overrides any bound command icon).
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets an accessible description for this button (overrides any bound command description).
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets a keyboard accelerator hint exposed via UIA `aria_keyshortcuts`.
    pub fn keyboard_accelerator(mut self, accelerator: impl Into<SharedString>) -> Self {
        self.keyboard_accelerator = Some(accelerator.into());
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
        let strings = current_winui_strings(window, cx);
        let direction = theme.layout.direction;
        let dense = theme.layout.density == Density::Compact;
        let effective_pos = if self.is_compact {
            DefaultLabelPosition::Collapsed
        } else {
            self.label_position
        };

        let resolved_cmd = self.command.as_ref().map(|c| c.resolve(&strings));
        let label = self
            .label
            .or_else(|| resolved_cmd.as_ref().map(|c| c.label_text().clone()))
            .unwrap_or_default();
        let icon = self
            .icon
            .or_else(|| resolved_cmd.as_ref().and_then(XamlUICommand::icon_name));
        let description = self.description.or_else(|| {
            resolved_cmd
                .as_ref()
                .and_then(|c| c.description_text().cloned())
        });
        let accelerator = self
            .keyboard_accelerator
            .or_else(|| resolved_cmd.as_ref().and_then(|c| c.accelerator().cloned()));
        let cmd_can_execute = resolved_cmd
            .as_ref()
            .is_none_or(|cmd| cmd.is_executable(cx));
        let disabled = self.disabled || !cmd_can_execute;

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
        let focus_visible = !disabled && is_keyboard_focused(&focus_handle, window);

        let pointer_state = PointerState::use_state(&self.id, window, cx);
        let (hovered, pressed) = PointerState::snapshot(&pointer_state, disabled, cx);

        let rest = ControlColors::subtle(&theme, false, false, false);
        let hover = ControlColors::subtle(&theme, true, false, false);
        let active = ControlColors::subtle(&theme, false, true, false);
        let disabled_colors = ControlColors::subtle(&theme, false, false, true);
        let colors = animated_control_colors(
            &self.id,
            rest,
            hover,
            active,
            disabled_colors,
            hovered,
            pressed,
            disabled,
            &theme,
            window,
            cx,
        );
        let fg_role = if disabled {
            ColorRole::TextFillDisabled
        } else {
            ColorRole::TextFillPrimary
        };

        let a11y_label = self.accessibility_label.unwrap_or_else(|| label.clone());

        let mut el = apply_a11y(
            div().id(self.id).test_support(),
            Role::Button,
            Some(a11y_label),
            description,
            self.accessibility_id,
        )
        .relative()
        .rounded(px(4.0))
        .bg(colors.background)
        .text_color(colors.foreground)
        .items_center()
        .justify_center();

        if let Some(shortcut) = accelerator {
            el = el.aria_keyshortcuts(shortcut);
        }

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

        if let Some(icon) = icon {
            el = el.child(Icon::new(icon).size(px(16.0)).color_spec(fg_role));
        }
        match effective_pos {
            DefaultLabelPosition::Bottom => {
                el = el.child(
                    TextBlock::new(label)
                        .type_role(TypeRole::Caption)
                        .color(fg_role),
                );
            }
            DefaultLabelPosition::Right => {
                el = el.child(
                    TextBlock::new(label)
                        .type_role(TypeRole::Body)
                        .color(fg_role),
                );
            }
            DefaultLabelPosition::Collapsed => {
                if icon.is_none() {
                    el = el.child(
                        TextBlock::new(label)
                            .type_role(TypeRole::Caption)
                            .color(fg_role),
                    );
                }
            }
        }

        if !disabled {
            let cmd_exec = resolved_cmd;
            let explicit_click = self.on_click;
            let invoke: ClickHandler = Rc::new(move |ev, window, cx| {
                if let Some(cmd) = cmd_exec.as_ref() {
                    cmd.execute(window, cx);
                }
                if let Some(cb) = explicit_click.as_ref() {
                    cb(ev, window, cx);
                }
                window.refresh();
            });
            let on_click = invoke.clone();
            let on_a11y = invoke.clone();
            let on_key = invoke;
            el = attach_pointer_tracking(el, pointer_state, false)
                .track_focus(&focus_handle)
                .on_click(move |_, window, cx| {
                    on_click(&(), window, cx);
                })
                .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    on_a11y(&(), window, cx);
                })
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if is_activation_key(event.keystroke.key.as_str()) {
                        on_key(&(), window, cx);
                        cx.stop_propagation();
                    }
                });
        }

        el = el.child(paint_control_chrome(
            Some(colors.border),
            Corners::all(px(4.0)),
            focus_visible.then(|| gpui_winui_foundation::FocusVisual::from_theme(&theme)),
        ));

        el.a11y_disabled(disabled)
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

        let pointer_state = PointerState::use_state(&self.id, window, cx);
        let (hovered, pressed) = PointerState::snapshot(&pointer_state, self.disabled, cx);

        let (rest, hover, active, disabled_colors, fg_role) = if self.checked {
            let r = ControlColors::accent(&theme, false, false, false);
            let h = ControlColors::accent(&theme, true, false, false);
            let a = ControlColors::accent(&theme, false, true, false);
            let d = ControlColors::accent(&theme, false, false, true);
            let fg = if self.disabled {
                ColorRole::TextOnAccentFillDisabled
            } else {
                ColorRole::TextOnAccentFillPrimary
            };
            (r, h, a, d, fg)
        } else {
            let r = ControlColors::subtle(&theme, false, false, false);
            let h = ControlColors::subtle(&theme, true, false, false);
            let a = ControlColors::subtle(&theme, false, true, false);
            let d = ControlColors::subtle(&theme, false, false, true);
            let fg = if self.disabled {
                ColorRole::TextFillDisabled
            } else {
                ColorRole::TextFillPrimary
            };
            (r, h, a, d, fg)
        };
        let colors = animated_control_colors(
            &self.id,
            rest,
            hover,
            active,
            disabled_colors,
            hovered,
            pressed,
            self.disabled,
            &theme,
            window,
            cx,
        );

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
        .bg(colors.background)
        .text_color(colors.foreground)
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
            el = attach_pointer_tracking(el, pointer_state, false)
                .track_focus(&focus_handle)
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

        el = el.child(paint_control_chrome(
            Some(colors.border),
            Corners::all(px(4.0)),
            focus_visible.then(|| gpui_winui_foundation::FocusVisual::from_theme(&theme)),
        ));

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

#[derive(Clone)]
enum ElementContainerSource {
    Once(Rc<RefCell<Option<AnyElement>>>),
    Factory(ElementBuilder),
}

/// WinUI 3 `AppBarElementContainer` allowing arbitrary custom controls (e.g., search boxes,
/// sliders, status badges, or custom combos) to participate cleanly in a [`super::CommandBar`]
/// primary or secondary command collection.
#[derive(Clone, IntoElement)]
pub struct AppBarElementContainer {
    id: ElementId,
    content: ElementContainerSource,
    is_compact: bool,
    min_width: Option<Pixels>,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
}

impl AppBarElementContainer {
    /// Creates a new [`AppBarElementContainer`] wrapping a single custom element.
    pub fn new(id: impl Into<ElementId>, content: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            content: ElementContainerSource::Once(Rc::new(RefCell::new(Some(
                content.into_any_element(),
            )))),
            is_compact: false,
            min_width: None,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
        }
    }

    /// Creates a new [`AppBarElementContainer`] backed by a reusable element builder closure.
    ///
    /// Prefer this constructor when the enclosing [`super::CommandBarItem`] may be cloned and
    /// rendered multiple times.
    pub fn with_builder(
        id: impl Into<ElementId>,
        builder: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            content: ElementContainerSource::Factory(Rc::new(builder)),
            is_compact: false,
            min_width: None,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
        }
    }

    /// Hints whether the hosted control should use compact vertical spacing.
    pub fn is_compact(mut self, compact: bool) -> Self {
        self.is_compact = compact;
        self
    }

    /// Sets an explicit minimum width used both for layout and [`super::CommandBar`] dynamic
    /// overflow width estimation.
    pub fn min_width(mut self, width: impl Into<Pixels>) -> Self {
        self.min_width = Some(width.into());
        self
    }

    /// Marks the container disabled in the accessibility tree.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets an optional Windows UIA accessible label on the container group.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` on the container group.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    pub(crate) fn estimated_width_px(&self) -> f32 {
        self.min_width
            .map(f32::from)
            .unwrap_or(if self.is_compact { 88.0 } else { 120.0 })
    }

    pub(crate) fn into_element_with_disabled(
        self,
        parent_disabled: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme = current_winui_theme(window, cx);
        let dense = self.is_compact || theme.layout.density == Density::Compact;
        let disabled = self.disabled || parent_disabled;
        let child = match self.content {
            ElementContainerSource::Once(slot) => slot.borrow_mut().take(),
            ElementContainerSource::Factory(builder) => Some(builder(window, cx)),
        };

        let mut container = div()
            .id(self.id)
            .test_support()
            .flex()
            .items_center()
            .flex_shrink_0()
            .px(px(if dense { 2.0 } else { 4.0 }));

        if let Some(min_w) = self.min_width {
            container = container.min_w(min_w);
        }
        if self.accessibility_label.is_some() || self.accessibility_id.is_some() {
            container = apply_a11y(
                container,
                Role::Group,
                self.accessibility_label,
                None,
                self.accessibility_id,
            );
        }
        if let Some(el) = child {
            container = container.child(el);
        }

        container.a11y_disabled(disabled).into_any_element()
    }
}

impl RenderOnce for AppBarElementContainer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.into_element_with_disabled(false, window, cx)
    }
}
