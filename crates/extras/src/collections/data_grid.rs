//! WinUI 3 `DataGrid` backed by `gpui_base::Table` with sortable column headers,
//! alternating/hover row styling, Accent row selection, and roving keyboard navigation.

use std::rc::Rc;

use gpui::{
    AccessibleAction, App, Axis, ElementId, FocusHandle, InteractiveElement, IntoElement,
    KeyDownEvent, ParentElement, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_base::{Table, TableBody, TableHead, TableHeader, TestSupportExt as _};
use gpui_winui_components::display::{Icon, TextBlock};
use gpui_winui_foundation::{
    A11yDisabledExt as _, ColorRole, TypeRole, current_winui_theme, move_roving_focus,
    resolve_color_role,
};
use gpui_winui_icons::IconName;

use crate::support::{
    accent_selection_pill, focus_visual_overlay, is_activation_key, is_keyboard_focused,
    row_for_direction, subtle_selected_border,
};

type SortHandler = Rc<dyn Fn(&(SharedString, SortDirection), &mut Window, &mut App)>;
type SelectHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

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
#[derive(Clone, Debug)]
pub struct DataGridColumn {
    /// Stable column key reported in [`DataGrid::on_sort`].
    pub key: SharedString,
    /// Visible column header title.
    pub title: SharedString,
    /// Optional fixed logical width (otherwise flex-1 proportional).
    pub width: Option<Pixels>,
    /// Whether clicking the column header toggles sorting.
    pub sortable: bool,
    /// Right/end-aligns numeric cells when `true`.
    pub align_end: bool,
    /// Optional accessible label override for the column header.
    pub accessibility_label: Option<SharedString>,
    /// Optional Windows UIA `AutomationId` for the column header.
    pub accessibility_id: Option<SharedString>,
}

impl DataGridColumn {
    /// Creates a new [`DataGridColumn`] (`sortable = true` by default).
    pub fn new(key: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            width: None,
            sortable: true,
            align_end: false,
            accessibility_label: None,
            accessibility_id: None,
        }
    }

    /// Sets an explicit logical column width.
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = Some(width.into());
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
#[derive(Clone, Debug)]
pub struct DataGridRow {
    /// Stable row identifier reported in [`DataGrid::on_select`].
    pub id: SharedString,
    /// Ordered cell text values matching the grid's columns.
    pub cells: Vec<SharedString>,
    /// Disables selection for this row.
    pub disabled: bool,
    /// Optional accessible label override for the row.
    pub accessibility_label: Option<SharedString>,
    /// Optional Windows UIA `AutomationId` for the row.
    pub accessibility_id: Option<SharedString>,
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
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
        }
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

#[derive(Default)]
struct DataGridFocusState {
    header_handles: Vec<FocusHandle>,
    row_handles: Vec<FocusHandle>,
}

/// WinUI 3 `DataGrid` backed by `gpui_base::Table` with sortable column headers,
/// alternating row striping, hover/selected Fluent chrome, and roving keyboard navigation.
#[derive(IntoElement)]
pub struct DataGrid {
    id: ElementId,
    columns: Vec<DataGridColumn>,
    rows: Vec<DataGridRow>,
    sort: Option<(SharedString, SortDirection)>,
    selected_row_id: Option<SharedString>,
    striped: bool,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_sort: Option<SortHandler>,
    on_select: Option<SelectHandler>,
}

impl DataGrid {
    /// Creates a new [`DataGrid`] with alternating row striping enabled.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            columns: Vec::new(),
            rows: Vec::new(),
            sort: None,
            selected_row_id: None,
            striped: true,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
            on_sort: None,
            on_select: None,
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

    /// Sets the controlled selected row identifier.
    pub fn selected_row_id(mut self, id: Option<impl Into<SharedString>>) -> Self {
        self.selected_row_id = id.map(Into::into);
        self
    }

    /// Enables or disables alternating row surface tinting (defaults to `true`).
    pub fn striped(mut self, striped: bool) -> Self {
        self.striped = striped;
        self
    }

    /// Disables sorting and row selection across the grid.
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

    /// Registers a callback invoked when an enabled row is selected.
    pub fn on_select(
        mut self,
        callback: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(callback));
        self
    }
}

