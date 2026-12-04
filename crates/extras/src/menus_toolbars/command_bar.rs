//! WinUI 3 `CommandBar` (primary commands + automatic overflow `...` popover) and
//! `CommandBarFlyout` (compact horizontal command strip + vertical menu).

use std::rc::Rc;

use gpui::{
    AccessibleAction, Anchor, AnyElement, App, Axis, ElementId, InteractiveElement, IntoElement,
    KeyDownEvent, ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement,
    Styled, Toggled, Window, canvas, div, px,
};
use gpui_base::{Popup, TestSupportExt as _, Toolbar};
use gpui_winui_components::display::{Icon, TextBlock};
use gpui_winui_foundation::{
    A11yDisabledExt as _, ColorRole, ControlColors, Density, Direction, ThemeScope, TypeRole,
    WinUiStrings, WinUiTheme, current_winui_strings, current_winui_theme, logical_anchor,
    resolve_color_role,
};
use gpui_winui_icons::IconName;

use crate::{
    menus_toolbars::{
        app_bar::{
            AppBarButton, AppBarElementContainer, AppBarSeparator, AppBarToggleButton,
            DefaultLabelPosition,
        },
        commands::{CommandBinding, StandardUICommand, XamlUICommand},
    },
    support::{
        apply_a11y, fluent_menu_surface, focus_visual_overlay, is_activation_key,
        is_keyboard_focused, row_for_direction,
    },
};

type ClickHandler = Rc<dyn Fn(&(), &mut Window, &mut App)>;
type ToggleHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;
type OpenChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;
type WindowCallback = Rc<dyn Fn(&mut Window, &mut App)>;
type BoolSetter = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// Action command hosted in [`CommandBar`] or [`CommandBarFlyout`].
#[derive(Clone)]
pub struct CommandBarButtonItem {
    /// Stable command identifier.
    pub id: SharedString,
    /// Command label (when empty and bound to a command, resolved from the command / `WinUiStrings`).
    pub label: SharedString,
    /// Optional accessible description.
    pub description: Option<SharedString>,
    /// Optional Fluent icon.
    pub icon: Option<IconName>,
    /// Optional keyboard shortcut hint shown when rendered inside an overflow or flyout menu.
    pub shortcut: Option<SharedString>,
    /// Disables activation.
    pub disabled: bool,
    /// Optional accessible label override.
    pub accessibility_label: Option<SharedString>,
    /// Optional Windows UIA `AutomationId`.
    pub accessibility_id: Option<SharedString>,
    command: Option<CommandBinding>,
    on_click: Option<ClickHandler>,
}

impl CommandBarButtonItem {
    /// Creates a new enabled [`CommandBarButtonItem`].
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            description: None,
            icon: None,
            shortcut: None,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
            command: None,
            on_click: None,
        }
    }

    /// Creates a new [`CommandBarButtonItem`] bound to a [`XamlUICommand`].
    pub fn from_command(id: impl Into<SharedString>, command: XamlUICommand) -> Self {
        Self {
            id: id.into(),
            label: command.label_text().clone(),
            description: command.description_text().cloned(),
            icon: command.icon_name(),
            shortcut: command.accelerator().cloned(),
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
            command: Some(CommandBinding::Xaml(command)),
            on_click: None,
        }
    }

    /// Creates a new [`CommandBarButtonItem`] bound to a localized [`StandardUICommand`].
    pub fn from_standard_command(id: impl Into<SharedString>, command: StandardUICommand) -> Self {
        Self {
            id: id.into(),
            label: SharedString::default(),
            description: None,
            icon: None,
            shortcut: None,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
            command: Some(CommandBinding::Standard(command)),
            on_click: None,
        }
    }

    /// Binds a [`XamlUICommand`] to this command bar button item.
    pub fn command(mut self, command: XamlUICommand) -> Self {
        self.command = Some(CommandBinding::Xaml(command));
        self
    }

    /// Binds a localized [`StandardUICommand`] to this command bar button item.
    pub fn standard_command(mut self, command: StandardUICommand) -> Self {
        self.command = Some(CommandBinding::Standard(command));
        self
    }

    /// Sets an accessible description for this command.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets the Fluent icon.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets an optional keyboard shortcut hint shown in overflow/secondary menus.
    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Disables this command.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Overrides the accessible label.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId`.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Registers an activation callback.
    pub fn on_click(mut self, callback: impl Fn(&(), &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(callback));
        self
    }

    fn resolved_parts(
        &self,
        strings: &WinUiStrings,
        cx: &App,
    ) -> (
        SharedString,
        Option<SharedString>,
        Option<IconName>,
        Option<SharedString>,
        bool,
        Option<XamlUICommand>,
    ) {
        let cmd = self.command.as_ref().map(|c| c.resolve(strings));
        let label = if !self.label.is_empty() {
            self.label.clone()
        } else {
            cmd.as_ref()
                .map(|c| c.label_text().clone())
                .unwrap_or_default()
        };
        let description = self
            .description
            .clone()
            .or_else(|| cmd.as_ref().and_then(|c| c.description_text().cloned()));
        let icon = self
            .icon
            .or_else(|| cmd.as_ref().and_then(XamlUICommand::icon_name));
        let shortcut = self
            .shortcut
            .clone()
            .or_else(|| cmd.as_ref().and_then(|c| c.accelerator().cloned()));
        let can_exec = cmd.as_ref().is_none_or(|c| c.is_executable(cx));
        (label, description, icon, shortcut, can_exec, cmd)
    }
}

/// Toggle command hosted in [`CommandBar`] or [`CommandBarFlyout`].
#[derive(Clone)]
pub struct CommandBarToggleItem {
    /// Stable command identifier.
    pub id: SharedString,
    /// Command label.
    pub label: SharedString,
    /// Optional Fluent icon.
    pub icon: Option<IconName>,
    /// Controlled checked state.
    pub checked: bool,
    /// Disables interaction.
    pub disabled: bool,
    /// Optional accessible label override.
    pub accessibility_label: Option<SharedString>,
    /// Optional Windows UIA `AutomationId`.
    pub accessibility_id: Option<SharedString>,
    on_change: Option<ToggleHandler>,
}

impl CommandBarToggleItem {
    /// Creates a new unchecked [`CommandBarToggleItem`].
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            checked: false,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
            on_change: None,
        }
    }

    /// Sets the Fluent icon.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets the controlled checked state.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Disables this toggle command.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Overrides the accessible label.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId`.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Registers a controlled toggle callback.
    pub fn on_change(mut self, callback: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(callback));
        self
    }
}

