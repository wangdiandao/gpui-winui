//! Modern WinUI 3 `ItemsView` unified collection control combining [`ItemsRepeaterLayout`]
//! (`StackLayout`, `UniformGridLayout`, `LinedFlowLayout`) with [`ItemsViewSelectionMode`],
//! keyboard roving focus, WinUI selection pill / checkbox overlay, and item invocation callbacks.

use std::rc::Rc;

use gpui::{
    AccessibleAction, AnyElement, App, Axis, Context, ElementId, FocusHandle, InteractiveElement,
    IntoElement, KeyDownEvent, ListSizingBehavior, ParentElement, Pixels, Render, RenderOnce, Role,
    SharedString, Size, StatefulInteractiveElement, Styled, Window, canvas, div,
    prelude::FluentBuilder as _, px, size, transparent_black,
};
use gpui_base::{
    Scrollbar, TestSupportExt as _, VirtualListScrollHandle, h_virtual_list, v_virtual_list,
};
use gpui_winui_components::display::{Icon, TextBlock};
use gpui_winui_foundation::{
    A11yDisabledExt as _, ColorRole, TypeRole, WinUiTheme, current_winui_theme, move_roving_focus,
    resolve_color_role,
};
use gpui_winui_icons::IconName;

use crate::{
    collections::{
        helpers::{
            control_radius, list_selection_checkbox, move_grid_roving_focus,
            selection_indicator_overlay,
        },
        items_repeater::{ItemsRepeaterLayout, StackLayout},
        list_view::{ListSelectionMode, compute_next_selection},
    },
    support::{
        PointerState, animated_hsla, apply_a11y, attach_pointer_tracking, focus_visual_overlay,
        is_activation_key, is_keyboard_focused, is_primary_shortcut_modifier, row_for_direction,
        subtle_selected_border,
    },
};

type SelectionChangedHandler = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;
type ItemInvokedHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type ContentBuilder = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// Selection mode for WinUI 3 [`ItemsView`] (`Microsoft.UI.Xaml.Controls.ItemsViewSelectionMode`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ItemsViewSelectionMode {
    /// Items cannot be selected (clicks still fire `on_item_invoked` when enabled).
    None,
    /// At most one item may be selected at a time (default).
    #[default]
    Single,
    /// Clicking toggles items independently with WinUI multi-select checkboxes.
    Multiple,
    /// Plain click selects one item; Ctrl/Cmd-click toggles; Shift-click selects a range.
    Extended,
}

impl From<ItemsViewSelectionMode> for ListSelectionMode {
    fn from(mode: ItemsViewSelectionMode) -> Self {
        match mode {
            ItemsViewSelectionMode::None => Self::None,
            ItemsViewSelectionMode::Single => Self::Single,
            ItemsViewSelectionMode::Multiple => Self::Multiple,
            ItemsViewSelectionMode::Extended => Self::Extended,
        }
    }
}

impl From<ListSelectionMode> for ItemsViewSelectionMode {
    fn from(mode: ListSelectionMode) -> Self {
        match mode {
            ListSelectionMode::None => Self::None,
            ListSelectionMode::Single => Self::Single,
            ListSelectionMode::Multiple => Self::Multiple,
            ListSelectionMode::Extended => Self::Extended,
        }
    }
}

/// One data item rendered inside an [`ItemsView`].
#[derive(Clone)]
pub struct ItemsViewItem {
    /// Stable unique identifier reported in selection and invoke callbacks.
    pub id: SharedString,
    /// Primary display label.
    pub label: SharedString,
    /// Optional secondary caption text.
    pub subtitle: Option<SharedString>,
    /// Optional Fluent icon.
    pub icon: Option<IconName>,
    /// Optional custom item body builder rendered inside the item container.
    content: Option<ContentBuilder>,
    /// Disables selection and invocation for this item.
    pub disabled: bool,
    /// Optional accessible name override (defaults to `label`).
    pub accessibility_label: Option<SharedString>,
    /// Optional Windows UIA `AutomationId`.
    pub accessibility_id: Option<SharedString>,
}

impl ItemsViewItem {
    /// Creates a new enabled [`ItemsViewItem`] with a stable `id` and display `label`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            subtitle: None,
            icon: None,
            content: None,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
        }
    }

    /// Sets secondary caption text.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Sets a Fluent icon.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Supplies a custom item template builder invoked when this item renders.
    pub fn content(
        mut self,
        builder: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.content = Some(Rc::new(builder));
        self
    }

    /// Disables this item.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Overrides the accessible label exposed to Windows UIA.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for this item.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }
}