impl RenderOnce for DataGrid {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let direction = theme.layout.direction;
        let row_height = px(theme.layout.metrics().list_item_height);
        let header_height = px((theme.layout.metrics().list_item_height - 2.0).max(30.0));

        let card_bg = resolve_color_role(ColorRole::CardBackgroundFillDefault, &theme);
        let alt_bg = resolve_color_role(ColorRole::CardBackgroundFillSecondary, &theme);
        let border = resolve_color_role(ColorRole::CardStrokeDefault, &theme);
        let divider = resolve_color_role(ColorRole::DividerStrokeDefault, &theme);
        let hover_bg = resolve_color_role(ColorRole::SubtleFillSecondary, &theme);
        let active_bg = resolve_color_role(ColorRole::SubtleFillTertiary, &theme);

        let col_count = self.columns.len();
        let row_count = self.rows.len();

        let focus_state = window.use_keyed_state(
            ElementId::Name(format!("{}-dg-focus", self.id).into()),
            cx,
            |_, _| DataGridFocusState::default(),
        );
        focus_state.update(cx, |s, cx| {
            while s.header_handles.len() < col_count {
                s.header_handles.push(cx.focus_handle());
            }
            s.header_handles.truncate(col_count);
            while s.row_handles.len() < row_count {
                s.row_handles.push(cx.focus_handle());
            }
            s.row_handles.truncate(row_count);
        });
        let (header_handles, row_handles) = {
            let s = focus_state.read(cx);
            (s.header_handles.clone(), s.row_handles.clone())
        };

        // Header row (plain layout row so only named column headers and data rows appear in UIA)
        let mut header_row = div()
            .w_full()
            .min_h(header_height)
            .px(px(8.0))
            .bg(alt_bg)
            .border_b_1()
            .border_color(divider)
            .items_center()
            .gap(px(8.0));
        header_row = row_for_direction(header_row, direction);
        // Reserve leading pill width so headers align with data cells
        header_row = header_row.child(div().w(px(3.0)).flex_shrink_0());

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

            let mut head = TableHead::new(
                ElementId::Name(format!("{}-col-{}", self.id, col.key).into()),
                col_ix + 1,
            )
            .aria_label(label)
            .relative()
            .min_w_0()
            .h(header_height - px(6.0))
            .px(px(6.0))
            .rounded(px(4.0))
            .items_center()
            .gap(px(6.0));