/// Command entry accepted by [`CommandBar`] and [`CommandBarFlyout`].
#[derive(Clone)]
pub enum CommandBarItem {
    /// Action button command.
    Button(CommandBarButtonItem),
    /// Toggle button command.
    Toggle(CommandBarToggleItem),
    /// Arbitrary custom control hosted inside an [`AppBarElementContainer`].
    Element(AppBarElementContainer),
    /// Visual separator.
    Separator,
}

impl CommandBarItem {
    /// Shorthand for [`CommandBarItem::Button`].
    pub fn button(item: CommandBarButtonItem) -> Self {
        Self::Button(item)
    }

    /// Shorthand for creating a [`CommandBarItem::Button`] bound to a [`XamlUICommand`].
    pub fn command(id: impl Into<SharedString>, command: XamlUICommand) -> Self {
        Self::Button(CommandBarButtonItem::from_command(id, command))
    }

    /// Shorthand for creating a [`CommandBarItem::Button`] bound to a localized
    /// [`StandardUICommand`].
    pub fn standard_command(id: impl Into<SharedString>, command: StandardUICommand) -> Self {
        Self::Button(CommandBarButtonItem::from_standard_command(id, command))
    }

    /// Shorthand for [`CommandBarItem::Toggle`].
    pub fn toggle(item: CommandBarToggleItem) -> Self {
        Self::Toggle(item)
    }

    /// Shorthand for [`CommandBarItem::Element`].
    pub fn element(container: AppBarElementContainer) -> Self {
        Self::Element(container)
    }

    /// Shorthand for [`CommandBarItem::Separator`].
    pub fn separator() -> Self {
        Self::Separator
    }

    fn estimated_primary_width_px(
        &self,
        label_position: DefaultLabelPosition,
        dense: bool,
        strings: &WinUiStrings,
        cx: &App,
    ) -> f32 {
        match self {
            Self::Separator => 9.0,
            Self::Element(container) => container.estimated_width_px(),
            Self::Button(btn) => {
                let (label, _, icon, _, _, _) = btn.resolved_parts(strings, cx);
                estimate_app_bar_button_width(label.as_ref(), icon.is_some(), label_position, dense)
            }
            Self::Toggle(toggle) => estimate_app_bar_button_width(
                toggle.label.as_ref(),
                toggle.icon.is_some(),
                label_position,
                dense,
            ),
        }
    }
}

