//! WinUI 3 `CommandBar` (primary commands + automatic overflow `...` popover) and
//! `CommandBarFlyout` (compact horizontal command strip + vertical menu).

use std::rc::Rc;

use gpui::{
    AccessibleAction, Anchor, AnyElement, App, Axis, ElementId, InteractiveElement, IntoElement,
    KeyDownEvent, ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement,
    Styled, Toggled, Window, div, px,
};
use gpui_base::{Popup, TestSupportExt as _, Toolbar};
use gpui_winui_components::display::{Icon, TextBlock};
use gpui_winui_foundation::{
    A11yDisabledExt as _, ColorRole, ControlColors, Density, Direction, ThemeScope, TypeRole,
    WinUiTheme, current_winui_theme, logical_anchor, resolve_color_role,
};
use gpui_winui_icons::IconName;

use crate::{
    menus_toolbars::app_bar::{
        AppBarButton, AppBarSeparator, AppBarToggleButton, DefaultLabelPosition,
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
    /// Command label.
    pub label: SharedString,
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
    on_click: Option<ClickHandler>,
}

impl CommandBarButtonItem {
    /// Creates a new enabled [`CommandBarButtonItem`].
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            shortcut: None,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
            on_click: None,
        }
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
    /// Visual separator.
    Separator,
}

impl CommandBarItem {
    /// Shorthand for [`CommandBarItem::Button`].
    pub fn button(item: CommandBarButtonItem) -> Self {
        Self::Button(item)
    }

    /// Shorthand for [`CommandBarItem::Toggle`].
    pub fn toggle(item: CommandBarToggleItem) -> Self {
        Self::Toggle(item)
    }

    /// Shorthand for [`CommandBarItem::Separator`].
    pub fn separator() -> Self {
        Self::Separator
    }
}

