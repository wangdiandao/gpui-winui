//! WinUI 3 `DataGrid` backed by `gpui_base::Table` and `gpui_base::VirtualList` with sortable
//! and resizable column headers, single/multi-select modes, custom cell renderers,
//! alternating/hover row styling, and roving keyboard navigation.

use std::{collections::HashMap, rc::Rc};

use gpui::{
    AccessibleAction, AnyElement, App, Axis, Context, ElementId, FocusHandle, InteractiveElement,
    IntoElement, KeyDownEvent, ListSizingBehavior, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, ParentElement, Pixels, Render, RenderOnce, Role, SharedString, Size,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _, px, size,
};
use gpui_base::{
    Scrollbar, Table, TableBody, TableHead, TableHeader, TestSupportExt as _,
    VirtualListScrollHandle, v_virtual_list,
};
use gpui_winui_components::display::{Icon, TextBlock};
use gpui_winui_foundation::{
    A11yDisabledExt as _, ColorRole, Direction, TypeRole, WinUiTheme, current_winui_theme,
    move_roving_focus, resolve_color_role,
};
use gpui_winui_icons::IconName;

use crate::{
    collections::{
        helpers::{control_radius, list_selection_checkbox, selection_indicator_pill},
        list_view::{ListSelectionMode, compute_next_selection},
    },
    support::{
        PointerState, animated_hsla, attach_pointer_tracking, focus_visual_overlay,
        is_activation_key, is_keyboard_focused, is_primary_shortcut_modifier, row_for_direction,
        subtle_selected_border,
    },
};

type SortHandler = Rc<dyn Fn(&(SharedString, SortDirection), &mut Window, &mut App)>;
type SelectHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type SelectionChangeHandler = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;
type ColumnResizeHandler = Rc<dyn Fn(&(SharedString, Pixels), &mut Window, &mut App)>;
type RowCellRenderer = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;
type ColumnCellRenderer = Rc<dyn Fn(&DataGridRow, usize, &mut Window, &mut App) -> AnyElement>;
type CellActivateHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// Column sort direction for [`DataGrid`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SortDirection {
    /// Ascending order (`A -> Z`, smallest to largest).
    Ascending,
    /// Descending order (`Z -> A`, largest to smallest).
    Descending,
}

impl SortDirection {
    /// Returns the opposite sort direction.
    pub const fn toggle(self) -> Self {
        match self {
            Self::Ascending => Self::Descending,
            Self::Descending => Self::Ascending,
        }
    }
}

/// Column definition for [`DataGrid`].
#[derive(Clone)]
pub struct DataGridColumn {
    /// Stable column key reported in [`DataGrid::on_sort`] and [`DataGrid::on_column_resize`].
    pub key: SharedString,
    /// Visible column header title.
    pub title: SharedString,
    /// Optional fixed logical width (otherwise flex-1 proportional until resized).
    pub width: Option<Pixels>,
    /// Minimum column width when resized interactively (defaults to `60 epx`).
    pub min_width: Pixels,
    /// Optional maximum column width when resized interactively.
    pub max_width: Option<Pixels>,
    /// Whether users can drag or keyboard-resize this column's width (defaults to `true`).
    pub resizable: bool,
    /// Whether clicking the column header toggles sorting.
    pub sortable: bool,
    /// Right/end-aligns numeric cells when `true`.
    pub align_end: bool,
    /// Optional custom cell renderer template applied to every row in this column.
    cell_renderer: Option<ColumnCellRenderer>,
    /// Optional accessible label override for the column header.
    pub accessibility_label: Option<SharedString>,
    /// Optional Windows UIA `AutomationId` for the column header.
    pub accessibility_id: Option<SharedString>,
}

impl std::fmt::Debug for DataGridColumn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DataGridColumn")
            .field("key", &self.key)
            .field("title", &self.title)
            .field("width", &self.width)
            .field("min_width", &self.min_width)
            .field("max_width", &self.max_width)
            .field("resizable", &self.resizable)
            .field("sortable", &self.sortable)
            .field("align_end", &self.align_end)
            .field("has_cell_renderer", &self.cell_renderer.is_some())
            .field("accessibility_label", &self.accessibility_label)
            .field("accessibility_id", &self.accessibility_id)
            .finish()
    }
}