fn estimate_app_bar_button_width(
    label: &str,
    has_icon: bool,
    label_position: DefaultLabelPosition,
    dense: bool,
) -> f32 {
    let chars = label.chars().count() as f32;
    match label_position {
        DefaultLabelPosition::Collapsed => {
            if has_icon {
                if dense { 32.0 } else { 38.0 }
            } else {
                (chars * 6.5 + 12.0).max(if dense { 32.0 } else { 38.0 })
            }
        }
        DefaultLabelPosition::Bottom => {
            let min_w = if dense { 46.0 } else { 56.0 };
            let pad = if dense { 12.0 } else { 16.0 };
            (chars * 6.5 + pad).max(min_w)
        }
        DefaultLabelPosition::Right => {
            let icon_w = if has_icon { 22.0 } else { 0.0 };
            let pad = if dense { 16.0 } else { 20.0 };
            icon_w + chars * 7.5 + pad
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_secondary_menu_items(
    prefix: &str,
    a11y_prefix: &str,
    items: &[CommandBarItem],
    parent_disabled: bool,
    theme: &WinUiTheme,
    strings: &WinUiStrings,
    direction: Direction,
    on_close: Option<WindowCallback>,
    window: &mut Window,
    cx: &mut App,
) -> Vec<AnyElement> {
    let divider = resolve_color_role(ColorRole::DividerStrokeDefault, theme);
    let hover_bg = resolve_color_role(ColorRole::SubtleFillSecondary, theme);
    let active_bg = resolve_color_role(ColorRole::SubtleFillTertiary, theme);
    let row_h = px(if theme.layout.density == Density::Compact {
        28.0
    } else {
        32.0
    });

    items
        .iter()
        .enumerate()
        .map(|(ix, item)| match item {
            CommandBarItem::Separator => div()
                .id(ElementId::Name(format!("{prefix}-sep-{ix}").into()))
                .w_full()
                .h(px(1.0))
                .my(px(3.0))
                .bg(divider)
                .into_any_element(),
            CommandBarItem::Element(container) => div()
                .id(ElementId::Name(format!("{prefix}-el-{ix}").into()))
                .w_full()
                .px(px(6.0))
                .py(px(2.0))
                .child(
                    container
                        .clone()
                        .into_element_with_disabled(parent_disabled, window, cx),
                )
                .into_any_element(),
            CommandBarItem::Button(btn) => {
                let (
                    resolved_label,
                    resolved_desc,
                    resolved_icon,
                    resolved_shortcut,
                    can_exec,
                    cmd,
                ) = btn.resolved_parts(strings, cx);
                let disabled = parent_disabled || btn.disabled || !can_exec;
                let fg_role = if disabled {
                    ColorRole::TextFillDisabled
                } else {
                    ColorRole::TextFillPrimary
                };
                let label = btn
                    .accessibility_label
                    .clone()
                    .unwrap_or_else(|| resolved_label.clone());
                let a11y_id = btn
                    .accessibility_id
                    .clone()
                    .unwrap_or_else(|| SharedString::from(format!("{a11y_prefix}.{}", btn.id)));

                let mut row = apply_a11y(
                    div()
                        .id(ElementId::Name(format!("{prefix}-sec-{}", btn.id).into()))
                        .test_support(),
                    Role::MenuItem,
                    Some(label),
                    resolved_desc,
                    Some(a11y_id),
                )
                .w_full()
                .h(row_h)
                .px(px(10.0))
                .rounded(px(4.0))
                .items_center()
                .justify_between()
                .gap(px(12.0));

                if let Some(shortcut) = &resolved_shortcut {
                    row = row.aria_keyshortcuts(shortcut.clone());
                }
                row = row_for_direction(row, direction);

                let mut leading = row_for_direction(div().items_center().gap(px(8.0)), direction);
                if let Some(icon) = resolved_icon {
                    leading = leading.child(Icon::new(icon).size(px(14.0)).color_spec(fg_role));
                }
                leading = leading.child(
                    TextBlock::new(resolved_label)
                        .type_role(TypeRole::Body)
                        .color(fg_role),
                );
                row = row.child(leading);

                if let Some(shortcut) = &resolved_shortcut {
                    row = row.child(
                        TextBlock::new(shortcut.clone())
                            .type_role(TypeRole::Caption)
                            .color(if disabled {
                                ColorRole::TextFillDisabled
                            } else {
                                ColorRole::TextFillSecondary
                            }),
                    );
                }

                if !disabled {
                    let on_click = btn.on_click.clone();
                    let cmd_exec = cmd;
                    let invoke: ClickHandler = Rc::new(move |ev, window, cx| {
                        if let Some(cmd) = cmd_exec.as_ref() {
                            cmd.execute(window, cx);
                        }
                        if let Some(cb) = on_click.as_ref() {
                            cb(ev, window, cx);
                        }
                    });
                    let on_click = invoke.clone();
                    let on_click_a11y = invoke.clone();
                    let on_click_key = invoke;
                    let close = on_close.clone();
                    let close_a11y = close.clone();
                    let close_key = close.clone();
                    row = row
                        .focusable()
                        .cursor_pointer()
                        .hover(move |s| s.bg(hover_bg))
                        .active(move |s| s.bg(active_bg))
                        .on_click(move |_, window, cx| {
                            cx.stop_propagation();
                            on_click(&(), window, cx);
                            if let Some(close) = close.as_ref() {
                                close(window, cx);
                            }
                            window.refresh();
                        })
                        .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                            on_click_a11y(&(), window, cx);
                            if let Some(close) = close_a11y.as_ref() {
                                close(window, cx);
                            }
                            window.refresh();
                        })
                        .on_key_down(move |event: &KeyDownEvent, window, cx| {
                            if is_activation_key(event.keystroke.key.as_str()) {
                                on_click_key(&(), window, cx);
                                if let Some(close) = close_key.as_ref() {
                                    close(window, cx);
                                }
                                window.refresh();
                                cx.stop_propagation();
                            }
                        });
                }

                row.a11y_disabled(disabled).into_any_element()
            }
            CommandBarItem::Toggle(toggle) => {
                let disabled = parent_disabled || toggle.disabled;
                let fg_role = if disabled {
                    ColorRole::TextFillDisabled
                } else {
                    ColorRole::TextFillPrimary
                };
                let label = toggle
                    .accessibility_label
                    .clone()
                    .unwrap_or_else(|| toggle.label.clone());
                let a11y_id = toggle
                    .accessibility_id
                    .clone()
                    .unwrap_or_else(|| SharedString::from(format!("{a11y_prefix}.{}", toggle.id)));

                let mut row = apply_a11y(
                    div()
                        .id(ElementId::Name(
                            format!("{prefix}-sectog-{}", toggle.id).into(),
                        ))
                        .test_support(),
                    Role::MenuItem,
                    Some(label),
                    None,
                    Some(a11y_id),
                )
                .aria_toggled(if toggle.checked {
                    Toggled::True
                } else {
                    Toggled::False
                })
                .w_full()
                .h(row_h)
                .px(px(10.0))
                .rounded(px(4.0))
                .items_center()
                .justify_between()
                .gap(px(12.0));

                row = row_for_direction(row, direction);

                let mut leading = row_for_direction(div().items_center().gap(px(8.0)), direction);
                leading = leading.child(if toggle.checked {
                    Icon::new(IconName::Checkmark)
                        .size(px(14.0))
                        .color_spec(if disabled {
                            ColorRole::TextFillDisabled
                        } else {
                            ColorRole::AccentTextFillPrimary
                        })
                        .into_any_element()
                } else if let Some(icon) = toggle.icon {
                    Icon::new(icon)
                        .size(px(14.0))
                        .color_spec(fg_role)
                        .into_any_element()
                } else {
                    div().size(px(14.0)).into_any_element()
                });
                leading = leading.child(
                    TextBlock::new(toggle.label.clone())
                        .type_role(TypeRole::Body)
                        .color(fg_role),
                );
                row = row.child(leading);

                if !disabled {
                    let next = !toggle.checked;
                    let on_change = toggle.on_change.clone();
                    let on_change_a11y = on_change.clone();
                    let on_change_key = on_change.clone();
                    let close = on_close.clone();
                    let close_a11y = close.clone();
                    let close_key = close.clone();
                    row = row
                        .focusable()
                        .cursor_pointer()
                        .hover(move |s| s.bg(hover_bg))
                        .active(move |s| s.bg(active_bg))
                        .on_click(move |_, window, cx| {
                            cx.stop_propagation();
                            if let Some(cb) = on_change.as_ref() {
                                cb(&next, window, cx);
                            }
                            if let Some(close) = close.as_ref() {
                                close(window, cx);
                            }
                            window.refresh();
                        })
                        .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                            if let Some(cb) = on_change_a11y.as_ref() {
                                cb(&next, window, cx);
                            }
                            if let Some(close) = close_a11y.as_ref() {
                                close(window, cx);
                            }
                            window.refresh();
                        })
                        .on_key_down(move |event: &KeyDownEvent, window, cx| {
                            if is_activation_key(event.keystroke.key.as_str()) {
                                if let Some(cb) = on_change_key.as_ref() {
                                    cb(&next, window, cx);
                                }
                                if let Some(close) = close_key.as_ref() {
                                    close(window, cx);
                                }
                                window.refresh();
                                cx.stop_propagation();
                            }
                        });
                }

                row.a11y_disabled(disabled).into_any_element()
            }
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn render_primary_item(
    prefix: &str,
    a11y_prefix: &str,
    item: &CommandBarItem,
    label_position: DefaultLabelPosition,
    parent_disabled: bool,
    strings: &WinUiStrings,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    match item {
        CommandBarItem::Separator => AppBarSeparator::new()
            .compact(label_position == DefaultLabelPosition::Collapsed)
            .into_any_element(),
        CommandBarItem::Element(container) => container
            .clone()
            .is_compact(label_position == DefaultLabelPosition::Collapsed)
            .into_element_with_disabled(parent_disabled, window, cx),
        CommandBarItem::Button(btn) => {
            let (resolved_label, resolved_desc, resolved_icon, resolved_shortcut, can_exec, cmd) =
                btn.resolved_parts(strings, cx);
            let mut el = AppBarButton::new(
                ElementId::Name(format!("{prefix}-btn-{}", btn.id).into()),
                resolved_label.clone(),
            )
            .label_position(label_position)
            .disabled(parent_disabled || btn.disabled || !can_exec)
            .accessibility_label(
                btn.accessibility_label
                    .clone()
                    .unwrap_or_else(|| resolved_label.clone()),
            )
            .accessibility_id(
                btn.accessibility_id
                    .clone()
                    .unwrap_or_else(|| SharedString::from(format!("{a11y_prefix}.{}", btn.id))),
            );
            if let Some(desc) = resolved_desc {
                el = el.description(desc);
            }
            if let Some(icon) = resolved_icon {
                el = el.icon(icon);
            }
            if let Some(shortcut) = resolved_shortcut {
                el = el.keyboard_accelerator(shortcut);
            }
            if cmd.is_some() || btn.on_click.is_some() {
                let explicit_cb = btn.on_click.clone();
                el = el.on_click(move |ev, window, cx| {
                    if let Some(cmd) = cmd.as_ref() {
                        cmd.execute(window, cx);
                    }
                    if let Some(cb) = explicit_cb.as_ref() {
                        cb(ev, window, cx);
                    }
                });
            }
            el.into_any_element()
        }
        CommandBarItem::Toggle(toggle) => {
            let mut el = AppBarToggleButton::new(
                ElementId::Name(format!("{prefix}-tog-{}", toggle.id).into()),
                toggle.label.clone(),
            )
            .checked(toggle.checked)
            .label_position(label_position)
            .disabled(parent_disabled || toggle.disabled)
            .accessibility_label(
                toggle
                    .accessibility_label
                    .clone()
                    .unwrap_or_else(|| toggle.label.clone()),
            )
            .accessibility_id(
                toggle
                    .accessibility_id
                    .clone()
                    .unwrap_or_else(|| SharedString::from(format!("{a11y_prefix}.{}", toggle.id))),
            );
            if let Some(icon) = toggle.icon {
                el = el.icon(icon);
            }
            if let Some(cb) = &toggle.on_change {
                let cb = cb.clone();
                el = el.on_change(move |checked, window, cx| cb(checked, window, cx));
            }
            el.into_any_element()
        }
    }
}

#[derive(Clone, Debug, Default)]
struct CommandBarState {
    open: bool,
    measured_toolbar_width: Option<f32>,
    measured_content_width: Option<f32>,
}

/// Horizontal chrome of the [`CommandBar`] toolbar: `px(8)` padding on both sides + 1px border.
const COMMAND_BAR_CHROME_WIDTH: f32 = 18.0;
/// Gap between the leading content slot (or its empty placeholder) and the command group.
const COMMAND_BAR_GROUP_GAP: f32 = 8.0;

/// Width available to the primary command strip (including the `...` button slot) given the
/// measured toolbar width and the leading content's intrinsic width.
fn primary_strip_budget(toolbar_width: f32, content_width: f32) -> f32 {
    (toolbar_width - COMMAND_BAR_CHROME_WIDTH - COMMAND_BAR_GROUP_GAP - content_width).max(0.0)
}

/// Computes the count of leading primary commands that fit inside `available_width` alongside
/// an optional `max_visible_primary` cap.
#[allow(clippy::too_many_arguments)]
fn partition_primary_commands(
    primary_commands: Vec<CommandBarItem>,
    max_visible_primary: Option<usize>,
    available_width: Option<f32>,
    has_secondary: bool,
    label_position: DefaultLabelPosition,
    dense: bool,
    strings: &WinUiStrings,
    cx: &App,
) -> (Vec<CommandBarItem>, Vec<CommandBarItem>) {
    let mut visible_primary: Vec<CommandBarItem> = Vec::new();
    let mut overflowed_primary: Vec<CommandBarItem> = Vec::new();

    // First check if all items fit without reserving space for an overflow button when no
    // secondary commands or explicit cap force one.
    let item_widths: Vec<f32> = primary_commands
        .iter()
        .map(|item| item.estimated_primary_width_px(label_position, dense, strings, cx))
        .collect();
    let item_gap = 2.0_f32;
    let total_width: f32 = item_widths.iter().sum::<f32>()
        + item_gap * (primary_commands.len().saturating_sub(1) as f32);

    let needs_overflow_slot = has_secondary
        || max_visible_primary.is_some()
        || label_position == DefaultLabelPosition::Collapsed
        || available_width.is_some_and(|w| total_width > w);

    let budget = available_width.map(|w| {
        if needs_overflow_slot {
            (w - 40.0).max(0.0)
        } else {
            w.max(0.0)
        }
    });

    let mut used_width = 0.0_f32;
    let mut action_count = 0usize;
    let mut overflowing = false;

    for (item, width) in primary_commands.into_iter().zip(item_widths) {
        let next_used = if visible_primary.is_empty() {
            width
        } else {
            used_width + item_gap + width
        };
        let exceeds_count = max_visible_primary
            .is_some_and(|max| !matches!(item, CommandBarItem::Separator) && action_count >= max);
        let exceeds_width = budget.is_some_and(|b| !visible_primary.is_empty() && next_used > b);

        if overflowing || exceeds_count || exceeds_width {
            overflowing = true;
            if !matches!(item, CommandBarItem::Separator) {
                overflowed_primary.push(item);
            }
        } else {
            if !matches!(item, CommandBarItem::Separator) {
                action_count += 1;
            }
            used_width = next_used;
            visible_primary.push(item);
        }
    }

    // Trim trailing separator from the visible primary strip if the following items overflowed.
    while matches!(visible_primary.last(), Some(CommandBarItem::Separator))
        && !overflowed_primary.is_empty()
    {
        visible_primary.pop();
    }

    (visible_primary, overflowed_primary)
}

/// WinUI 3 `CommandBar` hosting primary toolbar commands (`DefaultLabelPosition::{Bottom, Right, Collapsed}`),
/// custom [`AppBarElementContainer`] controls, dynamic width-measured overflow, and `is_open`
/// label expansion + secondary `...` Acrylic popover.
#[derive(IntoElement)]
pub struct CommandBar {
    id: ElementId,
    content: Option<AnyElement>,
    primary_commands: Vec<CommandBarItem>,
    secondary_commands: Vec<CommandBarItem>,
    default_label_position: DefaultLabelPosition,
    max_visible_primary: Option<usize>,
    is_dynamic_overflow_enabled: bool,
    overflow_open: Option<bool>,
    overflow_button_label: Option<SharedString>,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_overflow_open_change: Option<OpenChangeHandler>,
}

impl CommandBar {
    /// Creates a new [`CommandBar`] with [`DefaultLabelPosition::Bottom`] and dynamic overflow
    /// enabled.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            content: None,
            primary_commands: Vec::new(),
            secondary_commands: Vec::new(),
            default_label_position: DefaultLabelPosition::Bottom,
            max_visible_primary: None,
            is_dynamic_overflow_enabled: true,
            overflow_open: None,
            overflow_button_label: None,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
            on_overflow_open_change: None,
        }
    }

    /// Sets optional leading content displayed on the start side of the command bar (`CommandBar.Content`).
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Appends one primary command.
    pub fn primary_command(mut self, item: CommandBarItem) -> Self {
        self.primary_commands.push(item);
        self
    }

    /// Appends multiple primary commands.
    pub fn primary_commands(mut self, items: impl IntoIterator<Item = CommandBarItem>) -> Self {
        self.primary_commands.extend(items);
        self
    }

    /// Appends one secondary command shown inside the `...` overflow popover.
    pub fn secondary_command(mut self, item: CommandBarItem) -> Self {
        self.secondary_commands.push(item);
        self
    }

    /// Appends multiple secondary commands shown inside the `...` overflow popover.
    pub fn secondary_commands(mut self, items: impl IntoIterator<Item = CommandBarItem>) -> Self {
        self.secondary_commands.extend(items);
        self
    }

    /// Sets [`DefaultLabelPosition`] (`Bottom`, `Right`, or `Collapsed`).
    pub fn default_label_position(mut self, position: DefaultLabelPosition) -> Self {
        self.default_label_position = position;
        self
    }

    /// Caps visible primary commands; excess primary commands overflow automatically into the `...` menu.
    pub fn max_visible_primary(mut self, max: usize) -> Self {
        self.max_visible_primary = Some(max);
        self
    }

    /// Enables or disables responsive width-measured overflow calculation (default `true`).
    pub fn is_dynamic_overflow_enabled(mut self, enabled: bool) -> Self {
        self.is_dynamic_overflow_enabled = enabled;
        self
    }

    /// Controls WinUI 3 `CommandBar.IsOpen`: when `true`, expands collapsed primary button labels
    /// and reveals the secondary/overflow `...` menu. When omitted, managed internally.
    pub fn is_open(mut self, open: bool) -> Self {
        self.overflow_open = Some(open);
        self
    }

    /// Controls whether the `...` overflow popover is open (equivalent to [`Self::is_open`]).
    pub fn overflow_open(mut self, open: bool) -> Self {
        self.overflow_open = Some(open);
        self
    }

    /// Overrides the accessible name of the `...` overflow button.
    pub fn overflow_button_label(mut self, label: impl Into<SharedString>) -> Self {
        self.overflow_button_label = Some(label.into());
        self
    }

    /// Disables all commands in this command bar.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the accessible label for the toolbar.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` prefix for the toolbar and its commands.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Registers a callback invoked when `is_open` / the `...` overflow menu opens or closes.
    pub fn on_is_open_change(
        mut self,
        callback: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_overflow_open_change = Some(Rc::new(callback));
        self
    }

    /// Registers a callback invoked when the `...` overflow menu opens or closes.
    pub fn on_overflow_open_change(
        mut self,
        callback: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_overflow_open_change = Some(Rc::new(callback));
        self
    }
}