#[derive(Default)]
struct ItemsViewInternalState {
    focus_handles: Vec<FocusHandle>,
    anchor_index: Option<usize>,
    measured_width: Option<Pixels>,
}

struct VirtualItemsViewHost {
    state: Rc<ItemsViewRenderContext>,
}

impl Render for VirtualItemsViewHost {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

struct ItemsViewRenderContext {
    view_id: ElementId,
    items: Vec<ItemsViewItem>,
    all_ids: Vec<SharedString>,
    enabled_flags: Vec<bool>,
    layout: ItemsRepeaterLayout,
    columns: usize,
    selection_mode: ItemsViewSelectionMode,
    selected_ids: Vec<SharedString>,
    is_item_invoked_enabled: bool,
    view_disabled: bool,
    row_height: Pixels,
    theme: WinUiTheme,
    focus_handles: Vec<FocusHandle>,
    anchor_index: Option<usize>,
    state_entity: gpui::Entity<ItemsViewInternalState>,
    on_selection_changed: Option<SelectionChangedHandler>,
    on_item_invoked: Option<ItemInvokedHandler>,
}

fn render_items_view_item(
    ctx: &ItemsViewRenderContext,
    ix: usize,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let item = &ctx.items[ix];
    let disabled = ctx.view_disabled || item.disabled;
    let selected = ctx.selection_mode != ItemsViewSelectionMode::None
        && ctx.selected_ids.iter().any(|id| id == &item.id);
    let direction = ctx.theme.layout.direction;
    let radius = control_radius();
    let focus_handle = ctx.focus_handles[ix].clone();
    let focus_visible = !disabled && is_keyboard_focused(&focus_handle, window);

    let accent = resolve_color_role(ColorRole::AccentFillDefault, &ctx.theme);
    let on_accent = resolve_color_role(ColorRole::TextOnAccentFillPrimary, &ctx.theme);
    let card_bg = resolve_color_role(ColorRole::CardBackgroundFillDefault, &ctx.theme);
    let card_border = resolve_color_role(ColorRole::CardStrokeDefault, &ctx.theme);
    let subtle_hover = resolve_color_role(ColorRole::SubtleFillSecondary, &ctx.theme);
    let subtle_active = resolve_color_role(ColorRole::SubtleFillTertiary, &ctx.theme);
    let subtle_disabled = resolve_color_role(ColorRole::SubtleFillDisabled, &ctx.theme);
    let control_hover = resolve_color_role(ColorRole::ControlFillSecondary, &ctx.theme);
    let control_active = resolve_color_role(ColorRole::ControlFillTertiary, &ctx.theme);
    let control_disabled = resolve_color_role(ColorRole::ControlFillDisabled, &ctx.theme);

    let fg_role = if disabled {
        ColorRole::TextFillDisabled
    } else {
        ColorRole::TextFillPrimary
    };
    let sub_role = if disabled {
        ColorRole::TextFillDisabled
    } else {
        ColorRole::TextFillSecondary
    };

    let is_tile_layout = matches!(
        ctx.layout,
        ItemsRepeaterLayout::UniformGrid(_) | ItemsRepeaterLayout::LinedFlow(_)
    );
    let el_id = ElementId::Name(format!("{}-item-{}", ctx.view_id, item.id).into());
    let item_pointer = PointerState::use_state(&el_id, window, cx);
    let (hovered, pressed) = PointerState::snapshot(&item_pointer, disabled, cx);
    let (rest_bg, hover_bg, active_bg, disabled_bg) = if is_tile_layout {
        (card_bg, control_hover, control_active, control_disabled)
    } else if selected {
        (subtle_hover, subtle_active, subtle_hover, subtle_hover)
    } else {
        (
            resolve_color_role(ColorRole::SubtleFillTransparent, &ctx.theme),
            subtle_hover,
            subtle_active,
            subtle_disabled,
        )
    };
    let accent_border = if disabled {
        resolve_color_role(ColorRole::AccentFillDisabled, &ctx.theme)
    } else if pressed {
        resolve_color_role(ColorRole::AccentFillTertiary, &ctx.theme)
    } else if hovered {
        resolve_color_role(ColorRole::AccentFillSecondary, &ctx.theme)
    } else {
        accent
    };
    let check_fg = if disabled {
        resolve_color_role(ColorRole::TextOnAccentFillDisabled, &ctx.theme)
    } else if pressed {
        resolve_color_role(ColorRole::TextOnAccentFillSecondary, &ctx.theme)
    } else {
        on_accent
    };
    let item_bg = animated_hsla(
        &el_id,
        rest_bg,
        hover_bg,
        active_bg,
        disabled_bg,
        hovered,
        pressed,
        disabled,
        &ctx.theme,
        window,
        cx,
    );
    let a11y_label = item
        .accessibility_label
        .clone()
        .unwrap_or_else(|| item.label.clone());

    // Selectable items mirror `ListBox`: expose `aria_selected` so Windows UIA publishes
    // `SelectionItemPattern` (`IsSelected` / `Select`, routed to the explicit AccessKit `Click`
    // listener below) and reports `selected` on active items. `ItemsViewSelectionMode::None`
    // keeps `aria_selected` unset so `InvokePattern` stays available for item invocation.
    let mut container = apply_a11y(
        div().id(el_id).test_support(),
        Role::ListItem,
        Some(a11y_label),
        item.subtitle.clone(),
        item.accessibility_id.clone(),
    )
    .aria_position_in_set(ix + 1)
    .aria_size_of_set(ctx.items.len())
    .when(ctx.selection_mode != ItemsViewSelectionMode::None, |el| {
        el.aria_selected(selected)
    })
    .relative()
    .rounded(radius);

    if is_tile_layout {
        container = container
            .p(px(if selected { 9.0 } else { 10.0 }))
            .bg(item_bg)
            .border(if selected { px(2.0) } else { px(1.0) })
            .border_color(if selected { accent_border } else { card_border })
            .flex()
            .flex_col()
            .justify_between()
            .gap(px(6.0));
        match ctx.layout {
            ItemsRepeaterLayout::UniformGrid(g) => {
                container = container
                    .min_w(g.min_item_width)
                    .min_h(g.min_item_height)
                    .flex_1();
            }
            ItemsRepeaterLayout::LinedFlow(f) => {
                container = container.h(f.line_height).min_w(px(120.0)).flex_shrink_0();
            }
            ItemsRepeaterLayout::Stack(_) => {}
        }
    } else {
        container = row_for_direction(
            container
                .min_h(ctx.row_height)
                .flex_shrink_0()
                .px(px(12.0))
                .py(px(6.0))
                .bg(item_bg)
                .border_1()
                .border_color(subtle_selected_border(selected, &ctx.theme))
                .items_center()
                .gap(px(12.0)),
            direction,
        );
        if matches!(
            ctx.layout,
            ItemsRepeaterLayout::Stack(s) if s.orientation == Axis::Vertical
        ) {
            container = container.w_full();
        }
    }

    if !disabled {
        let all_ids = ctx.all_ids.clone();
        let current_selected = ctx.selected_ids.clone();
        let selection_mode = ListSelectionMode::from(ctx.selection_mode);
        let anchor_index = ctx.anchor_index;
        let state_entity = ctx.state_entity.clone();
        let on_selection_changed = ctx.on_selection_changed.clone();
        let on_item_invoked = ctx.on_item_invoked.clone();
        let invoke_enabled = ctx.is_item_invoked_enabled;
        let item_id = item.id.clone();

        let activate = Rc::new(
            move |ctrl: bool, shift: bool, window: &mut Window, cx: &mut App| {
                if invoke_enabled && let Some(cb) = on_item_invoked.as_ref() {
                    cb(&item_id, window, cx);
                }
                if let Some((next, next_anchor)) = compute_next_selection(
                    selection_mode,
                    &all_ids,
                    &current_selected,
                    anchor_index,
                    ix,
                    ctrl,
                    shift,
                ) {
                    state_entity.update(cx, |s, _| {
                        s.anchor_index = next_anchor;
                    });
                    if let Some(cb) = on_selection_changed.as_ref() {
                        cb(&next, window, cx);
                    }
                }
                window.refresh();
            },
        );

        let activate_click = activate.clone();
        let activate_a11y = activate.clone();
        let focus_handles = ctx.focus_handles.clone();
        let enabled_flags = ctx.enabled_flags.clone();
        let layout = ctx.layout;
        let columns = ctx.columns;

        container = attach_pointer_tracking(container, item_pointer, false)
            .track_focus(&focus_handle)
            .on_click(move |event, window, cx| {
                if matches!(event, gpui::ClickEvent::Keyboard(_)) {
                    return;
                }
                let mods = event.modifiers();
                activate_click(
                    is_primary_shortcut_modifier(mods, cx),
                    mods.shift,
                    window,
                    cx,
                );
            })
            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                activate_a11y(false, false, window, cx);
            })
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let key = event.keystroke.key.as_str();
                if is_activation_key(key) {
                    let mods = event.keystroke.modifiers;
                    activate(
                        is_primary_shortcut_modifier(mods, cx),
                        mods.shift,
                        window,
                        cx,
                    );
                    cx.stop_propagation();
                    return;
                }
                let pairs: Vec<(&FocusHandle, bool)> = focus_handles
                    .iter()
                    .zip(enabled_flags.iter().copied())
                    .collect();
                let moved = match layout {
                    ItemsRepeaterLayout::Stack(s) => {
                        move_roving_focus(&pairs, key, s.orientation, direction, window, cx)
                            .is_some()
                    }
                    ItemsRepeaterLayout::UniformGrid(_) | ItemsRepeaterLayout::LinedFlow(_) => {
                        move_grid_roving_focus(&pairs, columns, key, direction, window, cx)
                            .is_some()
                    }
                };
                if moved {
                    cx.stop_propagation();
                }
            });
    }

    if is_tile_layout {
        let mut header = row_for_direction(div().items_center().justify_between(), direction);
        if ctx.selection_mode == ItemsViewSelectionMode::Multiple {
            header = header.child(list_selection_checkbox(
                selected, hovered, pressed, disabled, &ctx.theme,
            ));
        } else if let Some(icon) = item.icon {
            header = header.child(Icon::new(icon).size(px(18.0)).filled(selected).color_spec(
                if selected && !disabled {
                    ColorRole::AccentTextFillPrimary
                } else {
                    fg_role
                },
            ));
        } else {
            header = header.child(div());
        }
        if selected && ctx.selection_mode != ItemsViewSelectionMode::Multiple {
            header = header.child(
                div()
                    .size(px(20.0))
                    .flex_shrink_0()
                    .rounded(px(3.0))
                    .bg(accent_border)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        Icon::new(IconName::Checkmark)
                            .size(px(12.0))
                            .color(check_fg),
                    ),
            );
        }
        container = container.child(header);
        if let Some(content_fn) = item.content.as_ref() {
            container = container.child(content_fn(window, cx));
        } else {
            let mut footer = div().flex().flex_col().gap(px(2.0)).child(
                TextBlock::new(item.label.clone())
                    .type_role(TypeRole::BodyStrong)
                    .color(fg_role)
                    .truncate(true),
            );
            if let Some(sub) = &item.subtitle {
                footer = footer.child(
                    TextBlock::new(sub.clone())
                        .type_role(TypeRole::Caption)
                        .color(sub_role)
                        .truncate(true),
                );
            }
            container = container.child(footer);
        }
    } else {
        if ctx.selection_mode != ItemsViewSelectionMode::None
            && let Some(pill) =
                selection_indicator_overlay(selected, disabled, px(16.0), direction, &ctx.theme)
        {
            container = container.child(pill);
        }
        if ctx.selection_mode == ItemsViewSelectionMode::Multiple {
            container = container.child(list_selection_checkbox(
                selected, hovered, pressed, disabled, &ctx.theme,
            ));
        }
        if let Some(icon) = item.icon {
            container =
                container.child(Icon::new(icon).size(px(16.0)).filled(selected).color_spec(
                    if selected && !disabled {
                        ColorRole::AccentTextFillPrimary
                    } else {
                        fg_role
                    },
                ));
        }
        if let Some(content_fn) = item.content.as_ref() {
            container = container.child(div().flex_1().min_w_0().child(content_fn(window, cx)));
        } else {
            let mut text_col = div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    TextBlock::new(item.label.clone())
                        .type_role(TypeRole::Body)
                        .color(fg_role)
                        .truncate(true),
                );
            if let Some(sub) = &item.subtitle {
                text_col = text_col.child(
                    TextBlock::new(sub.clone())
                        .type_role(TypeRole::Caption)
                        .color(sub_role)
                        .truncate(true),
                );
            }
            container = container.child(text_col);
        }
    }

    if let Some(overlay) = focus_visual_overlay(focus_visible, radius, &ctx.theme) {
        container = container.child(overlay);
    }

    container.a11y_disabled(disabled).into_any_element()
}