impl DataGridColumn {
    /// Creates a new [`DataGridColumn`] (`sortable = true`, `resizable = true` by default).
    pub fn new(key: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            width: None,
            min_width: px(60.0),
            max_width: None,
            resizable: true,
            sortable: true,
            align_end: false,
            cell_renderer: None,
            accessibility_label: None,
            accessibility_id: None,
        }
    }

    /// Sets an explicit logical column width.
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// Sets the minimum allowed width during interactive column resizing (defaults to `60 epx`).
    pub fn min_width(mut self, width: impl Into<Pixels>) -> Self {
        self.min_width = width.into().max(px(32.0));
        self
    }

    /// Sets an optional maximum allowed width during interactive column resizing.
    pub fn max_width(mut self, width: impl Into<Pixels>) -> Self {
        self.max_width = Some(width.into());
        self
    }

    /// Enables or disables interactive column resizing (defaults to `true`).
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    /// Enables or disables header click sorting.
    pub fn sortable(mut self, sortable: bool) -> Self {
        self.sortable = sortable;
        self
    }

    /// Aligns header and cell contents to the logical end edge (useful for numbers).
    pub fn align_end(mut self, align_end: bool) -> Self {
        self.align_end = align_end;
        self
    }

    /// Supplies a custom cell renderer invoked for every row rendered in this column.
    pub fn cell_renderer(
        mut self,
        renderer: impl Fn(&DataGridRow, usize, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.cell_renderer = Some(Rc::new(renderer));
        self
    }

    /// Sets a custom accessible name for the column header.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for the column header.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }
}

/// One data row inside a [`DataGrid`].
#[derive(Clone)]
pub struct DataGridRow {
    /// Stable row identifier reported in [`DataGrid::on_select`] and [`DataGrid::on_selection_change`].
    pub id: SharedString,
    /// Ordered cell text values matching the grid's columns.
    pub cells: Vec<SharedString>,
    /// Optional per-column custom cell renderers overriding `cells[col_ix]` text rendering.
    cell_renderers: Vec<Option<RowCellRenderer>>,
    /// Disables selection for this row.
    pub disabled: bool,
    /// Optional accessible label override for the row.
    pub accessibility_label: Option<SharedString>,
    /// Optional Windows UIA `AutomationId` for the row.
    pub accessibility_id: Option<SharedString>,
}

impl std::fmt::Debug for DataGridRow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DataGridRow")
            .field("id", &self.id)
            .field("cells", &self.cells)
            .field(
                "custom_cell_count",
                &self.cell_renderers.iter().filter(|r| r.is_some()).count(),
            )
            .field("disabled", &self.disabled)
            .field("accessibility_label", &self.accessibility_label)
            .field("accessibility_id", &self.accessibility_id)
            .finish()
    }
}

impl DataGridRow {
    /// Creates a new enabled [`DataGridRow`] with ordered cell strings.
    pub fn new(
        id: impl Into<SharedString>,
        cells: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        Self {
            id: id.into(),
            cells: cells.into_iter().map(Into::into).collect(),
            cell_renderers: Vec::new(),
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
        }
    }

    /// Supplies a custom cell renderer for column `col_ix`, overriding plain string rendering
    /// while retaining `cells[col_ix]` for sorting and accessibility labels.
    pub fn cell_renderer(
        mut self,
        col_ix: usize,
        renderer: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        if self.cell_renderers.len() <= col_ix {
            self.cell_renderers.resize(col_ix + 1, None);
        }
        self.cell_renderers[col_ix] = Some(Rc::new(renderer));
        self
    }

    /// Disables selection for this row.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Overrides the accessible label for this row.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for this row.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }
}

#[derive(Clone)]
struct ColumnResizeDrag {
    col_key: SharedString,
    start_x: Pixels,
    start_width: Pixels,
    min_width: Pixels,
    max_width: Option<Pixels>,
}

#[derive(Default)]
struct DataGridInternalState {
    header_handles: Vec<FocusHandle>,
    resize_handles: Vec<FocusHandle>,
    row_handles: Vec<FocusHandle>,
    anchor_index: Option<usize>,
    column_widths: HashMap<SharedString, Pixels>,
    active_resize: Option<ColumnResizeDrag>,
}

struct VirtualDataGridHost {
    state: Rc<DataGridRenderContext>,
}