impl RenderOnce for CommandBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let strings = current_winui_strings(window, cx);
        let direction = theme.layout.direction;
        let dense = theme.layout.density == Density::Compact;
        let card_bg = resolve_color_role(ColorRole::CardBackgroundFillDefault, &theme);
        let card_border = resolve_color_role(ColorRole::CardStrokeDefault, &theme);
        let hover_bg = resolve_color_role(ColorRole::SubtleFillSecondary, &theme);
        let active_bg = resolve_color_role(ColorRole::SubtleFillTertiary, &theme);

        let id_prefix = self
            .accessibility_id
            .clone()
            .unwrap_or_else(|| SharedString::from(format!("{}", self.id)));

        let cb_state = window.use_keyed_state(
            ElementId::Name(format!("{}-cb-state", self.id).into()),
            cx,
            |_, _| CommandBarState::default(),
        );
        let controlled = self.overflow_open.is_some();
        let snapshot = cb_state.read(cx).clone();
        let is_open = self.overflow_open.unwrap_or(snapshot.open);

        let set_open: BoolSetter = {
            let cb_state = cb_state.clone();
            let on_change = self.on_overflow_open_change.clone();
            Rc::new(move |next, window, cx| {
                if !controlled {
                    cb_state.update(cx, |s, cx| {
                        s.open = next;
                        cx.notify();
                    });
                }
                if let Some(cb) = on_change.as_ref() {
                    cb(&next, window, cx);
                }
                window.refresh();
            })
        };

        // WinUI 3 `IsOpen` expands collapsed primary command labels to `Bottom`.
        let effective_label_position =
            if is_open && self.default_label_position == DefaultLabelPosition::Collapsed {
                DefaultLabelPosition::Bottom
            } else {
                self.default_label_position
            };

        let available_primary_width = if self.is_dynamic_overflow_enabled {
            snapshot.measured_toolbar_width.map(|toolbar_w| {
                // `measured_content_width` is the leading content's *intrinsic* width (see the
                // content observer below), never the flex-grown slot, so space freed by
                // overflowing commands is handed back to the primary strip on the next frame.
                let content_w = if self.content.is_some() {
                    snapshot.measured_content_width.unwrap_or(0.0)
                } else {
                    0.0
                };
                primary_strip_budget(toolbar_w, content_w)
            })
        } else {
            None
        };

        let (visible_primary, overflowed_primary) = partition_primary_commands(
            self.primary_commands,
            self.max_visible_primary,
            available_primary_width,
            !self.secondary_commands.is_empty(),
            effective_label_position,
            dense,
            &strings,
            cx,
        );

        let mut overflow_items = overflowed_primary;
        if !overflow_items.is_empty() && !self.secondary_commands.is_empty() {
            overflow_items.push(CommandBarItem::Separator);
        }
        overflow_items.extend(self.secondary_commands);

        let show_more_button = !overflow_items.is_empty()
            || (self.default_label_position == DefaultLabelPosition::Collapsed
                && !visible_primary.is_empty());

        let mut primary_strip =
            row_for_direction(div().items_center().gap(px(2.0)).flex_shrink_0(), direction);
        for item in &visible_primary {
            primary_strip = primary_strip.child(render_primary_item(
                &format!("{}", self.id),
                &id_prefix,
                item,
                effective_label_position,
                self.disabled,
                &strings,
                window,
                cx,
            ));
        }

        let overflow_control = if show_more_button {
            let overflow_focus = window
                .use_keyed_state(
                    ElementId::Name(format!("{}-overflow-focus", self.id).into()),
                    cx,
                    |_, cx| cx.focus_handle(),
                )
                .read(cx)
                .clone();
            let focus_visible = !self.disabled && is_keyboard_focused(&overflow_focus, window);
            let colors = ControlColors::subtle(&theme, false, false, self.disabled);
            let btn_label = self
                .overflow_button_label
                .unwrap_or_else(|| SharedString::from(strings.more_actions.as_ref().to_owned()));

            let mut more_btn = apply_a11y(
                div()
                    .id(ElementId::Name(format!("{}-more-btn", self.id).into()))
                    .test_support(),
                Role::Button,
                Some(btn_label),
                None,
                Some(SharedString::from(format!("{id_prefix}.overflow"))),
            )
            .aria_expanded(is_open)
            .relative()
            .w(px(36.0))
            .h(px(theme.layout.metrics().control_height))
            .rounded(px(4.0))
            .bg(if is_open { hover_bg } else { colors.background })
            .text_color(colors.foreground)
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .child(Icon::new(IconName::MoreHorizontal).size(px(16.0)));

            if !self.disabled {
                let set_click = set_open.clone();
                let set_a11y = set_open.clone();
                let set_expand = set_open.clone();
                let set_collapse = set_open.clone();
                let set_key = set_open.clone();
                more_btn = more_btn
                    .track_focus(&overflow_focus)
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover_bg))
                    .active(move |s| s.bg(active_bg))
                    .on_click(move |_, window, cx| {
                        cx.stop_propagation();
                        set_click(!is_open, window, cx);
                    })
                    .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                        set_a11y(!is_open, window, cx);
                    })
                    .on_a11y_action(AccessibleAction::Expand, move |_, window, cx| {
                        set_expand(true, window, cx);
                    })
                    .on_a11y_action(AccessibleAction::Collapse, move |_, window, cx| {
                        set_collapse(false, window, cx);
                    })
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        let key = event.keystroke.key.as_str();
                        if key == "escape" && is_open {
                            set_key(false, window, cx);
                            cx.stop_propagation();
                        } else if is_activation_key(key) {
                            set_key(!is_open, window, cx);
                            cx.stop_propagation();
                        }
                    });
            }
            if let Some(overlay) = focus_visual_overlay(focus_visible, px(4.0), &theme) {
                more_btn = more_btn.child(overlay);
            }

            let mut popup = Popup::new(
                ElementId::Name(format!("{}-overflow-popup", self.id).into()),
                more_btn.a11y_disabled(self.disabled),
            )
            .anchor(logical_anchor(Anchor::TopRight, direction))
            .offset(px(4.0));

            if is_open && !self.disabled && !overflow_items.is_empty() {
                let close_cb: WindowCallback = {
                    let set_open = set_open.clone();
                    Rc::new(move |window, cx| set_open(false, window, cx))
                };
                let dismiss_out = set_open.clone();
                let dismiss_esc = set_open.clone();
                let rows = render_secondary_menu_items(
                    &format!("{}-ovf", self.id),
                    &format!("{id_prefix}.overflow"),
                    &overflow_items,
                    self.disabled,
                    &theme,
                    &strings,
                    direction,
                    Some(close_cb),
                    window,
                    cx,
                );
                let mut menu = apply_a11y(
                    div()
                        .id(ElementId::Name(format!("{}-overflow-menu", self.id).into()))
                        .test_support(),
                    Role::Menu,
                    Some(SharedString::from(strings.more_actions.as_ref().to_owned())),
                    None,
                    Some(SharedString::from(format!("{id_prefix}.overflow.menu"))),
                )
                .occlude()
                .min_w(px(184.0))
                .flex()
                .flex_col()
                .gap(px(2.0))
                .on_mouse_down_out(move |_, window, cx| {
                    dismiss_out(false, window, cx);
                })
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if event.keystroke.key.as_str() == "escape" {
                        dismiss_esc(false, window, cx);
                        cx.stop_propagation();
                    }
                })
                .children(rows);
                menu = fluent_menu_surface(menu, &theme, window);
                popup = popup.content(ThemeScope::inherit(menu, window, cx));
            }
            Some(popup)
        } else {
            None
        };

        // Responsive width observer for dynamic primary overflow.
        let state_measure = cb_state.clone();
        let width_observer = canvas(
            move |bounds, window, cx| {
                let width = f32::from(bounds.size.width);
                if width > 0.0 {
                    let prev = state_measure.read(cx).measured_toolbar_width;
                    if prev.is_none_or(|p| (p - width).abs() > 1.0) {
                        state_measure.update(cx, |s, _| {
                            s.measured_toolbar_width = Some(width);
                        });
                        window.request_animation_frame();
                    }
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0();

        let mut toolbar = Toolbar::new(self.id)
            .axis(Axis::Horizontal)
            .disabled(self.disabled)
            .relative()
            .w_full()
            .px(px(8.0))
            .py(px(4.0))
            .rounded(px(4.0))
            .bg(card_bg)
            .border_1()
            .border_color(card_border)
            .items_center()
            .justify_between()
            .gap(px(8.0));

        if let Some(label) = self.accessibility_label {
            toolbar = toolbar.aria_label(label);
        }
        if let Some(a11y_id) = self.accessibility_id {
            toolbar = toolbar.accessibility_id(a11y_id);
        }

        let right_group =
            row_for_direction(div().items_center().gap(px(4.0)).flex_shrink_0(), direction)
                .child(primary_strip)
                .children(overflow_control);

        toolbar = row_for_direction(toolbar, direction).child(width_observer);
        if let Some(content) = self.content {
            let state_content_measure = cb_state;
            let content_observer = canvas(
                move |bounds, window, cx| {
                    let width = f32::from(bounds.size.width);
                    if width > 0.0 {
                        let prev = state_content_measure.read(cx).measured_content_width;
                        if prev.is_none_or(|p| (p - width).abs() > 1.0) {
                            state_content_measure.update(cx, |s, _| {
                                s.measured_content_width = Some(width);
                            });
                            window.request_animation_frame();
                        }
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0();
            // The outer slot grows to fill the bar, but the observer measures an inner
            // non-growing wrapper: measuring the flex-grown slot would feed the free space
            // back into the content width and ratchet every primary command into overflow.
            toolbar = toolbar.child(
                row_for_direction(div(), direction)
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .child(
                        div()
                            .relative()
                            .flex_none()
                            .child(content_observer)
                            .child(content),
                    ),
            );
        } else {
            toolbar = toolbar.child(div());
        }
        toolbar.child(right_group)
    }
}

type FlyoutTriggerBuilder = Box<dyn FnOnce(bool, bool, BoolSetter) -> AnyElement>;

/// WinUI 3 `CommandBarFlyout` combining a compact horizontal command strip with an expandable
/// vertical menu inside an Acrylic elevated flyout (`OverlayCornerRadius` 8px).
#[derive(IntoElement)]
pub struct CommandBarFlyout {
    id: ElementId,
    trigger: Option<FlyoutTriggerBuilder>,
    primary_commands: Vec<CommandBarItem>,
    secondary_commands: Vec<CommandBarItem>,
    open: Option<bool>,
    always_expanded: bool,
    anchor: Anchor,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_open_change: Option<OpenChangeHandler>,
}

impl CommandBarFlyout {
    /// Creates a new [`CommandBarFlyout`].
    ///
    /// Supply `.trigger(...)` to anchor it as a deferred flyout popover, or omit `.trigger(...)`
    /// to render the flyout surface inline when `.open(true)`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            trigger: None,
            primary_commands: Vec::new(),
            secondary_commands: Vec::new(),
            open: None,
            always_expanded: false,
            anchor: Anchor::TopLeft,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
            on_open_change: None,
        }
    }

    /// Sets the anchor trigger element for deferred popup mode.
    ///
    /// The trigger is hosted inside an interactive `Role::Group` wrapper exposing
    /// `aria_expanded` and explicit `AccessibleAction::{Click, Expand, Collapse}` handlers so
    /// pointer, keyboard, and Windows UIA clients can all open and close the flyout without
    /// duplicating the inner trigger's `Role::Button` name.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        let trigger = trigger.into_any_element();
        let trigger_id = ElementId::Name(format!("{}-trigger", self.id).into());
        self.trigger = Some(Box::new(move |is_open, disabled, set_open| {
            let mut host = div()
                .id(trigger_id)
                .test_support()
                .role(Role::Group)
                .aria_expanded(is_open)
                .flex()
                .items_center();

            if !disabled {
                let on_click = set_open.clone();
                let on_a11y_click = set_open.clone();
                let on_expand = set_open.clone();
                let on_collapse = set_open.clone();
                let on_key = set_open;
                host = host
                    .cursor_pointer()
                    .on_click(move |_, window, cx| {
                        cx.stop_propagation();
                        on_click(!is_open, window, cx);
                    })
                    .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                        on_a11y_click(!is_open, window, cx);
                    })
                    .on_a11y_action(AccessibleAction::Expand, move |_, window, cx| {
                        if !is_open {
                            on_expand(true, window, cx);
                        }
                    })
                    .on_a11y_action(AccessibleAction::Collapse, move |_, window, cx| {
                        if is_open {
                            on_collapse(false, window, cx);
                        }
                    })
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        let key = event.keystroke.key.as_str();
                        if key == "escape" && is_open {
                            on_key(false, window, cx);
                            cx.stop_propagation();
                        } else if is_activation_key(key) {
                            on_key(!is_open, window, cx);
                            cx.stop_propagation();
                        }
                    });
            }

            host.child(trigger)
                .a11y_disabled(disabled)
                .into_any_element()
        }));
        self
    }

    /// Sets an interactive trigger element directly and attaches `aria_expanded`, click,
    /// keyboard, and `AccessibleAction::{Click, Expand, Collapse}` handlers onto it.
    pub fn trigger_interactive<T>(mut self, trigger: T) -> Self
    where
        T: StatefulInteractiveElement + IntoElement + 'static,
    {
        self.trigger = Some(Box::new(move |is_open, disabled, set_open| {
            let mut trigger = trigger.aria_expanded(is_open);
            if !disabled {
                let on_click = set_open.clone();
                let on_a11y_click = set_open.clone();
                let on_expand = set_open.clone();
                let on_collapse = set_open.clone();
                let on_key = set_open;
                trigger = trigger
                    .on_click(move |_, window, cx| {
                        cx.stop_propagation();
                        on_click(!is_open, window, cx);
                    })
                    .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                        on_a11y_click(!is_open, window, cx);
                    })
                    .on_a11y_action(AccessibleAction::Expand, move |_, window, cx| {
                        if !is_open {
                            on_expand(true, window, cx);
                        }
                    })
                    .on_a11y_action(AccessibleAction::Collapse, move |_, window, cx| {
                        if is_open {
                            on_collapse(false, window, cx);
                        }
                    })
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        let key = event.keystroke.key.as_str();
                        if key == "escape" && is_open {
                            on_key(false, window, cx);
                            cx.stop_propagation();
                        } else if is_activation_key(key) {
                            on_key(!is_open, window, cx);
                            cx.stop_propagation();
                        }
                    });
            }
            trigger.into_any_element()
        }));
        self
    }

    /// Appends one compact primary icon command.
    pub fn primary_command(mut self, item: CommandBarItem) -> Self {
        self.primary_commands.push(item);
        self
    }

    /// Appends multiple compact primary icon commands.
    pub fn primary_commands(mut self, items: impl IntoIterator<Item = CommandBarItem>) -> Self {
        self.primary_commands.extend(items);
        self
    }

    /// Appends one vertical secondary menu command.
    pub fn secondary_command(mut self, item: CommandBarItem) -> Self {
        self.secondary_commands.push(item);
        self
    }

    /// Appends multiple vertical secondary menu commands.
    pub fn secondary_commands(mut self, items: impl IntoIterator<Item = CommandBarItem>) -> Self {
        self.secondary_commands.extend(items);
        self
    }

    /// Sets the controlled open visibility of the flyout.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Expands the vertical secondary command list immediately when opened (default `false`, toggled by `...`).
    pub fn always_expanded(mut self, expanded: bool) -> Self {
        self.always_expanded = expanded;
        self
    }

    /// Sets the logical popup anchor relative to the trigger (mirrored in RTL).
    pub fn anchor(mut self, anchor: Anchor) -> Self {
        self.anchor = anchor;
        self
    }

    /// Disables commands inside the flyout.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the accessible label for the flyout surface.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` prefix for the flyout and its commands.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Registers a callback invoked when the flyout requests opening or closing.
    pub fn on_open_change(
        mut self,
        callback: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(callback));
        self
    }

    #[allow(clippy::too_many_arguments)]
    fn render_flyout_surface(
        &self,
        theme: &WinUiTheme,
        strings: &WinUiStrings,
        direction: Direction,
        expanded: bool,
        set_expanded: BoolSetter,
        close_cb: Option<WindowCallback>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let divider = resolve_color_role(ColorRole::DividerStrokeDefault, theme);
        let hover_bg = resolve_color_role(ColorRole::SubtleFillSecondary, theme);
        let id_prefix = self
            .accessibility_id
            .clone()
            .unwrap_or_else(|| SharedString::from(format!("{}", self.id)));

        let mut primary_bar = Toolbar::new(ElementId::Name(
            format!("{}-flyout-primary", self.id).into(),
        ))
        .axis(Axis::Horizontal)
        .disabled(self.disabled)
        .items_center()
        .gap(px(2.0));
        primary_bar = row_for_direction(primary_bar, direction);

        for item in &self.primary_commands {
            primary_bar = primary_bar.child(render_primary_item(
                &format!("{}-cbf", self.id),
                &format!("{id_prefix}.primary"),
                item,
                DefaultLabelPosition::Collapsed,
                self.disabled,
                strings,
                window,
                cx,
            ));
        }

        if !self.secondary_commands.is_empty() && !self.always_expanded {
            let more_colors = ControlColors::subtle(theme, false, false, self.disabled);
            let mut more_btn = apply_a11y(
                div()
                    .id(ElementId::Name(format!("{}-cbf-expand", self.id).into()))
                    .test_support(),
                Role::Button,
                Some(SharedString::from(strings.more_actions.as_ref().to_owned())),
                None,
                Some(SharedString::from(format!("{id_prefix}.expand"))),
            )
            .aria_expanded(expanded)
            .size(px(32.0))
            .rounded(px(4.0))
            .bg(if expanded {
                hover_bg
            } else {
                more_colors.background
            })
            .text_color(more_colors.foreground)
            .flex()
            .items_center()
            .justify_center()
            .child(Icon::new(IconName::MoreHorizontal).size(px(16.0)));

            if !self.disabled {
                let set_click = set_expanded.clone();
                let set_a11y = set_expanded.clone();
                let set_expand = set_expanded.clone();
                let set_collapse = set_expanded.clone();
                let set_key = set_expanded;
                more_btn = more_btn
                    .focusable()
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover_bg))
                    .on_click(move |_, window, cx| {
                        cx.stop_propagation();
                        set_click(!expanded, window, cx);
                    })
                    .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                        set_a11y(!expanded, window, cx);
                    })
                    .on_a11y_action(AccessibleAction::Expand, move |_, window, cx| {
                        set_expand(true, window, cx);
                    })
                    .on_a11y_action(AccessibleAction::Collapse, move |_, window, cx| {
                        set_collapse(false, window, cx);
                    })
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        if is_activation_key(event.keystroke.key.as_str()) {
                            set_key(!expanded, window, cx);
                            cx.stop_propagation();
                        }
                    });
            }
            primary_bar = primary_bar.child(more_btn.a11y_disabled(self.disabled));
        }

        let mut surface = apply_a11y(
            div()
                .id(ElementId::Name(format!("{}-cbf-surface", self.id).into()))
                .test_support(),
            Role::Menu,
            self.accessibility_label
                .clone()
                .or_else(|| Some(SharedString::from("Command bar flyout"))),
            None,
            Some(id_prefix.clone()),
        )
        .occlude()
        .min_w(px(188.0))
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(primary_bar);

        if (self.always_expanded || expanded) && !self.secondary_commands.is_empty() {
            let rows = render_secondary_menu_items(
                &format!("{}-cbf-sec", self.id),
                &format!("{id_prefix}.secondary"),
                &self.secondary_commands,
                self.disabled,
                theme,
                strings,
                direction,
                close_cb.clone(),
                window,
                cx,
            );
            surface = surface
                .child(div().w_full().h(px(1.0)).bg(divider))
                .child(div().flex().flex_col().gap(px(2.0)).children(rows));
        }

        if let Some(close_out) = close_cb {
            let close_esc = close_out.clone();
            surface = surface
                .on_mouse_down_out(move |_, window, cx| {
                    close_out(window, cx);
                })
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if event.keystroke.key.as_str() == "escape" {
                        close_esc(window, cx);
                        cx.stop_propagation();
                    }
                });
        }

        fluent_menu_surface(surface, theme, window).into_any_element()
    }
}

