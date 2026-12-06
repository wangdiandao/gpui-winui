//! WinUI 3 `GridView` responsive tile grid with selection modes, Fluent check badge,
//! row-based `gpui_base::VirtualList` virtualization, and 2D roving keyboard navigation.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    AccessibleAction, AnyElement, App, Context, ElementId, FocusHandle, InteractiveElement,
    IntoElement, KeyDownEvent, ListSizingBehavior, ParentElement, Pixels, Render, RenderOnce, Role,
    SharedString, Size, StatefulInteractiveElement, Styled, Window, canvas, div,
    prelude::FluentBuilder as _, px, size,
};
use gpui_base::{Scrollbar, TestSupportExt as _, VirtualListScrollHandle, v_virtual_list};
use gpui_winui_components::display::{Icon, TextBlock};
use gpui_winui_foundation::{
    A11yDisabledExt as _, ColorRole, Density, TypeRole, WinUiTheme, current_winui_theme,
    resolve_color_role,
};
use gpui_winui_icons::IconName;

use crate::{
    collections::{
        helpers::{control_radius, move_grid_roving_focus},
        list_view::{ListSelectionMode, compute_next_selection},
    },
    support::{
        PointerState, animated_hsla, apply_a11y, attach_pointer_tracking, focus_visual_overlay,
        is_activation_key, is_keyboard_focused, is_primary_shortcut_modifier, row_for_direction,
    },
};

type SelectionChangeHandler = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;
type ItemClickHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type ContentBuilder = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// One tile item displayed inside a [`GridView`].
pub struct GridViewItem {
    /// Stable unique identifier reported in selection callbacks.
    pub id: SharedString,
    /// Primary title displayed on the tile.
    pub title: SharedString,
    /// Optional secondary subtitle displayed beneath `title`.
    pub subtitle: Option<SharedString>,
    /// Optional leading Fluent icon rendered in the tile header.
    pub icon: Option<IconName>,
    /// Optional custom body element rendered inside the tile.
    pub content: Option<AnyElement>,
    /// Optional lazy body builder (useful for large virtualized grids).
    content_builder: Option<ContentBuilder>,
    /// Disables selection and activation for this tile.
    pub disabled: bool,
    /// Optional accessible name override (defaults to `title`).
    pub accessibility_label: Option<SharedString>,
    /// Optional Windows UIA `AutomationId`.
    pub accessibility_id: Option<SharedString>,
}

impl GridViewItem {
    /// Creates a new enabled [`GridViewItem`] with a stable `id` and `title`.
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: None,
            icon: None,
            content: None,
            content_builder: None,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
        }
    }

    /// Sets secondary caption text below the title.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Sets a Fluent icon for the tile.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Supplies custom content rendered inside the tile body.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Supplies a lazy custom body builder invoked only when this tile is visible.
    pub fn content_builder(
        mut self,
        builder: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.content_builder = Some(Rc::new(builder));
        self
    }

    /// Disables this tile.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Overrides the accessible label exposed to assistive technology.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for this tile.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }
}

#[derive(Default)]
struct GridViewInternalState {
    focus_handles: Vec<FocusHandle>,
    anchor_index: Option<usize>,
    measured_width: Option<Pixels>,
}

struct VirtualGridHost {
    state: Rc<GridViewRenderContext>,
}