impl Render for VirtualDataGridHost {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

struct DataGridRenderContext {
    grid_id: ElementId,
    columns: Vec<DataGridColumn>,
    resolved_widths: Vec<Option<Pixels>>,
    rows: Vec<DataGridRow>,
    all_row_ids: Vec<SharedString>,
    row_enabled_flags: Vec<bool>,
    selected_row_ids: Vec<SharedString>,
    selection_mode: ListSelectionMode,
    striped: bool,
    grid_disabled: bool,
    row_height: Pixels,
    theme: WinUiTheme,
    row_handles: Vec<FocusHandle>,
    anchor_index: Option<usize>,
    state_entity: gpui::Entity<DataGridInternalState>,
    on_select: Option<SelectHandler>,
    on_selection_change: Option<SelectionChangeHandler>,
}

fn clamp_col_width(width: Pixels, min_width: Pixels, max_width: Option<Pixels>) -> Pixels {
    let clamped = width.max(min_width);
    match max_width {
        Some(max_w) => clamped.min(max_w.max(min_width)),
        None => clamped,
    }
}

fn render_data_grid_row(
    ctx: &DataGridRenderContext,
    row_ix: usize,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let row_data = &ctx.rows[row_ix];
    let direction = ctx.theme.layout.direction;
    let radius = control_radius();
    let card_bg = resolve_color_role(ColorRole::CardBackgroundFillDefault, &ctx.theme);
    let alt_bg = resolve_color_role(ColorRole::CardBackgroundFillSecondary, &ctx.theme);
    let divider = resolve_color_role(ColorRole::DividerStrokeDefault, &ctx.theme);
    let hover_bg = resolve_color_role(ColorRole::SubtleFillSecondary, &ctx.theme);
    let active_bg = resolve_color_role(ColorRole::SubtleFillTertiary, &ctx.theme);

    let disabled = ctx.grid_disabled || row_data.disabled;
    let selected = ctx.selection_mode != ListSelectionMode::None
        && ctx.selected_row_ids.iter().any(|sel| sel == &row_data.id);
    let handle = ctx.row_handles[row_ix].clone();
    let focus_visible = !disabled && is_keyboard_focused(&handle, window);

    let base_bg = if selected {
        hover_bg
    } else if ctx.striped && row_ix % 2 == 1 {
        alt_bg
    } else {
        card_bg
    };
    let row_hover_bg = if selected { active_bg } else { hover_bg };
    let row_active_bg = if selected { hover_bg } else { active_bg };
    let fg_role = if disabled {
        ColorRole::TextFillDisabled
    } else {
        ColorRole::TextFillPrimary
    };

    let row_label = row_data
        .accessibility_label
        .clone()
        .unwrap_or_else(|| SharedString::from(row_data.cells.join(", ")));

    let row_el_id = ElementId::Name(format!("{}-row-{}", ctx.grid_id, row_data.id).into());
    let row_pointer = PointerState::use_state(&row_el_id, window, cx);
    let (hovered, pressed) = PointerState::snapshot(&row_pointer, disabled, cx);
    let animated_row_bg = animated_hsla(
        &row_el_id,
        base_bg,
        row_hover_bg,
        row_active_bg,
        base_bg,
        hovered,
        pressed,
        disabled,
        &ctx.theme,
        window,
        cx,
    );

    // Data rows expose `Role::Row` (UIA `DataItem`, localized "row") with an explicit AccessKit
    // `Click` listener so Windows UIA `InvokePattern` activates/selects the row. Each data cell
    // below exposes `Role::GridCell` (UIA `SelectionItemPattern`) with `aria_selected`, so
    // `desktop_select` works and selected rows report `selected` on their cells.
    let mut row = div()
        .id(row_el_id)
        .test_support()
        .role(Role::Row)
        .aria_row_index(row_ix + 2)
        .aria_label(row_label)
        .relative()
        .w_full()
        .flex_shrink_0()
        .min_h(ctx.row_height)
        .px(px(8.0))
        .bg(animated_row_bg)
        .border_b_1()
        .border_color(if selected {
            subtle_selected_border(true, &ctx.theme)
        } else {
            divider
        })
        .items_center()
        .gap(px(8.0));

    row = row_for_direction(row, direction);
    if let Some(a11y_id) = row_data.accessibility_id.clone() {
        row = row.accessibility_id(a11y_id);
    }

    let mut cell_activate: Option<CellActivateHandler> = None;
    if !disabled {
        let row_id = row_data.id.clone();
        let all_ids = ctx.all_row_ids.clone();
        let current_selected = ctx.selected_row_ids.clone();
        let selection_mode = ctx.selection_mode;
        let anchor_index = ctx.anchor_index;
        let state_entity = ctx.state_entity.clone();
        let on_select = ctx.on_select.clone();
        let on_selection_change = ctx.on_selection_change.clone();

        let activate = Rc::new(
            move |ctrl: bool, shift: bool, window: &mut Window, cx: &mut App| {
                if let Some(cb) = on_select.as_ref() {
                    cb(&row_id, window, cx);
                }
                if let Some((next, next_anchor)) = compute_next_selection(
                    selection_mode,
                    &all_ids,
                    &current_selected,
                    anchor_index,
                    row_ix,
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
        let activate_cell = activate.clone();
        cell_activate = Some(Rc::new(move |window: &mut Window, cx: &mut App| {
            activate_cell(false, false, window, cx);
        }));
        let row_handles = ctx.row_handles.clone();
        let row_enabled_flags = ctx.row_enabled_flags.clone();

        row = attach_pointer_tracking(row, row_pointer, false)
            .track_focus(&handle)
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
                let pairs: Vec<(&FocusHandle, bool)> = row_handles
                    .iter()
                    .zip(row_enabled_flags.iter().copied())
                    .collect();
                if move_roving_focus(&pairs, key, Axis::Vertical, direction, window, cx).is_some() {
                    cx.stop_propagation();
                }
            });
    }

    if ctx.selection_mode != ListSelectionMode::None {
        row = row.child(selection_indicator_pill(
            selected,
            disabled,
            px(16.0),
            &ctx.theme,
        ));
    }
    if ctx.selection_mode == ListSelectionMode::Multiple {
        row = row.child(list_selection_checkbox(
            selected, hovered, pressed, disabled, &ctx.theme,
        ));
    }

    for (col_ix, col) in ctx.columns.iter().enumerate() {
        let mut cell = div()
            .id(ElementId::Name(
                format!("{}-cell-{}-{}", ctx.grid_id, row_data.id, col.key).into(),
            ))
            .test_support()
            .role(Role::GridCell)
            .aria_column_index(col_ix + 1)
            .when(ctx.selection_mode != ListSelectionMode::None, |cell| {
                cell.aria_selected(selected)
            })
            .min_w_0()
            .px(px(6.0))
            .flex()
            .items_center();
        if let Some(activate) = cell_activate.clone() {
            cell = cell.on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                activate(window, cx);
            });
        }

        if col.align_end {
            cell = cell.justify_end();
        }
        if let Some(width) = ctx.resolved_widths[col_ix] {
            cell = cell.w(width).flex_shrink_0();
        } else {
            cell = cell.flex_1();
        }

        if let Some(Some(row_renderer)) = row_data.cell_renderers.get(col_ix) {
            cell = cell.child(row_renderer(window, cx));
        } else if let Some(col_renderer) = col.cell_renderer.as_ref() {
            cell = cell.child(col_renderer(row_data, col_ix, window, cx));
        } else {
            let text = row_data.cells.get(col_ix).cloned().unwrap_or_default();
            cell = cell.child(
                TextBlock::new(text)
                    .type_role(TypeRole::Body)
                    .color(fg_role)
                    .truncate(true),
            );
        }
        row = row.child(cell);
    }