fn render_items_view_row(
    ctx: &ItemsViewRenderContext,
    row_ix: usize,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let start = row_ix * ctx.columns;
    let end = (start + ctx.columns).min(ctx.items.len());
    let col_gap = match ctx.layout {
        ItemsRepeaterLayout::UniformGrid(g) => g.min_column_spacing,
        ItemsRepeaterLayout::LinedFlow(f) => f.min_item_spacing,
        ItemsRepeaterLayout::Stack(s) => s.spacing,
    };
    let mut cells = Vec::with_capacity(end.saturating_sub(start));
    for ix in start..end {
        cells.push(render_items_view_item(ctx, ix, window, cx));
    }
    row_for_direction(
        div().w_full().flex_shrink_0().gap(col_gap).items_stretch(),
        ctx.theme.layout.direction,
    )
    .children(cells)
    .into_any_element()
}

/// Modern WinUI 3 `ItemsView` combining [`ItemsRepeaterLayout`] (`StackLayout`,
/// `UniformGridLayout`, `LinedFlowLayout`) with [`ItemsViewSelectionMode`], roving focus,
/// WinUI selection pill/checkbox overlay, virtualized scrolling, and invoke/selection callbacks.
#[derive(IntoElement)]
pub struct ItemsView {
    id: ElementId,
    items: Vec<ItemsViewItem>,
    layout: ItemsRepeaterLayout,
    selection_mode: ItemsViewSelectionMode,
    selected_ids: Vec<SharedString>,
    is_item_invoked_enabled: bool,
    max_height: Option<Pixels>,
    max_width: Option<Pixels>,
    scroll_handle: Option<VirtualListScrollHandle>,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_selection_changed: Option<SelectionChangedHandler>,
    on_item_invoked: Option<ItemInvokedHandler>,
}