impl RenderOnce for CommandBarFlyout {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let strings = current_winui_strings(window, cx);
        let direction = theme.layout.direction;

        let expanded_state = window.use_keyed_state(
            ElementId::Name(format!("{}-cbf-expanded", self.id).into()),
            cx,
            |_, _| false,
        );
        let expanded = *expanded_state.read(cx);
        let set_expanded: BoolSetter = {
            let expanded_state = expanded_state.clone();
            Rc::new(move |next, window, cx| {
                expanded_state.update(cx, |s, cx| {
                    *s = next;
                    cx.notify();
                });
                window.refresh();
            })
        };

        let open_state = window.use_keyed_state(
            ElementId::Name(format!("{}-cbf-open", self.id).into()),
            cx,
            |_, _| false,
        );
        let controlled = self.open.is_some();
        let is_open = !self.disabled && self.open.unwrap_or_else(|| *open_state.read(cx));

        let set_open: BoolSetter = {
            let open_state = open_state.clone();
            let expanded_state = expanded_state.clone();
            let on_open_change = self.on_open_change.clone();
            Rc::new(move |next, window, cx| {
                if !next {
                    expanded_state.update(cx, |s, _| *s = false);
                }
                if !controlled {
                    open_state.update(cx, |s, cx| {
                        *s = next;
                        cx.notify();
                    });
                }
                if let Some(cb) = on_open_change.as_ref() {
                    cb(&next, window, cx);
                }
                window.refresh();
            })
        };

        let close_cb: Option<WindowCallback> = if !controlled || self.on_open_change.is_some() {
            let set_open = set_open.clone();
            Some(Rc::new(move |window, cx| set_open(false, window, cx)))
        } else {
            None
        };

        if let Some(trigger_builder) = self.trigger.take() {
            let trigger = trigger_builder(is_open, self.disabled, set_open);
            let mut popup = Popup::new(self.id.clone(), trigger)
                .anchor(logical_anchor(self.anchor, direction))
                .offset(px(6.0));
            if is_open {
                let surface = self.render_flyout_surface(
                    &theme,
                    &strings,
                    direction,
                    expanded,
                    set_expanded,
                    close_cb,
                    window,
                    cx,
                );
                popup = popup.content(ThemeScope::inherit(surface, window, cx));
            }
            popup.into_any_element()
        } else if is_open {
            self.render_flyout_surface(
                &theme,
                &strings,
                direction,
                expanded,
                set_expanded,
                close_cb,
                window,
                cx,
            )
        } else {
            div().id(self.id).into_any_element()
        }
    }
}