    if let Some(overlay) = focus_visual_overlay(focus_visible, radius, &ctx.theme) {
        row = row.child(overlay);
    }

    row.a11y_disabled(disabled).into_any_element()
}

/// WinUI 3 `DataGrid` backed by `gpui_base::Table` and optional `gpui_base::VirtualList`
/// virtualization, with sortable and resizable column headers, single/multiple/extended selection,
/// custom cell renderers, alternating row striping, and roving keyboard navigation.
#[derive(IntoElement)]
pub struct DataGrid {
    id: ElementId,
    columns: Vec<DataGridColumn>,
    rows: Vec<DataGridRow>,
    sort: Option<(SharedString, SortDirection)>,
    selection_mode: ListSelectionMode,
    selected_row_ids: Vec<SharedString>,
    max_height: Option<Pixels>,
    scroll_handle: Option<VirtualListScrollHandle>,
    striped: bool,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_sort: Option<SortHandler>,
    on_select: Option<SelectHandler>,
    on_selection_change: Option<SelectionChangeHandler>,
    on_column_resize: Option<ColumnResizeHandler>,
}

impl DataGrid {
    /// Creates a new [`DataGrid`] with alternating row striping and [`ListSelectionMode::Single`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            columns: Vec::new(),
            rows: Vec::new(),
            sort: None,
            selection_mode: ListSelectionMode::Single,
            selected_row_ids: Vec::new(),
            max_height: None,
            scroll_handle: None,
            striped: true,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
            on_sort: None,
            on_select: None,
            on_selection_change: None,
            on_column_resize: None,
        }
    }

    /// Appends a [`DataGridColumn`].
    pub fn column(mut self, column: DataGridColumn) -> Self {
        self.columns.push(column);
        self
    }

    /// Appends multiple [`DataGridColumn`]s.
    pub fn columns(mut self, columns: impl IntoIterator<Item = DataGridColumn>) -> Self {
        self.columns.extend(columns);
        self
    }

    /// Appends a [`DataGridRow`].
    pub fn row(mut self, row: DataGridRow) -> Self {
        self.rows.push(row);
        self
    }

    /// Appends multiple [`DataGridRow`]s.
    pub fn rows(mut self, rows: impl IntoIterator<Item = DataGridRow>) -> Self {
        self.rows.extend(rows);
        self
    }

    /// Sets the active controlled sort column key and [`SortDirection`].
    pub fn sort(mut self, column_key: impl Into<SharedString>, direction: SortDirection) -> Self {
        self.sort = Some((column_key.into(), direction));
        self
    }

    /// Clears or sets the active sort state from an `Option`.
    pub fn sort_option(mut self, sort: Option<(SharedString, SortDirection)>) -> Self {
        self.sort = sort;
        self
    }

    /// Sets the row [`ListSelectionMode`] (`None`, `Single`, `Multiple`, or `Extended`).
    pub fn selection_mode(mut self, mode: ListSelectionMode) -> Self {
        self.selection_mode = mode;
        self
    }

    /// Sets a single controlled selected row identifier.
    pub fn selected_row_id(mut self, id: Option<impl Into<SharedString>>) -> Self {
        self.selected_row_ids = id.map(Into::into).into_iter().collect();
        self
    }

    /// Sets multiple controlled selected row identifiers.
    pub fn selected_row_ids(
        mut self,
        ids: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.selected_row_ids = ids.into_iter().map(Into::into).collect();
        self
    }

    /// Constrains the data body viewport height and activates `gpui_base::VirtualList` virtualization.
    pub fn max_height(mut self, height: impl Into<Pixels>) -> Self {
        self.max_height = Some(height.into());
        self
    }

    /// Attaches a caller-owned [`VirtualListScrollHandle`] for programmatic scrolling.
    pub fn track_scroll(mut self, handle: &VirtualListScrollHandle) -> Self {
        self.scroll_handle = Some(handle.clone());
        self
    }

    /// Enables or disables alternating row surface tinting (defaults to `true`).
    pub fn striped(mut self, striped: bool) -> Self {
        self.striped = striped;
        self
    }

    /// Disables sorting, column resizing, and row selection across the grid.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the accessible label for the semantic table.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for the semantic table.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Registers a callback invoked when a sortable column header is activated.
    pub fn on_sort(
        mut self,
        callback: impl Fn(&(SharedString, SortDirection), &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_sort = Some(Rc::new(callback));
        self
    }

    /// Registers a callback invoked when an enabled row is activated.
    pub fn on_select(
        mut self,
        callback: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(callback));
        self
    }

    /// Registers a controlled callback invoked with the updated list of selected row IDs.
    pub fn on_selection_change(
        mut self,
        callback: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selection_change = Some(Rc::new(callback));
        self
    }

    /// Registers a callback invoked when a resizable column width changes via drag or keyboard.
    pub fn on_column_resize(
        mut self,
        callback: impl Fn(&(SharedString, Pixels), &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_column_resize = Some(Rc::new(callback));
        self
    }
}