impl ItemsView {
    /// Creates a new [`ItemsView`] with a vertical [`StackLayout`] and [`ItemsViewSelectionMode::Single`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            layout: ItemsRepeaterLayout::Stack(StackLayout::vertical()),
            selection_mode: ItemsViewSelectionMode::Single,
            selected_ids: Vec::new(),
            is_item_invoked_enabled: true,
            max_height: None,
            max_width: None,
            scroll_handle: None,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
            on_selection_changed: None,
            on_item_invoked: None,
        }
    }

    /// Appends one [`ItemsViewItem`].
    pub fn item(mut self, item: ItemsViewItem) -> Self {
        self.items.push(item);
        self
    }

    /// Extends the view with multiple [`ItemsViewItem`]s.
    pub fn items(mut self, items: impl IntoIterator<Item = ItemsViewItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Sets the [`ItemsRepeaterLayout`] (`StackLayout`, `UniformGridLayout`, or `LinedFlowLayout`).
    pub fn layout(mut self, layout: impl Into<ItemsRepeaterLayout>) -> Self {
        self.layout = layout.into();
        self
    }

    /// Sets the [`ItemsViewSelectionMode`] (`None`, `Single`, `Multiple`, or `Extended`).
    pub fn selection_mode(mut self, mode: ItemsViewSelectionMode) -> Self {
        self.selection_mode = mode;
        self
    }

    /// Sets a single controlled selected item identifier.
    pub fn selected_id(mut self, id: Option<impl Into<SharedString>>) -> Self {
        self.selected_ids = id.map(Into::into).into_iter().collect();
        self
    }

    /// Sets the controlled list of selected item identifiers.
    pub fn selected_ids(mut self, ids: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.selected_ids = ids.into_iter().map(Into::into).collect();
        self
    }

    /// Enables or disables firing [`Self::on_item_invoked`] on activation (defaults to `true`).
    pub fn is_item_invoked_enabled(mut self, enabled: bool) -> Self {
        self.is_item_invoked_enabled = enabled;
        self
    }

    /// Constrains viewport height and enables vertical `gpui_base::VirtualList` virtualization.
    pub fn max_height(mut self, height: impl Into<Pixels>) -> Self {
        self.max_height = Some(height.into());
        self
    }

    /// Constrains viewport width and enables horizontal virtualization for horizontal stacks.
    pub fn max_width(mut self, width: impl Into<Pixels>) -> Self {
        self.max_width = Some(width.into());
        self
    }

    /// Attaches a caller-owned [`VirtualListScrollHandle`].
    pub fn track_scroll(mut self, handle: &VirtualListScrollHandle) -> Self {
        self.scroll_handle = Some(handle.clone());
        self
    }

    /// Disables all items in the view.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the accessible label for the collection container.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for the collection container.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Registers a controlled callback invoked with the next selected item IDs.
    pub fn on_selection_changed(
        mut self,
        callback: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selection_changed = Some(Rc::new(callback));
        self
    }

    /// Registers a callback invoked when an enabled item is activated (`is_item_invoked_enabled`).
    pub fn on_item_invoked(
        mut self,
        callback: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_item_invoked = Some(Rc::new(callback));
        self
    }
}