impl Render for VirtualGridHost {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

struct GridViewRenderContext {
    grid_id: ElementId,
    items: RefCell<Vec<Option<GridViewItem>>>,
    all_ids: Vec<SharedString>,
    enabled_flags: Vec<bool>,
    selected_ids: Vec<SharedString>,
    selection_mode: ListSelectionMode,
    grid_disabled: bool,
    tile_width: Pixels,
    tile_min_height: Pixels,
    gap: Pixels,
    columns: usize,
    is_compact: bool,
    theme: WinUiTheme,
    focus_handles: Vec<FocusHandle>,
    anchor_index: Option<usize>,
    state_entity: gpui::Entity<GridViewInternalState>,
    on_selection_change: Option<SelectionChangeHandler>,
    on_item_click: Option<ItemClickHandler>,
}

fn render_grid_tile(
    ctx: &GridViewRenderContext,
    ix: usize,
    item: GridViewItem,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let direction = ctx.theme.layout.direction;
    let radius = control_radius();
    let accent = resolve_color_role(ColorRole::AccentFillDefault, &ctx.theme);
    let on_accent = resolve_color_role(ColorRole::TextOnAccentFillPrimary, &ctx.theme);
    let card_bg = resolve_color_role(ColorRole::CardBackgroundFillDefault, &ctx.theme);
    let card_hover = resolve_color_role(ColorRole::ControlFillSecondary, &ctx.theme);
    let card_active = resolve_color_role(ColorRole::ControlFillTertiary, &ctx.theme);
    let card_disabled = resolve_color_role(ColorRole::ControlFillDisabled, &ctx.theme);
    let card_border = resolve_color_role(ColorRole::CardStrokeDefault, &ctx.theme);

    let disabled = ctx.grid_disabled || item.disabled;
    let selected = ctx.selection_mode != ListSelectionMode::None
        && ctx.selected_ids.iter().any(|id| id == &item.id);
    let focus_handle = ctx.focus_handles[ix].clone();
    let focus_visible = !disabled && is_keyboard_focused(&focus_handle, window);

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

    let tile_id = ElementId::Name(format!("{}-tile-{}", ctx.grid_id, item.id).into());
    let tile_pointer = PointerState::use_state(&tile_id, window, cx);
    let (hovered, pressed) = PointerState::snapshot(&tile_pointer, disabled, cx);
    let tile_bg = animated_hsla(
        &tile_id,
        card_bg,
        card_hover,
        card_active,
        card_disabled,
        hovered,
        pressed,
        disabled,
        &ctx.theme,
        window,
        cx,
    );
    let a11y_label = item
        .accessibility_label
        .unwrap_or_else(|| item.title.clone());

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
    let base_pad = if ctx.is_compact { 10.0 } else { 12.0 };
    let pad = if selected { base_pad - 1.0 } else { base_pad };

    // Selectable tiles mirror `ListBox`: expose `aria_selected` so Windows UIA publishes
    // `SelectionItemPattern` (`IsSelected` / `Select`, routed to the explicit AccessKit `Click`
    // listener below) and reports `selected` on active tiles. `ListSelectionMode::None` keeps
    // `aria_selected` unset so `accesskit_consumer::is_invocable()` exposes `InvokePattern`.
    let mut tile = apply_a11y(
        div().id(tile_id).test_support(),
        Role::ListItem,
        Some(a11y_label),
        item.subtitle.clone(),
        item.accessibility_id,
    )
    .aria_position_in_set(ix + 1)
    .aria_size_of_set(ctx.all_ids.len())
    .when(ctx.selection_mode != ListSelectionMode::None, |tile| {
        tile.aria_selected(selected)
    })
    .relative()
    .w(ctx.tile_width)
    .min_h(ctx.tile_min_height)
    .flex_shrink_0()
    .p(px(pad))
    .rounded(radius)
    .bg(tile_bg)
    .border(if selected { px(2.0) } else { px(1.0) })
    .border_color(if selected { accent_border } else { card_border })
    .flex()
    .flex_col()
    .justify_between()
    .gap(px(6.0));

    if !disabled {
        let all_ids = ctx.all_ids.clone();
        let current_selected = ctx.selected_ids.clone();
        let selection_mode = ctx.selection_mode;
        let anchor_index = ctx.anchor_index;
        let state_entity = ctx.state_entity.clone();
        let on_selection_change = ctx.on_selection_change.clone();
        let on_item_click = ctx.on_item_click.clone();
        let item_id = item.id.clone();

        let activate = Rc::new(
            move |ctrl: bool, shift: bool, window: &mut Window, cx: &mut App| {
                if let Some(cb) = on_item_click.as_ref() {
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
                    if let Some(cb) = on_selection_change.as_ref() {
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
        let columns = ctx.columns;

        tile = attach_pointer_tracking(tile, tile_pointer, false)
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
                if move_grid_roving_focus(&pairs, columns, key, direction, window, cx).is_some() {
                    cx.stop_propagation();
                }
            });
    }

    let mut header = row_for_direction(div().items_center().justify_between(), direction);
    if let Some(icon) = item.icon {
        header = header.child(Icon::new(icon).size(px(20.0)).filled(selected).color_spec(
            if selected && !disabled {
                ColorRole::AccentTextFillPrimary
            } else {
                fg_role
            },
        ));
    } else {
        header = header.child(div());
    }

    if selected {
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
    } else if ctx.selection_mode == ListSelectionMode::Multiple {
        let cb_bg = resolve_color_role(
            if disabled {
                ColorRole::ControlOnImageFillDisabled
            } else if pressed {
                ColorRole::ControlOnImageFillTertiary
            } else if hovered {
                ColorRole::ControlOnImageFillSecondary
            } else {
                ColorRole::ControlOnImageFillDefault
            },
            &ctx.theme,
        );
        let cb_border = resolve_color_role(
            if disabled || pressed {
                ColorRole::ControlStrongStrokeDisabled
            } else {
                ColorRole::ControlStrongStrokeDefault
            },
            &ctx.theme,
        );
        header = header.child(
            div()
                .size(px(20.0))
                .flex_shrink_0()
                .rounded(px(3.0))
                .border_1()
                .border_color(cb_border)
                .bg(cb_bg),
        );
    }
    tile = tile.child(header);

    if let Some(content) = item.content {
        tile = tile.child(content);
    } else if let Some(builder) = item.content_builder {
        tile = tile.child(builder(window, cx));
    }

    let mut footer = div().flex().flex_col().gap(px(2.0)).child(
        TextBlock::new(item.title)
            .type_role(TypeRole::BodyStrong)
            .color(fg_role)
            .truncate(true),
    );
    if let Some(subtitle) = item.subtitle {
        footer = footer.child(
            TextBlock::new(subtitle)
                .type_role(TypeRole::Caption)
                .color(sub_role)
                .truncate(true),
        );
    }
    tile = tile.child(footer);

    if let Some(overlay) = focus_visual_overlay(focus_visible, radius, &ctx.theme) {
        tile = tile.child(overlay);
    }

    tile.a11y_disabled(disabled).into_any_element()
}

fn render_grid_row(
    ctx: &GridViewRenderContext,
    row_ix: usize,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let start = row_ix * ctx.columns;
    let end = (start + ctx.columns).min(ctx.all_ids.len());
    let mut items_guard = ctx.items.borrow_mut();
    let mut tiles = Vec::with_capacity(end.saturating_sub(start));
    for ix in start..end {
        if let Some(item) = items_guard[ix].take() {
            tiles.push(render_grid_tile(ctx, ix, item, window, cx));
        }
    }
    drop(items_guard);

    row_for_direction(
        div().w_full().flex_shrink_0().gap(ctx.gap),
        ctx.theme.layout.direction,
    )
        .children(tiles)
        .into_any_element()
}

/// WinUI 3 `GridView` rendering a responsive tile grid with selection modes,
/// row-based `gpui_base::VirtualList` virtualization, and 2D keyboard roving focus.
#[derive(IntoElement)]
pub struct GridView {
    id: ElementId,
    items: Vec<GridViewItem>,
    selection_mode: ListSelectionMode,
    selected_ids: Vec<SharedString>,
    tile_width: Option<Pixels>,
    tile_min_height: Option<Pixels>,
    columns: Option<usize>,
    max_height: Option<Pixels>,
    scroll_handle: Option<VirtualListScrollHandle>,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_selection_change: Option<SelectionChangeHandler>,
    on_item_click: Option<ItemClickHandler>,
}

impl GridView {
    /// Creates a new [`GridView`] with [`ListSelectionMode::Single`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            selection_mode: ListSelectionMode::Single,
            selected_ids: Vec::new(),
            tile_width: None,
            tile_min_height: None,
            columns: None,
            max_height: None,
            scroll_handle: None,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
            on_selection_change: None,
            on_item_click: None,
        }
    }

    /// Appends a [`GridViewItem`].
    pub fn item(mut self, item: GridViewItem) -> Self {
        self.items.push(item);
        self
    }

    /// Appends multiple [`GridViewItem`]s.
    pub fn items(mut self, items: impl IntoIterator<Item = GridViewItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Sets the selection mode (`None`, `Single`, `Multiple`, or `Extended`).
    pub fn selection_mode(mut self, mode: ListSelectionMode) -> Self {
        self.selection_mode = mode;
        self
    }

    /// Sets a single controlled selected tile identifier.
    pub fn selected_id(mut self, id: Option<impl Into<SharedString>>) -> Self {
        self.selected_ids = id.map(Into::into).into_iter().collect();
        self
    }

    /// Sets the controlled list of selected tile identifiers.
    pub fn selected_ids(mut self, ids: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.selected_ids = ids.into_iter().map(Into::into).collect();
        self
    }

    /// Overrides the fixed tile width (defaults to `168 epx` Standard / `140 epx` Compact).
    pub fn tile_width(mut self, width: impl Into<Pixels>) -> Self {
        self.tile_width = Some(width.into());
        self
    }

    /// Overrides the minimum tile height (defaults to `92 epx` Standard / `74 epx` Compact).
    pub fn tile_min_height(mut self, height: impl Into<Pixels>) -> Self {
        self.tile_min_height = Some(height.into());
        self
    }

    /// Sets an explicit column count for grid rows and 2D Up/Down keyboard navigation.
    ///
    /// When omitted, columns are computed automatically from the container width and `tile_width`.
    pub fn columns(mut self, columns: usize) -> Self {
        self.columns = Some(columns.max(1));
        self
    }

    /// Constrains the grid viewport height and activates row-based `gpui_base::VirtualList` virtualization.
    pub fn max_height(mut self, height: impl Into<Pixels>) -> Self {
        self.max_height = Some(height.into());
        self
    }

    /// Attaches a caller-owned [`VirtualListScrollHandle`] for programmatic scrolling.
    pub fn track_scroll(mut self, handle: &VirtualListScrollHandle) -> Self {
        self.scroll_handle = Some(handle.clone());
        self
    }

    /// Disables all tiles in the grid.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the accessible label for the grid container.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for the grid container.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Registers a controlled callback invoked with the next selected tile IDs.
    pub fn on_selection_change(
        mut self,
        callback: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selection_change = Some(Rc::new(callback));
        self
    }

    /// Registers a callback invoked when an enabled tile is activated.
    pub fn on_item_click(
        mut self,
        callback: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_item_click = Some(Rc::new(callback));
        self
    }
}

impl RenderOnce for GridView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let direction = theme.layout.direction;
        let is_compact = theme.layout.density == Density::Compact;
        let tile_width = self
            .tile_width
            .unwrap_or_else(|| px(if is_compact { 140.0 } else { 168.0 }));
        let tile_min_height = self
            .tile_min_height
            .unwrap_or_else(|| px(if is_compact { 74.0 } else { 92.0 }));
        let gap = px(theme.layout.metrics().item_spacing);

        let state_entity = window.use_keyed_state(
            ElementId::Name(format!("{}-grid-state", self.id).into()),
            cx,
            |_, _| GridViewInternalState::default(),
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

        let effective_cols = self.columns.unwrap_or_else(|| {
            if let Some(width) = measured_width {
                let w = f32::from(width);
                let tw = f32::from(tile_width).max(1.0);
                let g = f32::from(gap).max(0.0);
                ((w + g) / (tw + g)).floor().max(1.0) as usize
            } else {
                3.min(item_count.max(1))
            }
        });

        let all_ids: Vec<SharedString> = self.items.iter().map(|i| i.id.clone()).collect();
        let enabled_flags: Vec<bool> = self
            .items
            .iter()
            .map(|i| !self.disabled && !i.disabled)
            .collect();

        let render_ctx = Rc::new(GridViewRenderContext {
            grid_id: self.id.clone(),
            items: RefCell::new(self.items.into_iter().map(Some).collect()),
            all_ids,
            enabled_flags,
            selected_ids: self.selected_ids,
            selection_mode: self.selection_mode,
            grid_disabled: self.disabled,
            tile_width,
            tile_min_height,
            gap,
            columns: effective_cols,
            is_compact,
            theme,
            focus_handles,
            anchor_index,
            state_entity: state_entity.clone(),
            on_selection_change: self.on_selection_change,
            on_item_click: self.on_item_click,
        });

        // Width probe for automatic responsive column calculation when `columns` is not pinned.
        let state_for_probe = state_entity;
        let width_probe = self.columns.is_none().then(|| {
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

        let container = apply_a11y(
            div().id(self.id.clone()).test_support(),
            Role::Grid,
            self.accessibility_label,
            None,
            self.accessibility_id,
        )
        .relative()
        .w_full();

        if let Some(max_height) = self.max_height {
            let row_count = item_count.div_ceil(effective_cols);
            let scroll_handle = self.scroll_handle.unwrap_or_else(|| {
                window
                    .use_keyed_state(
                        ElementId::Name(format!("{}-grid-scroll", self.id).into()),
                        cx,
                        |_, _| VirtualListScrollHandle::new(),
                    )
                    .read(cx)
                    .clone()
            });
            let host = window.use_keyed_state(
                ElementId::Name(format!("{}-grid-vhost", self.id).into()),
                cx,
                |_, _| VirtualGridHost {
                    state: render_ctx.clone(),
                },
            );
            host.update(cx, |h, _| {
                h.state = render_ctx.clone();
            });

            let est_row_width =
                tile_width * effective_cols as f32 + gap * effective_cols.saturating_sub(1) as f32;
            let row_sizes: Rc<Vec<Size<Pixels>>> = Rc::new(
                (0..row_count)
                    .map(|_| size(est_row_width, tile_min_height))
                    .collect(),
            );
            let vlist = v_virtual_list(
                host,
                ElementId::Name(format!("{}-grid-vlist", self.id).into()),
                row_sizes,
                |host, visible_range, window, cx| {
                    let state = host.state.clone();
                    visible_range
                        .map(|row_ix| render_grid_row(&state, row_ix, window, cx))
                        .collect()
                },
            )
            .track_scroll(&scroll_handle)
            .with_sizing_behavior(ListSizingBehavior::Infer)
            .size_full()
            .gap(gap);

            let scrollbar = Scrollbar::vertical(&scroll_handle).id(ElementId::Name(
                format!("{}-grid-scrollbar", self.id).into(),
            ));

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
            let row_count = item_count.div_ceil(effective_cols);
            if self.columns.is_some() {
                let mut rows = Vec::with_capacity(row_count);
                for row_ix in 0..row_count {
                    rows.push(render_grid_row(&render_ctx, row_ix, window, cx));
                }
                container
                    .flex()
                    .flex_col()
                    .gap(gap)
                    .children(rows)
                    .a11y_disabled(self.disabled)
            } else {
                let mut tiles = Vec::with_capacity(item_count);
                let mut items_guard = render_ctx.items.borrow_mut();
                for ix in 0..item_count {
                    if let Some(item) = items_guard[ix].take() {
                        tiles.push(render_grid_tile(&render_ctx, ix, item, window, cx));
                    }
                }
                drop(items_guard);
                container
                    .flex()
                    .flex_col()
                    .children(width_probe)
                    .child(
                        row_for_direction(div().w_full().flex_wrap().gap(gap), direction)
                            .children(tiles),
                    )
                    .a11y_disabled(self.disabled)
            }
        }
    }
}