            head = row_for_direction(head, direction);
            if col.align_end {
                head = head.justify_end();
            }
            if let Some(width) = col.width {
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
                head = head
                    .track_focus(&handle)
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover_bg))
                    .active(move |s| s.bg(active_bg))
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

            if let Some(overlay) = focus_visual_overlay(focus_visible, px(4.0), &theme) {
                head = head.child(overlay);
            }

            header_row = header_row.child(head);
        }

        let header = TableHeader::new(ElementId::Name(format!("{}-header", self.id).into()))
            .w_full()
            .child(header_row);

        // Data rows
        let row_enabled_flags: Vec<bool> = self
            .rows
            .iter()
            .map(|r| !self.disabled && !r.disabled)
            .collect();

        let mut body = TableBody::new(ElementId::Name(format!("{}-body", self.id).into()))
            .w_full()
            .flex()
            .flex_col();

        for (row_ix, row_data) in self.rows.into_iter().enumerate() {
            let disabled = self.disabled || row_data.disabled;
            let selected = self
                .selected_row_id
                .as_ref()
                .is_some_and(|sel| sel == &row_data.id);
            let handle = row_handles[row_ix].clone();
            let focus_visible = !disabled && is_keyboard_focused(&handle, window);

            let base_bg = if selected {
                hover_bg
            } else if self.striped && row_ix % 2 == 1 {
                alt_bg
            } else {
                card_bg
            };
            let fg_role = if disabled {
                ColorRole::TextFillDisabled
            } else {
                ColorRole::TextFillPrimary
            };

            let row_label = row_data
                .accessibility_label
                .unwrap_or_else(|| SharedString::from(row_data.cells.join(", ")));

            // Use `Role::GridCell` so Windows UIA exposes `DataItem` (`row`) with
            // `SelectionItemPattern` (`Select` + `IsSelected`), avoiding the `Role::Row` +
            // `aria_selected` AccessKit pattern dead zone.
            let mut row = div()
                .id(ElementId::Name(
                    format!("{}-row-{}", self.id, row_data.id).into(),
                ))
                .test_support()
                .role(Role::GridCell)
                .aria_row_index(row_ix + 2)
                .aria_label(row_label)
                .aria_selected(selected)
                .relative()
                .w_full()
                .min_h(row_height)
                .px(px(8.0))
                .bg(base_bg)
                .border_b_1()
                .border_color(if selected {
                    subtle_selected_border(true, &theme)
                } else {
                    divider
                })
                .items_center()
                .gap(px(8.0));

            row = row_for_direction(row, direction);
            if let Some(a11y_id) = row_data.accessibility_id {
                row = row.accessibility_id(a11y_id);
            }

            if !disabled {
                let row_id = row_data.id.clone();
                let on_select = self.on_select.clone();
                let on_select_a11y = on_select.clone();
                let row_id_a11y = row_id.clone();
                let on_select_key = on_select.clone();
                let row_id_key = row_id.clone();
                let row_handles = row_handles.clone();
                let row_enabled_flags = row_enabled_flags.clone();

                row = row
                    .track_focus(&handle)
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover_bg))
                    .active(move |s| s.bg(active_bg))
                    .on_click(move |_, window, cx| {
                        if let Some(cb) = on_select.as_ref() {
                            cb(&row_id, window, cx);
                        }
                        window.refresh();
                    })
                    .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                        if let Some(cb) = on_select_a11y.as_ref() {
                            cb(&row_id_a11y, window, cx);
                        }
                        window.refresh();
                    })
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        let key = event.keystroke.key.as_str();
                        if is_activation_key(key) {
                            if let Some(cb) = on_select_key.as_ref() {
                                cb(&row_id_key, window, cx);
                            }
                            window.refresh();
                            cx.stop_propagation();
                            return;
                        }
                        let pairs: Vec<(&FocusHandle, bool)> = row_handles
                            .iter()
                            .zip(row_enabled_flags.iter().copied())
                            .collect();
                        if move_roving_focus(&pairs, key, Axis::Vertical, direction, window, cx)
                            .is_some()
                        {
                            cx.stop_propagation();
                        }
                    });
            }

            row = row.child(accent_selection_pill(selected, px(16.0), &theme));

            for (col_ix, col) in self.columns.iter().enumerate() {
                let text = row_data.cells.get(col_ix).cloned().unwrap_or_default();
                let mut cell = div().min_w_0().px(px(6.0)).flex().items_center();

                if col.align_end {
                    cell = cell.justify_end();
                }
                if let Some(width) = col.width {
                    cell = cell.w(width).flex_shrink_0();
                } else {
                    cell = cell.flex_1();
                }

                cell = cell.child(
                    TextBlock::new(text)
                        .type_role(TypeRole::Body)
                        .color(fg_role)
                        .truncate(true),
                );
                row = row.child(cell);
            }

            if let Some(overlay) = focus_visual_overlay(focus_visible, px(4.0), &theme) {
                row = row.child(overlay);
            }

            body = body.child(row.a11y_disabled(disabled));
        }

        let mut table = Table::new(self.id)
            .row_count(row_count + 1)
            .column_count(col_count)
            .w_full()
            .rounded(px(4.0))
            .bg(card_bg)
            .border_1()
            .border_color(border)
            .overflow_hidden()
            .flex()
            .flex_col()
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