impl RenderOnce for DataGrid {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let direction = theme.layout.direction;
        let radius = control_radius();
        let row_height = px(theme.layout.metrics().list_item_height);
        let header_height = px((theme.layout.metrics().list_item_height - 2.0).max(30.0));

        let card_bg = resolve_color_role(ColorRole::CardBackgroundFillDefault, &theme);
        let alt_bg = resolve_color_role(ColorRole::CardBackgroundFillSecondary, &theme);
        let border = resolve_color_role(ColorRole::ControlStrokeDefault, &theme);
        let divider = resolve_color_role(ColorRole::DividerStrokeDefault, &theme);
        let accent = resolve_color_role(ColorRole::AccentFillDefault, &theme);
        let hover_bg = resolve_color_role(ColorRole::SubtleFillSecondary, &theme);
        let active_bg = resolve_color_role(ColorRole::SubtleFillTertiary, &theme);

        let col_count = self.columns.len();
        let row_count = self.rows.len();

        let state_entity = window.use_keyed_state(
            ElementId::Name(format!("{}-dg-focus", self.id).into()),
            cx,
            |_, _| DataGridInternalState::default(),
        );
        state_entity.update(cx, |s, cx| {
            while s.header_handles.len() < col_count {
                s.header_handles.push(cx.focus_handle());
            }
            s.header_handles.truncate(col_count);
            while s.resize_handles.len() < col_count {
                s.resize_handles.push(cx.focus_handle());
            }
            s.resize_handles.truncate(col_count);
            while s.row_handles.len() < row_count {
                s.row_handles.push(cx.focus_handle());
            }
            s.row_handles.truncate(row_count);
        });
        let (header_handles, resize_handles, row_handles, anchor_index, stored_widths) = {
            let s = state_entity.read(cx);
            (
                s.header_handles.clone(),
                s.resize_handles.clone(),
                s.row_handles.clone(),
                s.anchor_index,
                s.column_widths.clone(),
            )
        };