#[allow(clippy::too_many_arguments)]
fn render_secondary_menu_items(
    prefix: &str,
    a11y_prefix: &str,
    items: &[CommandBarItem],
    parent_disabled: bool,
    theme: &WinUiTheme,
    direction: Direction,
    on_close: Option<WindowCallback>,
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
            CommandBarItem::Button(btn) => {
                let disabled = parent_disabled || btn.disabled;
                let fg_role = if disabled {
                    ColorRole::TextFillDisabled
                } else {
                    ColorRole::TextFillPrimary
                };
                let label = btn
                    .accessibility_label
                    .clone()
                    .unwrap_or_else(|| btn.label.clone());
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
                    None,
                    Some(a11y_id),
                )
                .w_full()
                .h(row_h)
                .px(px(10.0))
                .rounded(px(4.0))
                .items_center()
                .justify_between()
                .gap(px(12.0));

                if let Some(shortcut) = &btn.shortcut {
                    row = row.aria_keyshortcuts(shortcut.clone());
                }
                row = row_for_direction(row, direction);

                let mut leading = row_for_direction(div().items_center().gap(px(8.0)), direction);
                if let Some(icon) = btn.icon {
                    leading = leading.child(Icon::new(icon).size(px(14.0)).color_spec(fg_role));
                }
                leading = leading.child(
                    TextBlock::new(btn.label.clone())
                        .type_role(TypeRole::Body)
                        .color(fg_role),
                );
                row = row.child(leading);

                if let Some(shortcut) = &btn.shortcut {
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
                    let on_click_a11y = on_click.clone();
                    let on_click_key = on_click.clone();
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
                            if let Some(cb) = on_click.as_ref() {
                                cb(&(), window, cx);
                            }
                            if let Some(close) = close.as_ref() {
                                close(window, cx);
                            }
                            window.refresh();
                        })
                        .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                            if let Some(cb) = on_click_a11y.as_ref() {
                                cb(&(), window, cx);
                            }
                            if let Some(close) = close_a11y.as_ref() {
                                close(window, cx);
                            }
                            window.refresh();
                        })
                        .on_key_down(move |event: &KeyDownEvent, window, cx| {
                            if is_activation_key(event.keystroke.key.as_str()) {
                                if let Some(cb) = on_click_key.as_ref() {
                                    cb(&(), window, cx);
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

fn render_primary_item(
    prefix: &str,
    a11y_prefix: &str,
    item: &CommandBarItem,
    label_position: DefaultLabelPosition,
    parent_disabled: bool,
) -> AnyElement {
    match item {
        CommandBarItem::Separator => AppBarSeparator::new()
            .compact(label_position == DefaultLabelPosition::Collapsed)
            .into_any_element(),
        CommandBarItem::Button(btn) => {
            let mut el = AppBarButton::new(
                ElementId::Name(format!("{prefix}-btn-{}", btn.id).into()),
                btn.label.clone(),
            )
            .label_position(label_position)
            .disabled(parent_disabled || btn.disabled)
            .accessibility_label(
                btn.accessibility_label
                    .clone()
                    .unwrap_or_else(|| btn.label.clone()),
            )
            .accessibility_id(
                btn.accessibility_id
                    .clone()
                    .unwrap_or_else(|| SharedString::from(format!("{a11y_prefix}.{}", btn.id))),
            );
            if let Some(icon) = btn.icon {
                el = el.icon(icon);
            }
            if let Some(cb) = &btn.on_click {
                let cb = cb.clone();
                el = el.on_click(move |ev, window, cx| cb(ev, window, cx));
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

/// WinUI 3 `CommandBar` hosting primary toolbar commands (`DefaultLabelPosition::{Bottom, Right, Collapsed}`)
/// with automatic overflow into a `...` Acrylic popover alongside secondary commands.
#[derive(IntoElement)]
pub struct CommandBar {
    id: ElementId,
    content: Option<AnyElement>,
    primary_commands: Vec<CommandBarItem>,
    secondary_commands: Vec<CommandBarItem>,
    default_label_position: DefaultLabelPosition,
    max_visible_primary: Option<usize>,
    overflow_open: Option<bool>,
    overflow_button_label: Option<SharedString>,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_overflow_open_change: Option<OpenChangeHandler>,
}

impl CommandBar {
    /// Creates a new [`CommandBar`] with [`DefaultLabelPosition::Bottom`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            content: None,
            primary_commands: Vec::new(),
            secondary_commands: Vec::new(),
            default_label_position: DefaultLabelPosition::Bottom,
            max_visible_primary: None,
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

    /// Controls whether the `...` overflow popover is open. When omitted, managed internally.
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
        let direction = theme.layout.direction;
        let card_bg = resolve_color_role(ColorRole::CardBackgroundFillDefault, &theme);
        let card_border = resolve_color_role(ColorRole::CardStrokeDefault, &theme);
        let hover_bg = resolve_color_role(ColorRole::SubtleFillSecondary, &theme);
        let active_bg = resolve_color_role(ColorRole::SubtleFillTertiary, &theme);

        let id_prefix = self
            .accessibility_id
            .clone()
            .unwrap_or_else(|| SharedString::from(format!("{}", self.id)));

        let open_state = window.use_keyed_state(
            ElementId::Name(format!("{}-cb-overflow", self.id).into()),
            cx,
            |_, _| false,
        );
        let controlled = self.overflow_open.is_some();
        let is_open = self.overflow_open.unwrap_or_else(|| *open_state.read(cx));

        let set_open: BoolSetter = {
            let open_state = open_state.clone();
            let on_change = self.on_overflow_open_change.clone();
            Rc::new(move |next, window, cx| {
                if !controlled {
                    open_state.update(cx, |s, cx| {
                        *s = next;
                        cx.notify();
                    });
                }
                if let Some(cb) = on_change.as_ref() {
                    cb(&next, window, cx);
                }
                window.refresh();
            })
        };

        // Partition primary commands into visible vs. overflowed when max_visible_primary is set.
        let mut visible_primary: Vec<CommandBarItem> = Vec::new();
        let mut overflowed_primary: Vec<CommandBarItem> = Vec::new();
        if let Some(max) = self.max_visible_primary {
            let mut action_count = 0usize;
            for item in self.primary_commands {
                match item {
                    CommandBarItem::Separator => {
                        if action_count < max {
                            visible_primary.push(CommandBarItem::Separator);
                        }
                    }
                    other => {
                        if action_count < max {
                            visible_primary.push(other);
                        } else {
                            overflowed_primary.push(other);
                        }
                        action_count += 1;
                    }
                }
            }
        } else {
            visible_primary = self.primary_commands;
        }

        let mut overflow_items = overflowed_primary;
        if !overflow_items.is_empty() && !self.secondary_commands.is_empty() {
            overflow_items.push(CommandBarItem::Separator);
        }
        overflow_items.extend(self.secondary_commands);

        let mut primary_strip =
            row_for_direction(div().items_center().gap(px(2.0)).flex_wrap(), direction);
        for item in &visible_primary {
            primary_strip = primary_strip.child(render_primary_item(
                &format!("{}", self.id),
                &id_prefix,
                item,
                self.default_label_position,
                self.disabled,
            ));
        }

        let overflow_control = if !overflow_items.is_empty() {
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
                .unwrap_or_else(|| SharedString::from(format!("{} more commands", self.id)));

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

            if is_open && !self.disabled {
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
                    direction,
                    Some(close_cb),
                );
                let mut menu = apply_a11y(
                    div()
                        .id(ElementId::Name(format!("{}-overflow-menu", self.id).into()))
                        .test_support(),
                    Role::Menu,
                    Some(SharedString::from("More commands")),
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

        let mut toolbar = Toolbar::new(self.id)
            .axis(Axis::Horizontal)
            .disabled(self.disabled)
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

        let right_group = row_for_direction(div().items_center().gap(px(4.0)), direction)
            .child(primary_strip)
            .children(overflow_control);

        toolbar = row_for_direction(toolbar, direction);
        if let Some(content) = self.content {
            toolbar = toolbar.child(div().flex_1().min_w_0().child(content));
        } else {
            toolbar = toolbar.child(div());
        }
        toolbar.child(right_group)
    }
}

/// WinUI 3 `CommandBarFlyout` combining a compact horizontal command strip with an expandable
/// vertical menu inside an Acrylic elevated flyout (`OverlayCornerRadius` 8px).
#[derive(IntoElement)]
pub struct CommandBarFlyout {
    id: ElementId,
    trigger: Option<AnyElement>,
    primary_commands: Vec<CommandBarItem>,
    secondary_commands: Vec<CommandBarItem>,
    open: bool,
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
            open: false,
            always_expanded: false,
            anchor: Anchor::TopLeft,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
            on_open_change: None,
        }
    }

    /// Sets the anchor trigger element for deferred popup mode.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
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
        self.open = open;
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

    fn render_flyout_surface(
        &self,
        theme: &WinUiTheme,
        direction: Direction,
        expanded: bool,
        set_expanded: BoolSetter,
        close_cb: Option<WindowCallback>,
        window: &mut Window,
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
            ));
        }

        if !self.secondary_commands.is_empty() && !self.always_expanded {
            let more_colors = ControlColors::subtle(theme, false, false, self.disabled);
            let mut more_btn = apply_a11y(
                div()
                    .id(ElementId::Name(format!("{}-cbf-expand", self.id).into()))
                    .test_support(),
                Role::Button,
                Some(SharedString::from("See more options")),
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
                direction,
                close_cb.clone(),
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

        let close_cb: Option<WindowCallback> = self.on_open_change.clone().map(|cb| {
            let expanded_state = expanded_state.clone();
            Rc::new(move |window: &mut Window, cx: &mut App| {
                expanded_state.update(cx, |s, _| *s = false);
                cb(&false, window, cx);
            }) as WindowCallback
        });

        if let Some(trigger) = self.trigger.take() {
            let mut popup = Popup::new(self.id.clone(), trigger)
                .anchor(logical_anchor(self.anchor, direction))
                .offset(px(6.0));
            if self.open {
                let surface = self.render_flyout_surface(
                    &theme,
                    direction,
                    expanded,
                    set_expanded,
                    close_cb,
                    window,
                );
                popup = popup.content(ThemeScope::inherit(surface, window, cx));
            }
            popup.into_any_element()
        } else if self.open {
            self.render_flyout_surface(&theme, direction, expanded, set_expanded, close_cb, window)
        } else {
            div().id(self.id).into_any_element()
        }
    }
}