impl RenderOnce for ItemsView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let direction = theme.layout.direction;
        let metrics = theme.layout.metrics();
        let radius = control_radius();
        let has_subtitles = self.items.iter().any(|i| i.subtitle.is_some());
        let row_height = if has_subtitles {
            px(metrics.list_item_height + 14.0)
        } else {
            px(metrics.list_item_height)
        };

        let state_entity = window.use_keyed_state(
            ElementId::Name(format!("{}-iv-state", self.id).into()),
            cx,
            |_, _| ItemsViewInternalState::default(),
        );
        let item_count = self.items.len();
        state_entity.update(cx, |s, cx| {
            while s.focus_handles.len() < item_count {
                s.focus_handles.push(cx.focus_handle());
            }
            s.focus_handles.truncate(item_count);
        });
        let (focus_handles, anchor_index, measured_width) = {
            let s = state_entity.read(cx);
            (s.focus_handles.clone(), s.anchor_index, s.measured_width)
        };

        let effective_columns = match self.layout {
            ItemsRepeaterLayout::Stack(_) => 1,
            ItemsRepeaterLayout::UniformGrid(g) => g.effective_columns(measured_width, item_count),
            ItemsRepeaterLayout::LinedFlow(f) => {
                f.effective_items_per_line(measured_width, item_count)
            }
        };

        let all_ids: Vec<SharedString> = self.items.iter().map(|i| i.id.clone()).collect();
        let enabled_flags: Vec<bool> = self
            .items
            .iter()
            .map(|i| !self.disabled && !i.disabled)
            .collect();

        let border = resolve_color_role(ColorRole::ControlStrokeDefault, &theme);

        let render_ctx = Rc::new(ItemsViewRenderContext {
            view_id: self.id.clone(),
            items: self.items,
            all_ids,
            enabled_flags,
            layout: self.layout,
            columns: effective_columns,
            selection_mode: self.selection_mode,
            selected_ids: self.selected_ids,
            is_item_invoked_enabled: self.is_item_invoked_enabled,
            view_disabled: self.disabled,
            row_height,
            theme,
            focus_handles,
            anchor_index,
            state_entity: state_entity.clone(),
            on_selection_changed: self.on_selection_changed,
            on_item_invoked: self.on_item_invoked,
        });

        let needs_measure = matches!(
            self.layout,
            ItemsRepeaterLayout::UniformGrid(_) | ItemsRepeaterLayout::LinedFlow(_)
        );
        let state_for_probe = state_entity;
        let width_probe = needs_measure.then(|| {
            canvas(
                move |bounds, window, cx| {
                    let next_w = bounds.size.width;
                    if next_w > px(0.0) {
                        let changed = state_for_probe.update(cx, |s, _| {
                            let prev = s.measured_width.map(f32::from).unwrap_or(0.0);
                            if (prev - f32::from(next_w)).abs() > 1.0 {
                                s.measured_width = Some(next_w);
                                true
                            } else {
                                false
                            }
                        });
                        if changed {
                            window.refresh();
                        }
                    }
                    bounds
                },
                |_, _, _, _| {},
            )
            .w_full()
            .h(px(0.0))
        });

        let role = match self.layout {
            ItemsRepeaterLayout::Stack(_) => Role::List,
            ItemsRepeaterLayout::UniformGrid(_) | ItemsRepeaterLayout::LinedFlow(_) => Role::Grid,
        };
        let container = apply_a11y(
            div().id(self.id.clone()).test_support(),
            role,
            self.accessibility_label,
            None,
            self.accessibility_id,
        )
        .relative()
        .w_full()
        .rounded(radius)
        .bg(transparent_black())
        .border_1()
        .border_color(border)
        .px(px(4.0))
        .py(px(2.0));

        match self.layout {
            ItemsRepeaterLayout::Stack(stack) if stack.orientation == Axis::Vertical => {
                if let Some(max_height) = self.max_height {
                    let scroll_handle = self.scroll_handle.unwrap_or_else(|| {
                        window
                            .use_keyed_state(
                                ElementId::Name(format!("{}-iv-scroll", self.id).into()),
                                cx,
                                |_, _| VirtualListScrollHandle::new(),
                            )
                            .read(cx)
                            .clone()
                    });
                    let host = window.use_keyed_state(
                        ElementId::Name(format!("{}-iv-vhost", self.id).into()),
                        cx,
                        |_, _| VirtualItemsViewHost {
                            state: render_ctx.clone(),
                        },
                    );
                    host.update(cx, |h, _| {
                        h.state = render_ctx.clone();
                    });
                    let sizes: Rc<Vec<Size<Pixels>>> = Rc::new(
                        (0..item_count)
                            .map(|_| size(px(320.0), row_height))
                            .collect(),
                    );
                    let vlist = v_virtual_list(
                        host,
                        ElementId::Name(format!("{}-iv-vlist", self.id).into()),
                        sizes,
                        |host, range, window, cx| {
                            let st = host.state.clone();
                            range
                                .map(|ix| render_items_view_item(&st, ix, window, cx))
                                .collect()
                        },
                    )
                    .track_scroll(&scroll_handle)
                    .with_sizing_behavior(ListSizingBehavior::Infer)
                    .size_full()
                    .gap(stack.spacing);

                    let scrollbar = Scrollbar::vertical(&scroll_handle)
                        .id(ElementId::Name(format!("{}-iv-scrollbar", self.id).into()));

                    container
                        .h(max_height)
                        .overflow_hidden()
                        .child(vlist)
                        .when(item_count > 0, |this| this.child(scrollbar))
                        .a11y_disabled(self.disabled)
                } else {
                    let mut rows = Vec::with_capacity(item_count);
                    for ix in 0..item_count {
                        rows.push(render_items_view_item(&render_ctx, ix, window, cx));
                    }
                    container
                        .flex()
                        .flex_col()
                        .gap(stack.spacing)
                        .children(rows)
                        .a11y_disabled(self.disabled)
                }
            }
            ItemsRepeaterLayout::Stack(stack) => {
                if let Some(max_width) = self.max_width {
                    let scroll_handle = self.scroll_handle.unwrap_or_else(|| {
                        window
                            .use_keyed_state(
                                ElementId::Name(format!("{}-iv-hscroll", self.id).into()),
                                cx,
                                |_, _| VirtualListScrollHandle::new(),
                            )
                            .read(cx)
                            .clone()
                    });
                    let host = window.use_keyed_state(
                        ElementId::Name(format!("{}-iv-hvhost", self.id).into()),
                        cx,
                        |_, _| VirtualItemsViewHost {
                            state: render_ctx.clone(),
                        },
                    );
                    host.update(cx, |h, _| {
                        h.state = render_ctx.clone();
                    });
                    let sizes: Rc<Vec<Size<Pixels>>> = Rc::new(
                        (0..item_count)
                            .map(|_| size(px(140.0), row_height))
                            .collect(),
                    );
                    let hlist = h_virtual_list(
                        host,
                        ElementId::Name(format!("{}-iv-hlist", self.id).into()),
                        sizes,
                        |host, range, window, cx| {
                            let st = host.state.clone();
                            range
                                .map(|ix| render_items_view_item(&st, ix, window, cx))
                                .collect()
                        },
                    )
                    .track_scroll(&scroll_handle)
                    .with_sizing_behavior(ListSizingBehavior::Infer)
                    .size_full()
                    .gap(stack.spacing);

                    let scrollbar = Scrollbar::horizontal(&scroll_handle)
                        .id(ElementId::Name(format!("{}-iv-hscrollbar", self.id).into()));

                    container
                        .w(max_width)
                        .h(self.max_height.unwrap_or(row_height + px(16.0)))
                        .overflow_hidden()
                        .child(hlist)
                        .when(item_count > 0, |this| this.child(scrollbar))
                        .a11y_disabled(self.disabled)
                } else {
                    let mut cells = Vec::with_capacity(item_count);
                    for ix in 0..item_count {
                        cells.push(render_items_view_item(&render_ctx, ix, window, cx));
                    }
                    row_for_direction(container.gap(stack.spacing).items_center(), direction)
                        .children(cells)
                        .a11y_disabled(self.disabled)
                }
            }
            ItemsRepeaterLayout::UniformGrid(grid) => {
                let row_count = item_count.div_ceil(effective_columns);
                if let Some(max_height) = self.max_height {
                    let scroll_handle = self.scroll_handle.unwrap_or_else(|| {
                        window
                            .use_keyed_state(
                                ElementId::Name(format!("{}-iv-gscroll", self.id).into()),
                                cx,
                                |_, _| VirtualListScrollHandle::new(),
                            )
                            .read(cx)
                            .clone()
                    });
                    let host = window.use_keyed_state(
                        ElementId::Name(format!("{}-iv-gvhost", self.id).into()),
                        cx,
                        |_, _| VirtualItemsViewHost {
                            state: render_ctx.clone(),
                        },
                    );
                    host.update(cx, |h, _| {
                        h.state = render_ctx.clone();
                    });
                    let row_w = grid.min_item_width * effective_columns as f32
                        + grid.min_column_spacing * effective_columns.saturating_sub(1) as f32;
                    let sizes: Rc<Vec<Size<Pixels>>> = Rc::new(
                        (0..row_count)
                            .map(|_| size(row_w, grid.min_item_height))
                            .collect(),
                    );
                    let vlist = v_virtual_list(
                        host,
                        ElementId::Name(format!("{}-iv-gvlist", self.id).into()),
                        sizes,
                        |host, range, window, cx| {
                            let st = host.state.clone();
                            range
                                .map(|row_ix| render_items_view_row(&st, row_ix, window, cx))
                                .collect()
                        },
                    )
                    .track_scroll(&scroll_handle)
                    .with_sizing_behavior(ListSizingBehavior::Infer)
                    .size_full()
                    .gap(grid.min_row_spacing);

                    let scrollbar = Scrollbar::vertical(&scroll_handle)
                        .id(ElementId::Name(format!("{}-iv-gscrollbar", self.id).into()));

                    container
                        .h(max_height)
                        .overflow_hidden()
                        .flex()
                        .flex_col()
                        .children(width_probe)
                        .child(
                            div()
                                .relative()
                                .flex_1()
                                .min_h_0()
                                .w_full()
                                .child(vlist)
                                .when(row_count > 0, |this| this.child(scrollbar)),
                        )
                        .a11y_disabled(self.disabled)
                } else {
                    let mut rows = Vec::with_capacity(row_count);
                    for row_ix in 0..row_count {
                        rows.push(render_items_view_row(&render_ctx, row_ix, window, cx));
                    }
                    container
                        .flex()
                        .flex_col()
                        .gap(grid.min_row_spacing)
                        .children(width_probe)
                        .children(rows)
                        .a11y_disabled(self.disabled)
                }
            }
            ItemsRepeaterLayout::LinedFlow(flow) => {
                let line_count = item_count.div_ceil(effective_columns);
                if let Some(max_height) = self.max_height {
                    let scroll_handle = self.scroll_handle.unwrap_or_else(|| {
                        window
                            .use_keyed_state(
                                ElementId::Name(format!("{}-iv-fscroll", self.id).into()),
                                cx,
                                |_, _| VirtualListScrollHandle::new(),
                            )
                            .read(cx)
                            .clone()
                    });
                    let host = window.use_keyed_state(
                        ElementId::Name(format!("{}-iv-fvhost", self.id).into()),
                        cx,
                        |_, _| VirtualItemsViewHost {
                            state: render_ctx.clone(),
                        },
                    );
                    host.update(cx, |h, _| {
                        h.state = render_ctx.clone();
                    });
                    let sizes: Rc<Vec<Size<Pixels>>> = Rc::new(
                        (0..line_count)
                            .map(|_| size(px(480.0), flow.line_height))
                            .collect(),
                    );
                    let vlist = v_virtual_list(
                        host,
                        ElementId::Name(format!("{}-iv-fvlist", self.id).into()),
                        sizes,
                        |host, range, window, cx| {
                            let st = host.state.clone();
                            range
                                .map(|line_ix| render_items_view_row(&st, line_ix, window, cx))
                                .collect()
                        },
                    )
                    .track_scroll(&scroll_handle)
                    .with_sizing_behavior(ListSizingBehavior::Infer)
                    .size_full()
                    .gap(flow.line_spacing);

                    let scrollbar = Scrollbar::vertical(&scroll_handle)
                        .id(ElementId::Name(format!("{}-iv-fscrollbar", self.id).into()));

                    container
                        .h(max_height)
                        .overflow_hidden()
                        .flex()
                        .flex_col()
                        .children(width_probe)
                        .child(
                            div()
                                .relative()
                                .flex_1()
                                .min_h_0()
                                .w_full()
                                .child(vlist)
                                .when(line_count > 0, |this| this.child(scrollbar)),
                        )
                        .a11y_disabled(self.disabled)
                } else {
                    let mut lines = Vec::with_capacity(line_count);
                    for line_ix in 0..line_count {
                        lines.push(render_items_view_row(&render_ctx, line_ix, window, cx));
                    }
                    container
                        .flex()
                        .flex_col()
                        .gap(flow.line_spacing)
                        .children(width_probe)
                        .children(lines)
                        .a11y_disabled(self.disabled)
                }
            }
        }
    }
}