        let resolved_widths: Vec<Option<Pixels>> = self
            .columns
            .iter()
            .map(|col| {
                stored_widths
                    .get(&col.key)
                    .copied()
                    .or(col.width)
                    .map(|w| clamp_col_width(w, col.min_width, col.max_width))
            })
            .collect();

        // Header row exposes `Role::Row` (row index 1, data rows start at 2) so the
        // `Role::ColumnHeader` cells sit inside a proper table row in UIA.
        let mut header_row = div()
            .id(ElementId::Name(format!("{}-header-row", self.id).into()))
            .test_support()
            .role(Role::Row)
            .aria_row_index(1)
            .w_full()
            .flex_shrink_0()
            .min_h(header_height)
            .px(px(8.0))
            .bg(alt_bg)
            .border_b_1()
            .border_color(divider)
            .items_center()
            .gap(px(8.0));
        header_row = row_for_direction(header_row, direction);
        // Reserve leading pill / checkbox width so headers align with data cells
        if self.selection_mode != ListSelectionMode::None {
            header_row = header_row.child(div().w(px(3.0)).flex_shrink_0());
        }
        if self.selection_mode == ListSelectionMode::Multiple {
            header_row = header_row.child(div().w(px(20.0)).flex_shrink_0());
        }

        for (col_ix, col) in self.columns.iter().enumerate() {
            let active_dir = self
                .sort
                .as_ref()
                .and_then(|(k, d)| (k == &col.key).then_some(*d));
            let next_dir = active_dir.map_or(SortDirection::Ascending, SortDirection::toggle);
            let sortable = !self.disabled && col.sortable && self.on_sort.is_some();
            let handle = header_handles[col_ix].clone();
            let focus_visible = sortable && is_keyboard_focused(&handle, window);

            let label = col.accessibility_label.clone().unwrap_or_else(|| {
                let state = match active_dir {
                    Some(SortDirection::Ascending) => ", sorted ascending",
                    Some(SortDirection::Descending) => ", sorted descending",
                    None => "",
                };
                SharedString::from(format!("Sort by {}{state}", col.title))
            });

            let col_id = ElementId::Name(format!("{}-col-{}", self.id, col.key).into());
            let col_pointer = PointerState::use_state(&col_id, window, cx);
            let (col_hovered, col_pressed) = PointerState::snapshot(&col_pointer, !sortable, cx);
            let head_bg = animated_hsla(
                &col_id,
                gpui::transparent_black(),
                hover_bg,
                active_bg,
                gpui::transparent_black(),
                col_hovered,
                col_pressed,
                !sortable,
                &theme,
                window,
                cx,
            );

            let mut head = TableHead::new(col_id, col_ix + 1)
                .aria_label(label)
                .relative()
                .min_w_0()
                .h(header_height - px(6.0))
                .px(px(6.0))
                .rounded(radius)
                .bg(head_bg)
                .items_center()
                .gap(px(6.0));

            head = row_for_direction(head, direction);
            if col.align_end {
                head = head.justify_end();
            }
            if let Some(width) = resolved_widths[col_ix] {
                head = head.w(width).flex_shrink_0();
            } else {
                head = head.flex_1();
            }
            if let Some(a11y_id) = &col.accessibility_id {
                head = head.accessibility_id(a11y_id.clone());
            }

            if sortable {
                let key = col.key.clone();
                let on_sort = self.on_sort.clone();
                let on_sort_a11y = on_sort.clone();
                let key_for_a11y = key.clone();
                let on_sort_key = on_sort.clone();
                let key_for_key = key.clone();
                head = attach_pointer_tracking(head, col_pointer, false)
                    .track_focus(&handle)
                    .on_click(move |_, window, cx| {
                        if let Some(cb) = on_sort.as_ref() {
                            cb(&(key.clone(), next_dir), window, cx);
                        }
                        window.refresh();
                    })
                    .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                        if let Some(cb) = on_sort_a11y.as_ref() {
                            cb(&(key_for_a11y.clone(), next_dir), window, cx);
                        }
                        window.refresh();
                    })
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        if is_activation_key(event.keystroke.key.as_str()) {
                            if let Some(cb) = on_sort_key.as_ref() {
                                cb(&(key_for_key.clone(), next_dir), window, cx);
                            }
                            window.refresh();
                            cx.stop_propagation();
                        }
                    });
            }

            head = head.child(
                TextBlock::new(col.title.clone())
                    .type_role(TypeRole::BodyStrong)
                    .color(if self.disabled {
                        ColorRole::TextFillDisabled
                    } else {
                        ColorRole::TextFillPrimary
                    })
                    .truncate(true),
            );

            if col.sortable {
                let (sort_icon, color) = match active_dir {
                    Some(SortDirection::Ascending) => {
                        (IconName::ChevronUp, ColorRole::AccentTextFillPrimary)
                    }
                    Some(SortDirection::Descending) => {
                        (IconName::ChevronDown, ColorRole::AccentTextFillPrimary)
                    }
                    None => (IconName::Sort, ColorRole::TextFillTertiary),
                };
                head = head.child(Icon::new(sort_icon).size(px(12.0)).color_spec(color));
            }

            if col.resizable && !self.disabled {
                let col_key = col.key.clone();
                let col_key_key = col.key.clone();
                let initial_width = resolved_widths[col_ix].unwrap_or(px(140.0));
                let min_w = col.min_width;
                let max_w = col.max_width;
                let state_down = state_entity.clone();
                let state_key = state_entity.clone();
                let on_resize_key = self.on_column_resize.clone();
                let resize_focus = resize_handles[col_ix].clone();
                let resize_focus_down = resize_focus.clone();

                let mut resize_handle = div()
                    .id(ElementId::Name(
                        format!("{}-col-resize-{}", self.id, col.key).into(),
                    ))
                    .test_support()
                    .aria_label(SharedString::from(format!("Resize {} column", col.title)))
                    .track_focus(&resize_focus)
                    .absolute()
                    .top(px(2.0))
                    .bottom(px(2.0))
                    .w(px(6.0))
                    .cursor_col_resize()
                    .flex()
                    .items_center()
                    .justify_center()
                    .hover(move |s| s.bg(accent.opacity(0.25)))
                    .child(div().w(px(1.0)).h_full().bg(divider))
                    .on_mouse_down(MouseButton::Left, move |ev: &MouseDownEvent, window, cx| {
                        resize_focus_down.focus(window, cx);
                        cx.stop_propagation();
                        state_down.update(cx, |s, _| {
                            let cur_w = s
                                .column_widths
                                .get(&col_key)
                                .copied()
                                .unwrap_or(initial_width);
                            s.active_resize = Some(ColumnResizeDrag {
                                col_key: col_key.clone(),
                                start_x: ev.position.x,
                                start_width: cur_w,
                                min_width: min_w,
                                max_width: max_w,
                            });
                        });
                    })
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        let key = event.keystroke.key.as_str();
                        let step = if event.keystroke.modifiers.shift {
                            px(4.0)
                        } else {
                            px(16.0)
                        };
                        let delta = match (key, direction) {
                            ("right", Direction::Ltr) | ("left", Direction::Rtl) => Some(step),
                            ("left", Direction::Ltr) | ("right", Direction::Rtl) => Some(-step),
                            _ => None,
                        };
                        if let Some(delta) = delta {
                            let next_w = state_key.update(cx, |s, _| {
                                let cur = s
                                    .column_widths
                                    .get(&col_key_key)
                                    .copied()
                                    .unwrap_or(initial_width);
                                let next = clamp_col_width(cur + delta, min_w, max_w);
                                s.column_widths.insert(col_key_key.clone(), next);
                                next
                            });
                            if let Some(cb) = on_resize_key.as_ref() {
                                cb(&(col_key_key.clone(), next_w), window, cx);
                            }
                            window.refresh();
                            cx.stop_propagation();
                        }
                    });
                resize_handle = match direction {
                    Direction::Ltr => resize_handle.right(px(-3.0)),
                    Direction::Rtl => resize_handle.left(px(-3.0)),
                };
                head = head.child(resize_handle);
            }

            if let Some(overlay) = focus_visual_overlay(focus_visible, radius, &theme) {
                head = head.child(overlay);
            }

            header_row = header_row.child(head);
        }

        let header = TableHeader::new(ElementId::Name(format!("{}-header", self.id).into()))
            .w_full()
            .child(header_row);

        let all_row_ids: Vec<SharedString> = self.rows.iter().map(|r| r.id.clone()).collect();
        let row_enabled_flags: Vec<bool> = self
            .rows
            .iter()
            .map(|r| !self.disabled && !r.disabled)
            .collect();

        let render_ctx = Rc::new(DataGridRenderContext {
            grid_id: self.id.clone(),
            columns: self.columns,
            resolved_widths,
            rows: self.rows,
            all_row_ids,
            row_enabled_flags,
            selected_row_ids: self.selected_row_ids,
            selection_mode: self.selection_mode,
            striped: self.striped,
            grid_disabled: self.disabled,
            row_height,
            theme,
            row_handles,
            anchor_index,
            state_entity: state_entity.clone(),
            on_select: self.on_select,
            on_selection_change: self.on_selection_change,
        });

        let body = if let Some(max_height) = self.max_height {
            let scroll_handle = self.scroll_handle.unwrap_or_else(|| {
                window
                    .use_keyed_state(
                        ElementId::Name(format!("{}-dg-scroll", self.id).into()),
                        cx,
                        |_, _| VirtualListScrollHandle::new(),
                    )
                    .read(cx)
                    .clone()
            });
            let host = window.use_keyed_state(
                ElementId::Name(format!("{}-dg-vhost", self.id).into()),
                cx,
                |_, _| VirtualDataGridHost {
                    state: render_ctx.clone(),
                },
            );
            host.update(cx, |h, _| {
                h.state = render_ctx.clone();
            });

            let item_sizes: Rc<Vec<Size<Pixels>>> = Rc::new(
                (0..row_count)
                    .map(|_| size(px(480.0), row_height))
                    .collect(),
            );
            let vlist = v_virtual_list(
                host,
                ElementId::Name(format!("{}-dg-vlist", self.id).into()),
                item_sizes,
                |host, visible_range, window, cx| {
                    let state = host.state.clone();
                    visible_range
                        .map(|ix| render_data_grid_row(&state, ix, window, cx))
                        .collect()
                },
            )
            .track_scroll(&scroll_handle)
            .with_sizing_behavior(ListSizingBehavior::Infer)
            .size_full();

            let scrollbar = Scrollbar::vertical(&scroll_handle)
                .id(ElementId::Name(format!("{}-dg-scrollbar", self.id).into()));

            TableBody::new(ElementId::Name(format!("{}-body", self.id).into()))
                .relative()
                .w_full()
                .h(max_height)
                .overflow_hidden()
                .child(vlist)
                .when(row_count > 0, |this| this.child(scrollbar))
        } else {
            let mut rows = Vec::with_capacity(row_count);
            for row_ix in 0..row_count {
                rows.push(render_data_grid_row(&render_ctx, row_ix, window, cx));
            }
            TableBody::new(ElementId::Name(format!("{}-body", self.id).into()))
                .w_full()
                .flex()
                .flex_col()
                .children(rows)
        };

        let state_move = state_entity.clone();
        let state_up = state_entity;
        let on_resize_move = self.on_column_resize;

        let mut table = Table::new(self.id)
            .row_count(row_count + 1)
            .column_count(col_count)
            .w_full()
            .rounded(radius)
            .bg(card_bg)
            .border_1()
            .border_color(border)
            .overflow_hidden()
            .flex()
            .flex_col()
            .on_mouse_move(move |ev: &MouseMoveEvent, window, cx| {
                let updated = state_move.update(cx, |s, _| {
                    let drag = s.active_resize.clone()?;
                    let delta = match direction {
                        Direction::Ltr => ev.position.x - drag.start_x,
                        Direction::Rtl => drag.start_x - ev.position.x,
                    };
                    let next_w =
                        clamp_col_width(drag.start_width + delta, drag.min_width, drag.max_width);
                    s.column_widths.insert(drag.col_key.clone(), next_w);
                    Some((drag.col_key, next_w))
                });
                if let Some((col_key, next_w)) = updated {
                    if let Some(cb) = on_resize_move.as_ref() {
                        cb(&(col_key, next_w), window, cx);
                    }
                    window.refresh();
                }
            })
            .on_mouse_up(MouseButton::Left, move |_: &MouseUpEvent, _, cx| {
                state_up.update(cx, |s, _| {
                    s.active_resize = None;
                });
            })
            .child(header)
            .child(body);

        if let Some(label) = self.accessibility_label {
            table = table.accessibility_label(label);
        }
        if let Some(a11y_id) = self.accessibility_id {
            table = table.accessibility_id(a11y_id);
        }

        table
    }
}
