//! `TableView` (`Microsoft.UI.Xaml.Controls.Tabular`).
//!
//! Port of the `TableView`, `TableViewRow`, and `TableViewGroupHeader` default styles in
//! `controls/dev/TableView/TableView.xaml`, the `SortIndicator` and `ResizeGripper`
//! styles in `controls/dev/SortIndicator/SortIndicator.xaml` and
//! `controls/dev/ResizeGripper/ResizeGripper.xaml`, and the behavior in
//! `controls/dev/TableView/TableView*.cpp` (microsoft-ui-xaml
//! `winui3/release/2.5.4-experimental`).
//!
//! The template is a `Border` around a header band (`PART_HeaderRow`, one header cell per
//! column built by `TableView::RebuildHeaders`) above a `ScrollViewer` with the rows
//! (`PART_RowsRepeater`, a virtualizing `ItemsRepeater`) and the empty-state presenter.
//! Each `TableViewRow` lays out one cell per column (`TableViewRow::RebuildCells`) at
//! the column's resolved width; leading frozen columns stay in place while the others
//! scroll horizontally (`TableViewCellsPanel::ApplyFrozenColumnLayout`).
//!
//! Like the other collection controls, the table is controlled: the application passes
//! the item indices to show (sorted and filtered as it likes) or groups of them, the
//! selected item, and each column's sort direction, and applies the changes reported by
//! [`TableView::on_selection_changed`], [`TableView::on_sorted`],
//! [`TableView::on_group_expansion_changed`], and [`TableView::on_cell_edit_ending`].

use std::{
    cell::RefCell,
    collections::HashMap,
    hash::{Hash, Hasher},
    rc::Rc,
    time::Duration,
};

use gpui::{
    AbsoluteLength, AnyElement, App, Bounds, ClickEvent, DefiniteLength, Div, ElementId, Entity,
    FocusHandle, InteractiveElement, IntoElement, KeyDownEvent, Length, ListAlignment, ListState,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, Point,
    RenderOnce, Role, ScrollEvent, SharedString, Size, StatefulInteractiveElement, StyleRefinement,
    Styled, Window, canvas, div, list, point, prelude::FluentBuilder, px, size,
};
use gpui_base::TestSupportExt;
use gpui_winui_core::{
    focus::paint_focus_visual,
    paint::hsla,
    text::TextSpec,
    theme,
    visual_state::{KeySpline, transition_value},
};
use gpui_winui_theme::{Color, CornerRadius, ResourceKey, Theme, Thickness, keys};

use super::parts::{font_icon, reveal_list_item};
use crate::{
    common::{
        notify_after_draw,
        pointer::{expand_actions, keyboard_focused, pointer_state, track_pointer},
        style::StyleExt,
    },
    layout::{GridLength, HorizontalAlignment},
    status_info::{ToolTip, ToolTipService},
    text::TextBox,
};

/// `TableViewColumn.Width` default (`c_widthDefault` in `TableViewColumn.h`).
const DEFAULT_COLUMN_WIDTH: f32 = 120.0;
/// `TableViewColumn.MinWidth` default (`TableView.idl`).
const DEFAULT_MIN_COLUMN_WIDTH: f32 = 20.0;
/// `FontWeights::SemiBold()`: the header text weight set by `TableView::RebuildHeaders`
/// and the group key weight in `TableViewDefaultGroupHeaderContentTemplate`.
const SEMI_BOLD: f32 = 600.0;
/// `FontWeights::Normal()` of text cells (`TableViewTextColumn::GenerateElementCore`).
const NORMAL: f32 = 400.0;
/// `c_defaultKeyboardIncrement` (`ResizeGripper.h`): the arrow-key resize step.
const KEYBOARD_INCREMENT: f32 = 8.0;
/// `c_largeIncrementMultiplier` (`ResizeGripper.cpp`): the Shift step multiplier.
const LARGE_INCREMENT_MULTIPLIER: f32 = 4.0;
/// `c_dragDeadband` (`ResizeGripper.cpp`): pointer movement below this is ignored.
const DRAG_DEADBAND: f32 = 0.5;
/// `PART_SelectionIndicator` in the `TableViewRow` template: `Width="3"`,
/// `Height="16"`, `RadiusX="1.5"`, `Margin="2,0,0,0"`.
const INDICATOR_WIDTH: f32 = 3.0;
const INDICATOR_HEIGHT: f32 = 16.0;
const INDICATOR_RADIUS: f32 = 1.5;
const INDICATOR_LEFT: f32 = 2.0;
/// The `Selected*` storyboards fade `PART_SelectionIndicator` in with a
/// `LinearDoubleKeyFrame KeyTime="0:0:0.083"`.
const INDICATOR_FADE: Duration = Duration::from_millis(83);
/// `PART_ExpanderIcon` `FontSize="12"` in the `TableViewGroupHeader` template.
const EXPANDER_GLYPH_SIZE: f32 = 12.0;
/// `ColumnSpacing="6"` of the group header `Grid` and `Spacing="6"` of
/// `TableViewDefaultGroupHeaderContentTemplate`.
const GROUP_HEADER_SPACING: f32 = 6.0;
/// The `ExpansionStates` glyphs of `PART_ExpanderIcon`.
const COLLAPSED_GLYPH: &str = "\u{E76C}";
const EXPANDED_GLYPH: &str = "\u{E70D}";
/// `s_AscendingGlyph` and `s_DescendingGlyph` (`SortIndicator.cpp`).
const ASCENDING_GLYPH: &str = "\u{E96D}";
const DESCENDING_GLYPH: &str = "\u{E96E}";

/// `TableViewSelectionMode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TableViewSelectionMode {
    /// Rows cannot be selected.
    None,
    /// One row can be selected (the default).
    #[default]
    Single,
}

/// `TableViewGridLinesVisibility`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TableViewGridLinesVisibility {
    /// Horizontal and vertical lines (the default).
    #[default]
    All,
    /// Lines between rows.
    Horizontal,
    /// No lines.
    None,
    /// Lines between columns.
    Vertical,
}

impl TableViewGridLinesVisibility {
    fn horizontal(self) -> bool {
        matches!(self, Self::All | Self::Horizontal)
    }

    fn vertical(self) -> bool {
        matches!(self, Self::All | Self::Vertical)
    }
}

/// `TableViewDensity`: row heights and built-in paddings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TableViewDensity {
    /// `TableViewRowMinHeightCompact`, `TableViewCellPaddingCompact`, ...
    Compact,
    /// `TableViewRowMinHeight`, `TableViewCellPadding`, ... (the default).
    #[default]
    Standard,
    /// `TableViewRowMinHeightComfortable`, `TableViewCellPaddingComfortable`, ...
    Comfortable,
}

impl TableViewDensity {
    /// `GetDensityRowMinHeight`, `GetDensityCellPadding`, and
    /// `GetDensityHeaderCellPadding`.
    fn keys(self) -> (ResourceKey, ResourceKey, ResourceKey) {
        match self {
            Self::Compact => (
                keys::TABLE_VIEW_ROW_MIN_HEIGHT_COMPACT,
                keys::TABLE_VIEW_CELL_PADDING_COMPACT,
                keys::TABLE_VIEW_HEADER_CELL_PADDING_COMPACT,
            ),
            Self::Standard => (
                keys::TABLE_VIEW_ROW_MIN_HEIGHT,
                keys::TABLE_VIEW_CELL_PADDING,
                keys::TABLE_VIEW_HEADER_CELL_PADDING,
            ),
            Self::Comfortable => (
                keys::TABLE_VIEW_ROW_MIN_HEIGHT_COMFORTABLE,
                keys::TABLE_VIEW_CELL_PADDING_COMFORTABLE,
                keys::TABLE_VIEW_HEADER_CELL_PADDING_COMFORTABLE,
            ),
        }
    }
}

/// `TableViewFrozenEdge`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TableViewFrozenEdge {
    /// The column scrolls (the default).
    #[default]
    None,
    /// The column stays at the leading edge while the others scroll. Only a contiguous
    /// run of leading columns from the first one is frozen.
    Leading,
}

/// `SortDirection`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SortDirection {
    /// Not sorted (the default).
    #[default]
    None,
    /// Ascending.
    Ascending,
    /// Descending.
    Descending,
}

/// `TableViewSortCycle`: the directions a header click walks through.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TableViewSortCycle {
    /// Ascending, descending, ascending, ... (the default).
    #[default]
    AscendingDescending,
    /// Ascending, descending, unsorted.
    AscendingDescendingNone,
    /// Descending, ascending, descending, ...
    DescendingAscending,
    /// Descending, ascending, unsorted.
    DescendingAscendingNone,
}

impl TableViewSortCycle {
    /// The direction after `current` (`TableView::ToggleSortDirection`).
    pub fn next(self, current: SortDirection) -> SortDirection {
        let opens_descending = matches!(
            self,
            Self::DescendingAscending | Self::DescendingAscendingNone
        );
        let cycles_to_unsorted = matches!(
            self,
            Self::AscendingDescendingNone | Self::DescendingAscendingNone
        );
        let (opening, second) = if opens_descending {
            (SortDirection::Descending, SortDirection::Ascending)
        } else {
            (SortDirection::Ascending, SortDirection::Descending)
        };
        if current == opening {
            second
        } else if current == second && cycles_to_unsorted {
            SortDirection::None
        } else {
            opening
        }
    }
}

/// `TableViewEditAction`: how an edit closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableViewEditAction {
    /// Enter, or focus left the editor.
    Commit,
    /// Escape.
    Cancel,
}

/// `Sorted`: a header click asked for a new sort.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TableViewSortedEvent {
    /// The column whose header was clicked.
    pub column: usize,
    /// The column's next direction; other columns become unsorted.
    pub direction: SortDirection,
}

/// `CellEditEnding`: an edit is closing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableViewCellEditEndingEvent {
    /// The edited item.
    pub item: usize,
    /// The edited column.
    pub column: usize,
    /// Commit or cancel.
    pub action: TableViewEditAction,
    /// The editor's text.
    pub text: SharedString,
}

type CellText = Rc<dyn Fn(usize) -> SharedString>;
type CellTemplate = Rc<dyn Fn(usize, &mut Window, &mut App) -> AnyElement>;

#[derive(Clone)]
enum Cell {
    Text(CellText),
    Template(CellTemplate),
}

/// A column of a [`TableView`]: a `TableViewTextColumn` ([`Self::text`]) or a
/// `TableViewTemplateColumn` ([`Self::template`]).
#[derive(Clone)]
pub struct TableViewColumn {
    header: SharedString,
    cell: Cell,
    width: GridLength,
    min_width: f32,
    max_width: f32,
    can_resize: bool,
    can_sort: bool,
    sort_cycle: TableViewSortCycle,
    sort_direction: SortDirection,
    frozen_edge: TableViewFrozenEdge,
    read_only: bool,
    header_tooltip: Option<SharedString>,
    cell_tooltip: Option<CellText>,
}

impl TableViewColumn {
    fn new(header: impl Into<SharedString>, cell: Cell) -> Self {
        Self {
            header: header.into(),
            cell,
            width: GridLength::Pixel(DEFAULT_COLUMN_WIDTH),
            min_width: DEFAULT_MIN_COLUMN_WIDTH,
            max_width: f32::INFINITY,
            can_resize: true,
            can_sort: true,
            sort_cycle: TableViewSortCycle::default(),
            sort_direction: SortDirection::None,
            frozen_edge: TableViewFrozenEdge::None,
            read_only: false,
            header_tooltip: None,
            cell_tooltip: None,
        }
    }

    /// A `TableViewTextColumn`: `text` returns the cell text of an item (its `Binding`).
    pub fn text(
        header: impl Into<SharedString>,
        text: impl Fn(usize) -> SharedString + 'static,
    ) -> Self {
        Self::new(header, Cell::Text(Rc::new(text)))
    }

    /// A `TableViewTemplateColumn`: `template` builds the cell of an item (its
    /// `CellTemplate`).
    pub fn template(
        header: impl Into<SharedString>,
        template: impl Fn(usize, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        Self::new(header, Cell::Template(Rc::new(template)))
    }

    /// Sets `Width` (default 120 pixels).
    pub fn width(mut self, width: GridLength) -> Self {
        self.width = width;
        self
    }

    /// Sets `MinWidth` (default 20).
    pub fn min_width(mut self, width: f32) -> Self {
        self.min_width = width;
        self
    }

    /// Sets `MaxWidth`.
    pub fn max_width(mut self, width: f32) -> Self {
        self.max_width = width;
        self
    }

    /// Sets `CanResize` (default `true`).
    pub fn can_resize(mut self, can_resize: bool) -> Self {
        self.can_resize = can_resize;
        self
    }

    /// Sets `CanSort` (default `true`).
    pub fn can_sort(mut self, can_sort: bool) -> Self {
        self.can_sort = can_sort;
        self
    }

    /// Sets `SortCycle`.
    pub fn sort_cycle(mut self, cycle: TableViewSortCycle) -> Self {
        self.sort_cycle = cycle;
        self
    }

    /// The column's current `SortDirection`, shown by the header's sort chevron.
    pub fn sort_direction(mut self, direction: SortDirection) -> Self {
        self.sort_direction = direction;
        self
    }

    /// Sets `FrozenEdge`.
    pub fn frozen_edge(mut self, edge: TableViewFrozenEdge) -> Self {
        self.frozen_edge = edge;
        self
    }

    /// Sets `IsReadOnly`: the column's cells cannot be edited.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// Sets `HeaderToolTip`.
    pub fn header_tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.header_tooltip = Some(tooltip.into());
        self
    }

    /// Sets `CellToolTipBinding`: the tooltip text of an item's cell.
    pub fn cell_tooltip(mut self, tooltip: impl Fn(usize) -> SharedString + 'static) -> Self {
        self.cell_tooltip = Some(Rc::new(tooltip));
        self
    }

    fn editable(&self) -> bool {
        !self.read_only && matches!(self.cell, Cell::Text(_))
    }
}

/// A group of items (`TableViewSource.GroupBy`), shown under a group header.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableViewGroup {
    key: SharedString,
    items: Vec<usize>,
    expanded: bool,
}

impl TableViewGroup {
    /// A group with the key text `key` and the item indices `items`, expanded.
    pub fn new(key: impl Into<SharedString>, items: impl IntoIterator<Item = usize>) -> Self {
        Self {
            key: key.into(),
            items: items.into_iter().collect(),
            expanded: true,
        }
    }

    /// Whether the group's rows are shown.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }
}

/// A row of the rows repeater.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum RowKind {
    Item(usize),
    Group(usize),
}

/// An edit in progress.
#[derive(Clone, Debug)]
struct Edit {
    item: usize,
    column: usize,
    text: SharedString,
    /// Move focus into the editor and select its text on the next render
    /// (`TableViewTextColumn::PrepareCellForEditCore`).
    prepare: bool,
}

/// A column resize drag (`TableView::AppendResizeGripperVisual`).
#[derive(Clone, Copy, Debug)]
struct ResizeDrag {
    column: usize,
    start_x: Pixels,
    start_width: f32,
    previous: Option<f32>,
    moved: bool,
}

/// The horizontal scroll position of the body, shared with the scroll bar.
#[derive(Default)]
struct HorizontalInner {
    offset: Pixels,
    viewport: Bounds<Pixels>,
    content: Pixels,
}

#[derive(Clone, Default)]
struct HorizontalScroll(Rc<RefCell<HorizontalInner>>);

impl HorizontalScroll {
    fn offset(&self) -> Pixels {
        self.0.borrow().offset
    }

    fn max(&self) -> Pixels {
        let inner = self.0.borrow();
        (inner.content - inner.viewport.size.width).max(px(0.0))
    }

    fn scroll_to(&self, offset: Pixels) -> bool {
        let max = self.max();
        let mut inner = self.0.borrow_mut();
        let offset = offset.clamp(px(0.0), max);
        let changed = inner.offset != offset;
        inner.offset = offset;
        changed
    }
}

impl gpui_base::ScrollbarHandle for HorizontalScroll {
    fn viewport_bounds(&self) -> Bounds<Pixels> {
        self.0.borrow().viewport
    }

    fn offset(&self) -> Point<Pixels> {
        point(-self.0.borrow().offset, px(0.0))
    }

    fn set_offset(&self, offset: Point<Pixels>) {
        self.scroll_to(-offset.x);
    }

    fn content_size(&self) -> Size<Pixels> {
        let inner = self.0.borrow();
        size(inner.content, inner.viewport.size.height)
    }
}

/// Retained per-control state.
struct TableState {
    list: Option<(ListState, u64)>,
    rows: HashMap<usize, FocusHandle>,
    headers: HashMap<usize, FocusHandle>,
    /// The row focus was last moved to (the navigation anchor).
    current_row: Option<usize>,
    /// The current cell's column (`CurrentColumn`).
    current_column: Option<usize>,
    horizontal: HorizontalScroll,
    /// Widths set by resizing, by column.
    widths: HashMap<usize, f32>,
    column_count: usize,
    resize: Option<ResizeDrag>,
    edit: Option<Edit>,
}

impl TableState {
    fn row_focus(&mut self, row: usize, cx: &mut App) -> FocusHandle {
        self.rows
            .entry(row)
            .or_insert_with(|| cx.focus_handle())
            .clone()
    }

    fn header_focus(&mut self, column: usize, cx: &mut App) -> FocusHandle {
        self.headers
            .entry(column)
            .or_insert_with(|| cx.focus_handle())
            .clone()
    }
}

type SelectionHandler = Rc<dyn Fn(Option<usize>, &mut Window, &mut App)>;
type SortedHandler = Rc<dyn Fn(&TableViewSortedEvent, &mut Window, &mut App)>;
type BeginningEditHandler = Rc<dyn Fn(usize, usize, &mut Window, &mut App)>;
type EditEndingHandler = Rc<dyn Fn(&TableViewCellEditEndingEvent, &mut Window, &mut App) -> bool>;
type GroupHandler = Rc<dyn Fn(usize, bool, &mut Window, &mut App)>;
type EmptyTemplate = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// A WinUI `TableView`: rows of cells under resizable, sortable column headers.
///
/// Rows are item indices. The selection, the sort order, the group expansion, and the
/// cell values are controlled: apply what the callbacks report.
///
/// ```
/// use gpui_winui_controls::{
///     collections::{TableView, TableViewColumn},
///     layout::GridLength,
/// };
///
/// let people = ["Ada", "Grace"];
/// let table = TableView::new(
///     "people",
///     [
///         TableViewColumn::text("ID", |item| item.to_string().into()),
///         TableViewColumn::text("Name", move |item| people[item].into())
///             .width(GridLength::Star(1.0)),
///     ],
/// )
/// .items(0..people.len())
/// .selected(Some(0))
/// .on_selection_changed(|item, _, _| println!("{item:?}"));
/// ```
#[derive(IntoElement)]
pub struct TableView {
    id: ElementId,
    columns: Vec<TableViewColumn>,
    items: Vec<usize>,
    groups: Option<Vec<TableViewGroup>>,
    selection_mode: TableViewSelectionMode,
    selected: Option<usize>,
    on_selection_changed: Option<SelectionHandler>,
    can_user_sort_columns: bool,
    can_user_resize_columns: bool,
    on_sorted: Option<SortedHandler>,
    read_only: bool,
    on_beginning_edit: Option<BeginningEditHandler>,
    on_cell_edit_ending: Option<EditEndingHandler>,
    on_group_expansion_changed: Option<GroupHandler>,
    density: TableViewDensity,
    grid_lines: TableViewGridLinesVisibility,
    row_background: Option<Color>,
    alternating_row_background: Option<Color>,
    empty_template: Option<EmptyTemplate>,
    horizontal_alignment: HorizontalAlignment,
    row_label: Option<CellText>,
    label: Option<SharedString>,
    style: StyleRefinement,
}

impl Styled for TableView {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl TableView {
    /// A table with `columns` and no rows.
    pub fn new(
        id: impl Into<ElementId>,
        columns: impl IntoIterator<Item = TableViewColumn>,
    ) -> Self {
        Self {
            id: id.into(),
            columns: columns.into_iter().collect(),
            items: Vec::new(),
            groups: None,
            selection_mode: TableViewSelectionMode::Single,
            selected: None,
            on_selection_changed: None,
            can_user_sort_columns: true,
            can_user_resize_columns: true,
            on_sorted: None,
            read_only: true,
            on_beginning_edit: None,
            on_cell_edit_ending: None,
            on_group_expansion_changed: None,
            density: TableViewDensity::Standard,
            grid_lines: TableViewGridLinesVisibility::All,
            row_background: None,
            alternating_row_background: None,
            empty_template: None,
            horizontal_alignment: HorizontalAlignment::Stretch,
            row_label: None,
            label: None,
            style: StyleRefinement::default(),
        }
    }

    /// The items to show as rows, in display order (`ItemsSource`). The columns'
    /// cell callbacks receive these indices.
    pub fn items(mut self, items: impl IntoIterator<Item = usize>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    /// Shows the items in groups, each under a group header (a grouped `TableViewSource`).
    pub fn groups(mut self, groups: impl IntoIterator<Item = TableViewGroup>) -> Self {
        self.groups = Some(groups.into_iter().collect());
        self
    }

    /// Sets `SelectionMode` (default `Single`).
    pub fn selection_mode(mut self, mode: TableViewSelectionMode) -> Self {
        self.selection_mode = mode;
        self
    }

    /// The selected item (`SelectedItem`).
    pub fn selected(mut self, item: Option<usize>) -> Self {
        self.selected = item;
        self
    }

    /// Handles `SelectionChanged` with the newly selected item.
    pub fn on_selection_changed(
        mut self,
        handler: impl Fn(Option<usize>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selection_changed = Some(Rc::new(handler));
        self
    }

    /// Sets `CanUserSortColumns` (default `true`).
    pub fn can_user_sort_columns(mut self, can_sort: bool) -> Self {
        self.can_user_sort_columns = can_sort;
        self
    }

    /// Sets `CanUserResizeColumns` (default `true`).
    pub fn can_user_resize_columns(mut self, can_resize: bool) -> Self {
        self.can_user_resize_columns = can_resize;
        self
    }

    /// Handles `Sorted`. Set the column's [`TableViewColumn::sort_direction`] (and reset
    /// the others) and reorder the items to keep the sort.
    pub fn on_sorted(
        mut self,
        handler: impl Fn(&TableViewSortedEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_sorted = Some(Rc::new(handler));
        self
    }

    /// Sets `IsReadOnly` (default `true`): when `false`, text cells of columns that are
    /// not read-only can be edited.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// Handles `BeginningEdit` with the item and the column.
    pub fn on_beginning_edit(
        mut self,
        handler: impl Fn(usize, usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_beginning_edit = Some(Rc::new(handler));
        self
    }

    /// Handles `CellEditEnding`. On a commit, store the text and return `true`, or return
    /// `false` to keep the editor open (a validation error).
    pub fn on_cell_edit_ending(
        mut self,
        handler: impl Fn(&TableViewCellEditEndingEvent, &mut Window, &mut App) -> bool + 'static,
    ) -> Self {
        self.on_cell_edit_ending = Some(Rc::new(handler));
        self
    }

    /// Handles a group header's request to expand (`true`) or collapse a group.
    pub fn on_group_expansion_changed(
        mut self,
        handler: impl Fn(usize, bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_group_expansion_changed = Some(Rc::new(handler));
        self
    }

    /// Sets `Density`.
    pub fn density(mut self, density: TableViewDensity) -> Self {
        self.density = density;
        self
    }

    /// Sets `GridLinesVisibility`.
    pub fn grid_lines_visibility(mut self, visibility: TableViewGridLinesVisibility) -> Self {
        self.grid_lines = visibility;
        self
    }

    /// Sets `RowBackground`: the background of every row.
    pub fn row_background(mut self, background: Option<Color>) -> Self {
        self.row_background = background;
        self
    }

    /// Sets `AlternatingRowBackground`: the background of odd rows.
    pub fn alternating_row_background(mut self, background: Option<Color>) -> Self {
        self.alternating_row_background = background;
        self
    }

    /// Sets `EmptyTemplate`: shown instead of the rows when there are none.
    pub fn empty_template(
        mut self,
        template: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.empty_template = Some(Rc::new(template));
        self
    }

    /// Sets `HorizontalAlignment` (default `Stretch`). Any other alignment sizes the
    /// table to its columns.
    pub fn horizontal_alignment(mut self, alignment: HorizontalAlignment) -> Self {
        self.horizontal_alignment = alignment;
        self
    }

    /// The accessible name of each item's row.
    pub fn row_label(mut self, label: impl Fn(usize) -> SharedString + 'static) -> Self {
        self.row_label = Some(Rc::new(label));
        self
    }

    /// Sets the accessible name.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

/// Resolved metrics and brushes, shared by the row and header builders.
struct Metrics {
    theme: Theme,
    row_min_height: f32,
    cell_padding: Thickness,
    header_padding: Thickness,
    cell_text: TextSpec,
    header_text: TextSpec,
    grid_line: Color,
    vertical_line: f32,
    row_border: Thickness,
    row_background: Color,
    radius: CornerRadius,
}

/// Everything row, header, and key handlers need.
struct Shared {
    id: ElementId,
    columns: Vec<TableViewColumn>,
    widths: Vec<f32>,
    /// The width of the leading frozen columns (`ComputeLeadingFrozenWidth`).
    frozen_width: f32,
    frozen_count: usize,
    content_width: f32,
    rows: Vec<RowKind>,
    groups: Vec<TableViewGroup>,
    selection_mode: TableViewSelectionMode,
    selected: Option<usize>,
    on_selection_changed: Option<SelectionHandler>,
    can_user_sort_columns: bool,
    can_user_resize_columns: bool,
    on_sorted: Option<SortedHandler>,
    read_only: bool,
    on_beginning_edit: Option<BeginningEditHandler>,
    on_cell_edit_ending: Option<EditEndingHandler>,
    on_group_expansion_changed: Option<GroupHandler>,
    grid_lines: TableViewGridLinesVisibility,
    row_background: Option<Color>,
    alternating_row_background: Option<Color>,
    row_label: Option<CellText>,
    metrics: Metrics,
    state: Entity<TableState>,
}

impl Shared {
    fn item_row(&self, item: usize) -> Option<usize> {
        self.rows.iter().position(|row| *row == RowKind::Item(item))
    }

    fn sortable(&self, column: usize) -> bool {
        self.can_user_sort_columns && self.columns[column].can_sort
    }

    fn resizable(&self, column: usize) -> bool {
        self.can_user_resize_columns && self.columns[column].can_resize
    }

    /// `SelectRowIndexFromInteraction`: group headers are not selectable, and `toggle`
    /// (Ctrl) deselects a selected row.
    fn select_row(&self, row: usize, toggle: bool, window: &mut Window, cx: &mut App) {
        if self.selection_mode == TableViewSelectionMode::None {
            return;
        }
        let Some(RowKind::Item(item)) = self.rows.get(row).copied() else {
            return;
        };
        let next = if toggle && self.selected == Some(item) {
            None
        } else {
            Some(item)
        };
        if next != self.selected
            && let Some(handler) = &self.on_selection_changed
        {
            handler(next, window, cx);
        }
    }

    /// `FocusRow`: focuses a row and scrolls it into view.
    fn focus_row(&self, row: usize, window: &mut Window, cx: &mut App) {
        let focus = self.state.update(cx, |state, cx| {
            state.current_row = Some(row);
            if let Some((list, _)) = &state.list {
                reveal_list_item(list, row);
            }
            state.row_focus(row, cx)
        });
        focus.focus(window, cx);
        window.refresh();
    }

    /// The row that has focus, if any.
    fn focused_row(&self, window: &Window, cx: &App) -> Option<usize> {
        self.state
            .read(cx)
            .rows
            .iter()
            .find(|(row, focus)| **row < self.rows.len() && focus.is_focused(window))
            .map(|(row, _)| *row)
    }

    /// `GetEstimatedRowsPerPage`.
    fn rows_per_page(&self, cx: &App) -> usize {
        let viewport = self
            .state
            .read(cx)
            .horizontal
            .0
            .borrow()
            .viewport
            .size
            .height;
        let row = self.metrics.row_min_height;
        if viewport <= px(0.0) || row <= 0.0 {
            return 10;
        }
        ((f32::from(viewport) / row).floor() as usize).max(1)
    }

    /// `TableView::OnKeyDownForNavigation` and `OnKeyDownForEditing`.
    fn key_down(&self, event: &KeyDownEvent, window: &mut Window, cx: &mut App) -> bool {
        let modifiers = event.keystroke.modifiers;
        let key = event.keystroke.key.as_str();
        let editing = self.state.read(cx).edit.is_some();
        match key {
            "f2" if !editing => {
                return self.begin_edit_current(window, cx);
            }
            "escape" if editing => {
                self.end_edit(TableViewEditAction::Cancel, window, cx);
                return true;
            }
            "escape" if self.state.read(cx).resize.is_some() => {
                self.cancel_resize(cx);
                return true;
            }
            _ => {}
        }
        // An open editor owns its keys.
        if editing {
            return false;
        }
        if self.header_resize_key(event, window, cx) {
            return true;
        }
        let count = self.rows.len();
        if count == 0 {
            return false;
        }
        let focused = self.focused_row(window, cx);
        if key == "space" {
            if let Some(row) = focused {
                self.select_row(row, modifiers.control, window, cx);
                return true;
            }
            return false;
        }
        let control = modifiers.control;
        // Resume from the selected row when focus is elsewhere (Up and Down only).
        let anchor = focused.or_else(|| match key {
            "up" | "down" => self.selected.and_then(|item| self.item_row(item)),
            _ => None,
        });
        let last = count - 1;
        let Some(current) = anchor else {
            let initial = match key {
                "up" | "down" | "home" | "pageup" => 0,
                "end" => last,
                "pagedown" => self.rows_per_page(cx).saturating_sub(1).min(last),
                _ => return false,
            };
            self.focus_row(initial, window, cx);
            if !control {
                self.select_row(initial, false, window, cx);
            }
            return true;
        };
        let page = self.rows_per_page(cx);
        let (target, absolute) = match key {
            "up" => (current.saturating_sub(1), false),
            "down" => ((current + 1).min(last), false),
            "home" => (0, true),
            "end" => (last, true),
            "pageup" => (current.saturating_sub(page), true),
            "pagedown" => ((current + page).min(last), true),
            _ => return false,
        };
        if target != current {
            self.focus_row(target, window, cx);
            if !control {
                self.select_row(target, false, window, cx);
            }
            true
        } else {
            // Boundary no-ops of the absolute keys are consumed; Up and Down may leave.
            absolute
        }
    }

    /// `TryHandleHeaderColumnResizeKey`: Left and Right resize the column whose header
    /// has focus.
    fn header_resize_key(&self, event: &KeyDownEvent, window: &mut Window, cx: &mut App) -> bool {
        let key = event.keystroke.key.as_str();
        let direction = match key {
            "left" => -1.0,
            "right" => 1.0,
            _ => return false,
        };
        if event.keystroke.modifiers.alt || !self.can_user_resize_columns {
            return false;
        }
        let column = self
            .state
            .read(cx)
            .headers
            .iter()
            .find(|(column, focus)| **column < self.columns.len() && focus.is_focused(window))
            .map(|(column, _)| *column);
        let Some(column) = column.filter(|&column| self.resizable(column)) else {
            return false;
        };
        let step = if event.keystroke.modifiers.shift {
            KEYBOARD_INCREMENT * LARGE_INCREMENT_MULTIPLIER
        } else {
            KEYBOARD_INCREMENT
        };
        let width = self.clamp_width(column, self.widths[column] + direction * step);
        self.state.update(cx, |state, cx| {
            state.widths.insert(column, width);
            cx.notify();
        });
        true
    }

    /// Clamps a width to `MinWidth` and `MaxWidth` (`TableViewColumn::UpdateActualWidth`).
    fn clamp_width(&self, column: usize, width: f32) -> f32 {
        let column = &self.columns[column];
        let lo = column.min_width.max(0.0);
        let hi = column.max_width.max(lo);
        width.clamp(lo, hi)
    }

    fn cancel_resize(&self, cx: &mut App) {
        self.state.update(cx, |state, cx| {
            if let Some(drag) = state.resize.take() {
                if drag.moved {
                    match drag.previous {
                        Some(width) => state.widths.insert(drag.column, width),
                        None => state.widths.remove(&drag.column),
                    };
                }
                cx.notify();
            }
        });
    }

    /// `ToggleSortDirection`.
    fn toggle_sort(&self, column: usize, window: &mut Window, cx: &mut App) {
        if !self.sortable(column) {
            return;
        }
        if self.state.read(cx).edit.is_some()
            && !self.end_edit(TableViewEditAction::Commit, window, cx)
        {
            return;
        }
        let spec = &self.columns[column];
        let direction = spec.sort_cycle.next(spec.sort_direction);
        if let Some(handler) = &self.on_sorted {
            handler(&TableViewSortedEvent { column, direction }, window, cx);
        }
    }

    /// `BeginEdit` on the current cell (F2): the focused row with the current column.
    fn begin_edit_current(&self, window: &mut Window, cx: &mut App) -> bool {
        let Some(row) = self.focused_row(window, cx) else {
            return false;
        };
        let Some(RowKind::Item(item)) = self.rows.get(row).copied() else {
            return false;
        };
        let Some(column) = self.state.read(cx).current_column else {
            return false;
        };
        self.begin_edit(item, column, window, cx)
    }

    /// `TableView::BeginEdit`.
    fn begin_edit(&self, item: usize, column: usize, window: &mut Window, cx: &mut App) -> bool {
        let Some(spec) = self.columns.get(column) else {
            return false;
        };
        if self.read_only || !spec.editable() {
            return false;
        }
        if let Some(edit) = self.state.read(cx).edit.clone() {
            if edit.item == item && edit.column == column {
                return false;
            }
            if !self.end_edit(TableViewEditAction::Commit, window, cx) {
                return false;
            }
        }
        let Cell::Text(text) = &spec.cell else {
            return false;
        };
        if let Some(handler) = &self.on_beginning_edit {
            handler(item, column, window, cx);
        }
        let text = text(item);
        self.state.update(cx, |state, cx| {
            state.current_column = Some(column);
            state.edit = Some(Edit {
                item,
                column,
                text,
                prepare: true,
            });
            cx.notify();
        });
        true
    }

    /// `CommitEdit` / `CancelEdit`. Returns whether the edit closed.
    fn end_edit(&self, action: TableViewEditAction, window: &mut Window, cx: &mut App) -> bool {
        let Some(edit) = self.state.read(cx).edit.clone() else {
            return true;
        };
        let close = match &self.on_cell_edit_ending {
            Some(handler) => {
                let event = TableViewCellEditEndingEvent {
                    item: edit.item,
                    column: edit.column,
                    action,
                    text: edit.text.clone(),
                };
                handler(&event, window, cx) || action == TableViewEditAction::Cancel
            }
            None => true,
        };
        if !close {
            return false;
        }
        let row = self.item_row(edit.item);
        let focus = self.state.update(cx, |state, cx| {
            state.edit = None;
            cx.notify();
            row.map(|row| state.row_focus(row, cx))
        });
        if let Some(focus) = focus {
            focus.focus(window, cx);
        }
        true
    }

    /// The column under `x` (window coordinates) in a row whose cells start at `origin`.
    fn column_at(&self, x: Pixels, origin: Pixels, cx: &App) -> Option<usize> {
        let offset = self.state.read(cx).horizontal.offset();
        let local = f32::from(x - origin);
        let mut left = 0.0;
        for (column, width) in self.widths.iter().enumerate() {
            let visual = if column < self.frozen_count {
                left
            } else {
                left - f32::from(offset)
            };
            let visible_left = if column < self.frozen_count {
                visual
            } else {
                visual.max(self.frozen_width)
            };
            if local >= visible_left && local < visual + width {
                return Some(column);
            }
            left += width;
        }
        None
    }

    fn toggle_group(&self, group: usize, expand: Option<bool>, window: &mut Window, cx: &mut App) {
        let Some(current) = self.groups.get(group).map(|group| group.expanded) else {
            return;
        };
        let next = expand.unwrap_or(!current);
        if next != current
            && let Some(handler) = &self.on_group_expansion_changed
        {
            handler(group, next, window, cx);
        }
    }

    /// The background of a row in `Normal` (`TableViewRow::RefreshRowBackground`).
    fn base_background(&self, row: usize) -> Color {
        let banded = (!row.is_multiple_of(2))
            .then_some(self.alternating_row_background)
            .flatten();
        banded
            .or(self.row_background)
            .unwrap_or(self.metrics.row_background)
    }

    /// Lays cells out at the column widths: the frozen columns in place, the others
    /// shifted by the horizontal offset and clipped to the area after the frozen ones.
    fn lay_out(&self, mut cells: Vec<AnyElement>, offset: Pixels) -> Div {
        let scrolling = cells.split_off(self.frozen_count.min(cells.len()));
        div()
            .flex()
            .flex_row()
            .w_full()
            .child(div().flex().flex_row().flex_none().children(cells))
            .child(
                div().flex_1().min_w_0().overflow_hidden().flex().child(
                    div()
                        .relative()
                        .left(-offset)
                        .flex()
                        .flex_row()
                        .flex_none()
                        .children(scrolling),
                ),
            )
    }

    fn render_row(self: &Rc<Self>, row: usize, window: &mut Window, cx: &mut App) -> AnyElement {
        match self.rows[row] {
            RowKind::Item(item) => self.render_item_row(row, item, window, cx),
            RowKind::Group(group) => self.render_group_header(row, group, window, cx),
        }
    }

    fn render_item_row(
        self: &Rc<Self>,
        row: usize,
        item: usize,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let m = &self.metrics;
        let theme = &m.theme;
        let (focus, offset, edit) = self.state.update(cx, |state, cx| {
            (
                state.row_focus(row, cx),
                state.horizontal.offset(),
                state.edit.clone().filter(|edit| edit.item == item),
            )
        });
        let row_id = ElementId::from((self.id.clone(), format!("row-{row}")));
        let pointer = pointer_state((row_id.clone(), "pointer"), window, cx);
        let flags = *pointer.read(cx);
        let selected = self.selected == Some(item);
        let pressed = flags.pressed();
        let over = flags.hovered;
        // CommonStates of the TableViewRow template.
        let (background, foreground) = match (selected, pressed, over) {
            (false, false, false) => (
                self.base_background(row),
                keys::TABULAR_SURFACE_ROW_FOREGROUND_BRUSH,
            ),
            (false, false, true) => (
                theme.color(keys::TABULAR_SURFACE_ROW_BACKGROUND_POINTER_OVER_BRUSH),
                keys::TABULAR_SURFACE_ROW_FOREGROUND_POINTER_OVER_BRUSH,
            ),
            (false, true, _) => (
                theme.color(keys::TABULAR_SURFACE_ROW_BACKGROUND_PRESSED_BRUSH),
                keys::TABULAR_SURFACE_ROW_FOREGROUND_PRESSED_BRUSH,
            ),
            (true, false, false) => (
                theme.color(keys::TABULAR_SURFACE_ROW_BACKGROUND_SELECTED_BRUSH),
                keys::TABULAR_SURFACE_ROW_FOREGROUND_SELECTED_BRUSH,
            ),
            (true, false, true) => (
                theme.color(keys::TABULAR_SURFACE_ROW_BACKGROUND_SELECTED_POINTER_OVER_BRUSH),
                keys::TABULAR_SURFACE_ROW_FOREGROUND_SELECTED_POINTER_OVER_BRUSH,
            ),
            (true, true, _) => (
                theme.color(keys::TABULAR_SURFACE_ROW_BACKGROUND_SELECTED_PRESSED_BRUSH),
                keys::TABULAR_SURFACE_ROW_FOREGROUND_SELECTED_PRESSED_BRUSH,
            ),
        };
        let indicator = transition_value(
            (row_id.clone(), "indicator"),
            if selected { 1.0 } else { 0.0 },
            INDICATOR_FADE,
            // LinearDoubleKeyFrame.
            KeySpline {
                p1: (0.0, 0.0),
                p2: (1.0, 1.0),
            },
            window,
            cx,
        );

        let cells = (0..self.columns.len())
            .map(|column| {
                let editing = edit.as_ref().filter(|edit| edit.column == column);
                self.render_cell(row, item, column, editing, window, cx)
            })
            .collect();
        let focus_visual = keyboard_focused(&focus, window);
        let radius = m.radius;
        let focus_theme = theme.clone();
        let shared = self.clone();
        let click = self.clone();
        let root = div()
            .id(row_id)
            .role(Role::Row)
            .aria_selected(selected)
            .when_some(self.row_label.as_ref(), |root, label| {
                root.aria_label(label(item))
            })
            .test_support()
            .track_focus(&focus.tab_stop(true));
        track_pointer(root, &pointer)
            .on_mouse_down(
                MouseButton::Left,
                move |event: &MouseDownEvent, window, cx| {
                    shared.row_pressed(row, item, event, window, cx)
                },
            )
            .on_click(move |event, window, cx| {
                if !matches!(event, ClickEvent::Keyboard(_)) {
                    click.select_row(row, event.modifiers().control, window, cx);
                }
            })
            .relative()
            .w_full()
            .min_h(px(m.row_min_height))
            .bg(hsla(background))
            .when(self.grid_lines.horizontal(), |row| {
                row.border_b(px(m.row_border.bottom))
                    .border_color(hsla(m.grid_line))
            })
            .text_color(hsla(theme.color(foreground)))
            .child(self.lay_out(cells, offset))
            // PART_SelectionIndicator.
            .when(indicator > 0.0, |row| {
                row.child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(px(INDICATOR_LEFT))
                        .flex()
                        .items_center()
                        .child(
                            div()
                                .w(px(INDICATOR_WIDTH))
                                .h(px(INDICATOR_HEIGHT))
                                .rounded(px(INDICATOR_RADIUS))
                                .bg(hsla(
                                    theme.color(keys::TABULAR_SURFACE_SELECTION_INDICATOR_BRUSH),
                                ))
                                .opacity(indicator),
                        ),
                )
            })
            .when(focus_visual, |row| {
                row.child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| {
                            paint_focus_visual(
                                bounds,
                                radius,
                                Thickness::default(),
                                &focus_theme,
                                window,
                            )
                        },
                    )
                    .absolute()
                    .inset_0()
                    .size_full(),
                )
            })
            .into_any_element()
    }

    /// `TableViewRow::OnPointerPressed` and `OnPointerPressedForEditing`: focus the row,
    /// move the current cell, and begin an edit on a double click.
    fn row_pressed(
        &self,
        row: usize,
        item: usize,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut App,
    ) {
        let origin = self.state.read(cx).horizontal.0.borrow().viewport.origin.x;
        let column = self.column_at(event.position.x, origin, cx);
        let editing = self.state.read(cx).edit.clone();
        // A press inside the open editor belongs to the editor.
        if let (Some(edit), Some(column)) = (&editing, column)
            && edit.item == item
            && edit.column == column
        {
            return;
        }
        if editing.is_some() && !self.end_edit(TableViewEditAction::Commit, window, cx) {
            return;
        }
        let focus = self.state.update(cx, |state, cx| {
            state.current_row = Some(row);
            if column.is_some() {
                state.current_column = column;
            }
            state.row_focus(row, cx)
        });
        focus.focus(window, cx);
        if event.click_count >= 2
            && let Some(column) = column
        {
            self.begin_edit(item, column, window, cx);
        }
    }

    fn render_cell(
        self: &Rc<Self>,
        row: usize,
        item: usize,
        column: usize,
        edit: Option<&Edit>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let m = &self.metrics;
        let spec = &self.columns[column];
        let width = self.widths[column];
        let content = match (&spec.cell, edit) {
            (Cell::Text(_), Some(edit)) => EditorCell {
                id: (self.id.clone(), "editor").into(),
                edit: edit.clone(),
                width,
                padding: m.cell_padding,
                min_height: m.row_min_height,
                font_size: f32::from(m.cell_text.size),
                shared: self.clone(),
            }
            .into_any_element(),
            (Cell::Text(text), None) => div()
                .flex()
                .items_center()
                .size_full()
                .child(
                    div()
                        .w_full()
                        .pl(px(m.cell_padding.left))
                        .pr(px(m.cell_padding.right))
                        .pt(px(m.cell_padding.top))
                        .pb(px(m.cell_padding.bottom))
                        .font(m.cell_text.font())
                        .text_size(m.cell_text.size)
                        .line_height(m.cell_text.line_height(window))
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .text_ellipsis()
                        .child(text(item)),
                )
                .into_any_element(),
            (Cell::Template(template), _) => div()
                .flex()
                .flex_col()
                .justify_center()
                .size_full()
                .child(template(item, window, cx))
                .into_any_element(),
        };
        let cell = div()
            .flex()
            .flex_none()
            .w(px(width))
            .min_h(px(m.row_min_height))
            .overflow_hidden()
            .when(self.grid_lines.vertical(), |cell| {
                cell.border_r(px(m.vertical_line))
                    .border_color(hsla(m.grid_line))
            })
            .child(content);
        match &spec.cell_tooltip {
            Some(tooltip) => ToolTipService::new(
                (self.id.clone(), format!("cell-tooltip-{row}-{column}")),
                ToolTip::new(tooltip(item)),
                cell,
            )
            .into_any_element(),
            None => cell.into_any_element(),
        }
    }

    fn render_group_header(
        self: &Rc<Self>,
        row: usize,
        group: usize,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let m = &self.metrics;
        let theme = &m.theme;
        let style = theme.control_style("TableViewGroupHeader", None);
        let info = &self.groups[group];
        let (focus, offset) = self.state.update(cx, |state, cx| {
            (state.row_focus(row, cx), state.horizontal.offset())
        });
        let id = ElementId::from((self.id.clone(), format!("group-{group}")));
        let pointer = pointer_state((id.clone(), "pointer"), window, cx);
        let flags = *pointer.read(cx);
        // CommonStates of the TableViewGroupHeader template.
        let (background, foreground) = if flags.pressed() {
            (
                theme.color(keys::TABULAR_SURFACE_ROW_BACKGROUND_PRESSED_BRUSH),
                theme.color(keys::TABULAR_SURFACE_ROW_FOREGROUND_PRESSED_BRUSH),
            )
        } else if flags.hovered {
            (
                theme.color(keys::TABULAR_SURFACE_ROW_BACKGROUND_POINTER_OVER_BRUSH),
                theme.color(keys::TABULAR_SURFACE_ROW_FOREGROUND_POINTER_OVER_BRUSH),
            )
        } else {
            (
                style
                    .brush("Background")
                    .map(|brush| brush.representative_color())
                    .unwrap_or_else(|| {
                        theme.color(keys::TABULAR_SURFACE_GROUP_HEADER_BACKGROUND_BRUSH)
                    }),
                style
                    .brush("Foreground")
                    .map(|brush| brush.representative_color())
                    .unwrap_or_else(|| {
                        theme.color(keys::TABULAR_SURFACE_GROUP_HEADER_FOREGROUND_BRUSH)
                    }),
            )
        };
        let padding = style
            .thickness("Padding")
            .unwrap_or_else(|| theme.thickness(keys::TABLE_VIEW_GROUP_HEADER_PADDING));
        let border = style.thickness("BorderThickness").unwrap_or_default();
        let text = TextSpec::control(theme);
        let count_opacity = theme.double(keys::TABULAR_SURFACE_GROUP_HEADER_COUNT_OPACITY) as f32;
        let gutter = theme.double(keys::TABLE_VIEW_GROUP_EXPANDER_SIZE) as f32;
        let glyph = if info.expanded {
            EXPANDED_GLYPH
        } else {
            COLLAPSED_GLYPH
        };
        let focus_visual = keyboard_focused(&focus, window);
        let focus_theme = theme.clone();
        let key_shared = self.clone();
        let click_shared = self.clone();
        let focus_shared = self.clone();
        // TableViewGroupInfo.ItemCountText: TableViewGroupHeaderCountFormat "({0})".
        let count = format!("({})", info.items.len());
        let root = div()
            .id(id)
            .role(Role::Row)
            .aria_expanded(info.expanded)
            .aria_label(info.key.clone())
            .test_support()
            .track_focus(&focus.tab_stop(true));
        let action_shared = self.clone();
        let root = expand_actions(root, move |expanded, window, cx| {
            action_shared.toggle_group(group, Some(expanded), window, cx)
        });
        let band = track_pointer(root, &pointer)
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                // TableViewGroupHeader::OnKeyDown.
                let expand = match event.keystroke.key.as_str() {
                    "enter" | "space" => None,
                    "right" => Some(true),
                    "left" => Some(false),
                    _ => return,
                };
                key_shared.toggle_group(group, expand, window, cx);
                cx.stop_propagation();
            })
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                let focus = focus_shared.state.update(cx, |state, cx| {
                    state.current_row = Some(row);
                    state.row_focus(row, cx)
                });
                focus.focus(window, cx);
            })
            .on_click(move |event, window, cx| {
                if !matches!(event, ClickEvent::Keyboard(_)) {
                    click_shared.toggle_group(group, None, window, cx);
                }
            })
            .relative()
            .left(-offset)
            .w(px(self.content_width))
            .flex()
            .flex_row()
            .items_center()
            .gap(px(GROUP_HEADER_SPACING))
            .bg(hsla(background))
            .when(border.bottom > 0.0, |band| {
                band.border_b(px(border.bottom)).border_color(hsla(
                    theme.color(keys::TABULAR_SURFACE_GROUP_HEADER_BORDER_BRUSH),
                ))
            })
            .pl(px(padding.left))
            .pr(px(padding.right))
            .pt(px(padding.top))
            .pb(px(padding.bottom))
            .font(text.font())
            .text_size(text.size)
            .line_height(text.line_height(window))
            .text_color(hsla(foreground))
            // PART_ExpanderGutter with PART_ExpanderIcon.
            .child(
                div()
                    .flex()
                    .flex_none()
                    .justify_center()
                    .w(px(gutter))
                    .child(font_icon(
                        theme,
                        glyph,
                        EXPANDER_GLYPH_SIZE,
                        hsla(foreground),
                    )),
            )
            // TableViewDefaultGroupHeaderContentTemplate.
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(GROUP_HEADER_SPACING))
                    .min_w_0()
                    .child(
                        div()
                            .font(text.clone().with_weight(SEMI_BOLD).font())
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .text_ellipsis()
                            .child(info.key.clone()),
                    )
                    .child(div().opacity(count_opacity).child(count)),
            )
            .when(focus_visual, |band| {
                let radius = m.radius;
                band.child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| {
                            paint_focus_visual(
                                bounds,
                                radius,
                                Thickness::default(),
                                &focus_theme,
                                window,
                            )
                        },
                    )
                    .absolute()
                    .inset_0()
                    .size_full(),
                )
            });
        div()
            .w_full()
            .overflow_hidden()
            .child(band)
            .into_any_element()
    }

    /// The header band (`PART_HeaderRow`).
    fn render_header(self: &Rc<Self>, window: &mut Window, cx: &mut App) -> AnyElement {
        let m = &self.metrics;
        let theme = &m.theme;
        let offset = self.state.read(cx).horizontal.offset();
        let cells = (0..self.columns.len())
            .map(|column| self.render_header_cell(column, window, cx))
            .collect();
        let border = m.radius;
        div()
            .flex_none()
            .w_full()
            .bg(hsla(
                theme.color(keys::TABULAR_SURFACE_HEADER_BACKGROUND_BRUSH),
            ))
            .rounded_tl(px((border.top_left - 1.0).max(0.0)))
            .rounded_tr(px((border.top_right - 1.0).max(0.0)))
            .when(self.grid_lines.horizontal(), |band| {
                band.border_b(px(m.row_border.bottom))
                    .border_color(hsla(m.grid_line))
            })
            .overflow_hidden()
            .child(self.lay_out(cells, offset))
            .into_any_element()
    }

    fn render_header_cell(
        self: &Rc<Self>,
        column: usize,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let m = &self.metrics;
        let theme = &m.theme;
        let spec = &self.columns[column];
        let resizable = self.resizable(column);
        let sortable = self.sortable(column);
        let focus = self
            .state
            .update(cx, |state, cx| state.header_focus(column, cx));
        let focus_visual = resizable && keyboard_focused(&focus, window);
        let id = ElementId::from((self.id.clone(), format!("header-{column}")));
        let width = self.widths[column];
        let sort_size = theme.double(keys::SORT_INDICATOR_SIZE) as f32;
        let glyph_size = theme.double(keys::SORT_INDICATOR_GLYPH_SIZE) as f32;
        let sort_glyph = match spec.sort_direction {
            SortDirection::Descending => DESCENDING_GLYPH,
            _ => ASCENDING_GLYPH,
        };
        let sort_shared = self.clone();
        let mut cell = div()
            .id(id.clone())
            .role(Role::ColumnHeader)
            .aria_label(spec.header.clone())
            .test_support();
        if resizable {
            cell = cell.track_focus(&focus.tab_stop(true));
        }
        let cell = cell
            .when(sortable, |cell| {
                cell.on_click(move |event, window, cx| {
                    if !matches!(event, ClickEvent::Keyboard(_)) {
                        sort_shared.toggle_sort(column, window, cx);
                    }
                })
            })
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .w(px(width))
            .min_h(px(m.row_min_height))
            .overflow_hidden()
            // The header ContentPresenter: SemiBold at TableViewHeaderFontSize, with
            // the density's header padding.
            .child(
                div()
                    .w_full()
                    .pl(px(m.header_padding.left))
                    .pr(px(m.header_padding.right))
                    .pt(px(m.header_padding.top))
                    .pb(px(m.header_padding.bottom))
                    .font(m.header_text.font())
                    .text_size(m.header_text.size)
                    .line_height(m.header_text.line_height(window))
                    .whitespace_nowrap()
                    .child(spec.header.clone()),
            )
            // The header grid line: a Border of the vertical line width on the trailing edge.
            .when(self.grid_lines.vertical(), |cell| {
                cell.child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .right_0()
                        .w(px(m.vertical_line))
                        .bg(hsla(m.grid_line)),
                )
            })
            // The SortIndicator on the trailing edge; NoSort hides it with Opacity 0.
            .when(
                sortable && spec.sort_direction != SortDirection::None,
                |cell| {
                    cell.child(
                        div()
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .right_0()
                            .flex()
                            .items_center()
                            .child(
                                div()
                                    .size(px(sort_size))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(font_icon(
                                        theme,
                                        sort_glyph,
                                        glyph_size,
                                        hsla(theme.color(keys::SORT_INDICATOR_FOREGROUND)),
                                    )),
                            ),
                    )
                },
            )
            .when(resizable, |cell| {
                cell.child(self.render_gripper(column, window, cx))
            })
            .when(focus_visual, |cell| {
                let theme = theme.clone();
                cell.child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| {
                            paint_focus_visual(
                                bounds,
                                CornerRadius::default(),
                                Thickness::default(),
                                &theme,
                                window,
                            )
                        },
                    )
                    .absolute()
                    .inset_0()
                    .size_full(),
                )
            });
        match &spec.header_tooltip {
            Some(tooltip) => ToolTipService::new(
                (self.id.clone(), format!("header-tooltip-{column}")),
                ToolTip::new(tooltip.clone()),
                cell,
            )
            .into_any_element(),
            None => cell.into_any_element(),
        }
    }

    /// The `ResizeGripper` on a header's trailing edge.
    fn render_gripper(
        self: &Rc<Self>,
        column: usize,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let m = &self.metrics;
        let theme = &m.theme;
        let id = ElementId::from((self.id.clone(), format!("gripper-{column}")));
        let pointer = pointer_state((id.clone(), "pointer"), window, cx);
        let dragging = self
            .state
            .read(cx)
            .resize
            .is_some_and(|drag| drag.column == column);
        // CommonStates: PointerOver and Pressed show the Separator.
        let show = pointer.read(cx).hovered || dragging;
        let separator = theme.thickness(keys::RESIZE_GRIPPER_SEPARATOR_THICKNESS);
        let shared = self.clone();
        let width = self.widths[column];
        track_pointer(div().id(id), &pointer)
            .on_mouse_down(MouseButton::Left, move |event: &MouseDownEvent, _, cx| {
                // The gripper handles the press, so the header does not sort.
                cx.stop_propagation();
                let previous = shared.state.read(cx).widths.get(&column).copied();
                shared.state.update(cx, |state, cx| {
                    state.resize = Some(ResizeDrag {
                        column,
                        start_x: event.position.x,
                        start_width: width,
                        previous,
                        moved: false,
                    });
                    cx.notify();
                });
            })
            .absolute()
            .top_0()
            .bottom_0()
            .right_0()
            .w(px(
                theme.double(keys::TABLE_VIEW_RESIZE_GRIPPER_WIDTH) as f32
            ))
            .when(show, |gripper| {
                gripper.child(
                    div()
                        .size_full()
                        .border_r(px(separator.right))
                        .border_color(hsla(theme.color(keys::RESIZE_GRIPPER_SEPARATOR_BRUSH))),
                )
            })
    }
}

/// The editing `TextBox` of a text cell (`TableViewTextColumn::GenerateEditingElementCore`):
/// the cell's padding, font size, and row height.
#[derive(IntoElement)]
struct EditorCell {
    id: ElementId,
    edit: Edit,
    width: f32,
    padding: Thickness,
    min_height: f32,
    font_size: f32,
    shared: Rc<Shared>,
}

impl RenderOnce for EditorCell {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let prepare = self.edit.prepare.then(|| self.edit.text.clone());
        if prepare.is_some() {
            self.shared.state.update(cx, |state, _| {
                if let Some(edit) = &mut state.edit {
                    edit.prepare = false;
                }
            });
        }
        let changed = self.shared.clone();
        let enter = self.shared.clone();
        let blur = self.shared.clone();
        let escape = self.shared.clone();
        div()
            .flex()
            .items_center()
            .size_full()
            // Escape cancels the edit (`OnKeyDownForEditing`) before the editor sees it.
            .capture_action(move |_: &gpui_base::input::Escape, window, cx| {
                escape.end_edit(TableViewEditAction::Cancel, window, cx);
                cx.stop_propagation();
            })
            .child(
                TextBox::new(self.id)
                    .width(self.width)
                    .min_width(0.0)
                    .min_height(self.min_height)
                    .padding(self.padding)
                    .font_size(self.font_size)
                    .begin_edit(prepare)
                    .on_text_changed(move |text, _, cx| {
                        let text = text.clone();
                        changed.state.update(cx, |state, _| {
                            if let Some(edit) = &mut state.edit {
                                edit.text = text;
                            }
                        });
                    })
                    .on_enter(move |window, cx| {
                        enter.end_edit(TableViewEditAction::Commit, window, cx);
                    })
                    .on_focus_changed(move |focused, window, cx| {
                        // Commit when focus leaves the editor
                        // (`TableView::OnLosingFocusForEditing`).
                        if !focused && blur.state.read(cx).edit.is_some() {
                            blur.end_edit(TableViewEditAction::Commit, window, cx);
                        }
                    }),
            )
    }
}

/// `TableView::ResolveColumnWidths`: pixel and auto widths, then star shares of the
/// rest of the viewport, each clamped to the column's `MinWidth` and `MaxWidth`.
fn resolve_widths(
    columns: &[TableViewColumn],
    overrides: &HashMap<usize, f32>,
    items: &[usize],
    metrics: &Metrics,
    viewport: f32,
    window: &Window,
) -> Vec<f32> {
    let clamp = |column: &TableViewColumn, width: f32| {
        let lo = column.min_width.max(0.0);
        width.clamp(lo, column.max_width.max(lo))
    };
    let mut widths = vec![0.0; columns.len()];
    let mut fixed = 0.0;
    let mut stars = Vec::new();
    for (index, column) in columns.iter().enumerate() {
        let width = match overrides.get(&index) {
            Some(width) => GridLength::Pixel(*width),
            None => column.width,
        };
        let resolved = match width {
            GridLength::Pixel(width) => clamp(column, width),
            GridLength::Auto => {
                let header = f32::from(metrics.header_text.measure(&column.header, window))
                    + metrics.header_padding.left
                    + metrics.header_padding.right;
                let cells = match &column.cell {
                    Cell::Text(text) => items
                        .iter()
                        .map(|&item| {
                            f32::from(metrics.cell_text.measure(&text(item), window))
                                + metrics.cell_padding.left
                                + metrics.cell_padding.right
                        })
                        .fold(0.0, f32::max),
                    Cell::Template(_) => 0.0,
                };
                let desired = header.max(cells).ceil();
                clamp(
                    column,
                    if desired > 0.0 {
                        desired
                    } else {
                        DEFAULT_COLUMN_WIDTH
                    },
                )
            }
            GridLength::Star(factor) => {
                stars.push((index, factor.max(0.0)));
                continue;
            }
        };
        widths[index] = resolved;
        fixed += resolved;
    }
    let mut available = (viewport - fixed).max(0.0);
    let mut pool = stars;
    // Columns whose share falls outside their bounds take their bound and leave the
    // pool; the rest share what is left.
    loop {
        let total: f32 = pool.iter().map(|(_, factor)| factor).sum();
        let unit = if total > 0.0 { available / total } else { 0.0 };
        let clamped = pool.iter().position(|&(index, factor)| {
            let desired = unit * factor;
            let column = &columns[index];
            let lo = if factor > 0.0 {
                column.min_width.max(0.0)
            } else {
                0.0
            };
            desired != desired.clamp(lo, column.max_width.max(lo))
        });
        match clamped {
            Some(position) => {
                let (index, factor) = pool.remove(position);
                let column = &columns[index];
                let lo = if factor > 0.0 {
                    column.min_width.max(0.0)
                } else {
                    0.0
                };
                let width = (unit * factor).clamp(lo, column.max_width.max(lo));
                widths[index] = width;
                available = (available - width).max(0.0);
            }
            None => {
                for (index, factor) in pool {
                    widths[index] = unit * factor;
                }
                break;
            }
        }
    }
    widths
}

fn signature(rows: &[RowKind], density: TableViewDensity) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    density.hash(&mut hasher);
    rows.len().hash(&mut hasher);
    for row in rows {
        matches!(row, RowKind::Group(_)).hash(&mut hasher);
    }
    hasher.finish()
}

impl RenderOnce for TableView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let style = theme.control_style("TableView", None);
        let row_style = theme.control_style("TableViewRow", None);
        let (row_height_key, cell_padding_key, header_padding_key) = self.density.keys();
        let cell_size = theme.double(keys::TABLE_VIEW_CELL_FONT_SIZE) as f32;
        let header_size = theme.double(keys::TABLE_VIEW_HEADER_FONT_SIZE) as f32;
        let control_text = TextSpec::control(&theme);
        let metrics = Metrics {
            row_min_height: theme.double(row_height_key) as f32,
            cell_padding: theme.thickness(cell_padding_key),
            header_padding: theme.thickness(header_padding_key),
            cell_text: control_text
                .clone()
                .with_size(cell_size)
                .with_weight(NORMAL),
            header_text: control_text
                .clone()
                .with_size(header_size)
                .with_weight(SEMI_BOLD),
            grid_line: row_style
                .brush("BorderBrush")
                .map(|brush| brush.representative_color())
                .unwrap_or_else(|| theme.color(keys::TABULAR_SURFACE_GRID_LINE_BRUSH)),
            vertical_line: theme
                .thickness(keys::TABULAR_SURFACE_VERTICAL_GRID_LINE_THICKNESS)
                .right,
            row_border: row_style.thickness("BorderThickness").unwrap_or_default(),
            row_background: row_style
                .brush("Background")
                .map(|brush| brush.representative_color())
                .unwrap_or_else(|| theme.color(keys::TABULAR_SURFACE_ROW_BACKGROUND_BRUSH)),
            radius: row_style
                .corner_radius("CornerRadius")
                .unwrap_or_else(|| theme.corner_radius(keys::CONTROL_CORNER_RADIUS)),
            theme: theme.clone(),
        };

        let groups = self.groups.clone().unwrap_or_default();
        let rows: Vec<RowKind> = match &self.groups {
            Some(groups) => groups
                .iter()
                .enumerate()
                .flat_map(|(index, group)| {
                    std::iter::once(RowKind::Group(index)).chain(
                        group
                            .items
                            .iter()
                            .filter(|_| group.expanded)
                            .map(|&item| RowKind::Item(item)),
                    )
                })
                .collect(),
            None => self.items.iter().map(|&item| RowKind::Item(item)).collect(),
        };
        let all_items: Vec<usize> = rows
            .iter()
            .filter_map(|row| match row {
                RowKind::Item(item) => Some(*item),
                RowKind::Group(_) => None,
            })
            .collect();

        let column_count = self.columns.len();
        let state = window.use_keyed_state((self.id.clone(), "state"), cx, |_, _| TableState {
            list: None,
            rows: HashMap::new(),
            headers: HashMap::new(),
            current_row: None,
            current_column: None,
            horizontal: HorizontalScroll::default(),
            widths: HashMap::new(),
            column_count,
            resize: None,
            edit: None,
        });
        let signature = signature(&rows, self.density);
        let row_count = rows.len();
        let (list_state, overrides, horizontal) = state.update(cx, |state, _| {
            if state.column_count != column_count {
                state.column_count = column_count;
                state.widths.clear();
                state.headers.clear();
                state.resize = None;
                state.edit = None;
                state.current_column = None;
            }
            state.rows.retain(|row, _| *row < row_count);
            if state.current_row.is_some_and(|row| row >= row_count) {
                state.current_row = None;
            }
            // An edit ends with its cell: an edit left open would keep every key.
            if self.read_only
                || state
                    .edit
                    .as_ref()
                    .is_some_and(|edit| !rows.contains(&RowKind::Item(edit.item)))
            {
                state.edit = None;
            }
            let list = match &state.list {
                Some((list, previous)) if *previous == signature => list.clone(),
                Some((list, _)) => {
                    // Resetting scrolls to the first row.
                    let top = list.logical_scroll_top();
                    list.reset(row_count);
                    list.scroll_to(top);
                    let list = list.clone();
                    state.list = Some((list.clone(), signature));
                    list
                }
                None => {
                    let list = ListState::new(row_count, ListAlignment::Top, px(200.0));
                    state.list = Some((list.clone(), signature));
                    list
                }
            };
            (list, state.widths.clone(), state.horizontal.clone())
        });
        let viewport = f32::from(horizontal.0.borrow().viewport.size.width);
        let widths = resolve_widths(
            &self.columns,
            &overrides,
            &all_items,
            &metrics,
            viewport,
            window,
        );
        let content_width: f32 = widths.iter().sum();
        let frozen_count = self
            .columns
            .iter()
            .take_while(|column| column.frozen_edge == TableViewFrozenEdge::Leading)
            .count();
        let frozen_width = widths[..frozen_count].iter().sum();
        {
            let mut inner = horizontal.0.borrow_mut();
            inner.content = px(content_width);
            let max = (inner.content - inner.viewport.size.width).max(px(0.0));
            inner.offset = inner.offset.clamp(px(0.0), max);
        }

        let shared = Rc::new(Shared {
            id: self.id.clone(),
            columns: self.columns,
            widths,
            frozen_width,
            frozen_count,
            content_width,
            rows,
            groups,
            selection_mode: self.selection_mode,
            selected: self.selected,
            on_selection_changed: self.on_selection_changed,
            can_user_sort_columns: self.can_user_sort_columns,
            can_user_resize_columns: self.can_user_resize_columns,
            on_sorted: self.on_sorted,
            read_only: self.read_only,
            on_beginning_edit: self.on_beginning_edit,
            on_cell_edit_ending: self.on_cell_edit_ending,
            on_group_expansion_changed: self.on_group_expansion_changed,
            grid_lines: self.grid_lines,
            row_background: self.row_background,
            alternating_row_background: self.alternating_row_background,
            row_label: self.row_label,
            metrics,
            state: state.clone(),
        });

        let border = style
            .thickness("BorderThickness")
            .unwrap_or_else(|| Thickness::uniform(1.0));
        let radius = style
            .corner_radius("CornerRadius")
            .unwrap_or_else(|| theme.corner_radius(keys::CONTROL_CORNER_RADIUS));
        let background = style
            .brush("Background")
            .map(|brush| brush.representative_color())
            .unwrap_or_else(|| theme.color(keys::TABULAR_SURFACE_ROW_BACKGROUND_BRUSH));
        let foreground = style
            .brush("Foreground")
            .map(|brush| brush.representative_color())
            .unwrap_or_else(|| theme.color(keys::TABULAR_SURFACE_ROW_FOREGROUND_BRUSH));
        let border_brush = style
            .brush("BorderBrush")
            .map(|brush| brush.representative_color())
            .unwrap_or_else(|| theme.color(keys::TABULAR_SURFACE_GRID_LINE_BRUSH));

        // The rows repeater.
        let items = shared.clone();
        let body_list = list(list_state.clone(), move |row, window, cx| {
            items.render_row(row, window, cx)
        })
        .size_full();
        let empty = (row_count == 0)
            .then_some(self.empty_template)
            .flatten()
            .map(|template| {
                // PART_EmptyStatePresenter: content centered in the body.
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(template(window, cx))
            });
        let probe_scroll = horizontal.clone();
        let probe_state = state.clone();
        let wheel_shared = shared.clone();
        let drag_shared = shared.clone();
        let body = div()
            .id((self.id.clone(), "PART_BodyScroller"))
            .relative()
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_hidden()
            .on_scroll(move |event: &ScrollEvent, window, cx| {
                // Horizontal wheel input scrolls the columns.
                let delta = event.delta.pixel_delta(px(16.0));
                let dx = if delta.x != px(0.0) {
                    delta.x
                } else if event.modifiers.shift {
                    delta.y
                } else {
                    return;
                };
                let scroll = wheel_shared.state.read(cx).horizontal.clone();
                if scroll.scroll_to(scroll.offset() - dx) {
                    window.refresh();
                }
            })
            .child(body_list)
            .children(empty)
            .child(
                canvas(
                    move |bounds, window, cx| {
                        let changed = {
                            let mut inner = probe_scroll.0.borrow_mut();
                            let changed = inner.viewport.size.width != bounds.size.width;
                            inner.viewport = bounds;
                            changed
                        };
                        if changed {
                            notify_after_draw(&probe_state, window, cx);
                        }
                    },
                    move |_, _, window, cx| {
                        if drag_shared.state.read(cx).resize.is_none() {
                            return;
                        }
                        let move_shared = drag_shared.clone();
                        window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                            if !phase.bubble() {
                                return;
                            }
                            let Some(mut drag) = move_shared.state.read(cx).resize else {
                                return;
                            };
                            let delta = f32::from(event.position.x - drag.start_x);
                            if !drag.moved && delta.abs() < DRAG_DEADBAND {
                                return;
                            }
                            drag.moved = true;
                            let width =
                                move_shared.clamp_width(drag.column, drag.start_width + delta);
                            move_shared.state.update(cx, |state, cx| {
                                state.resize = Some(drag);
                                if state.widths.get(&drag.column) != Some(&width) {
                                    state.widths.insert(drag.column, width);
                                }
                                cx.notify();
                            });
                        });
                        let up_shared = drag_shared.clone();
                        window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                            if phase.bubble() && event.button == MouseButton::Left {
                                up_shared.state.update(cx, |state, cx| {
                                    state.resize = None;
                                    cx.notify();
                                });
                            }
                        });
                    },
                )
                .absolute()
                .inset_0()
                .size_full(),
            );
        let body = crate::scrolling::scroll_bars_overlay(
            body,
            (self.id.clone(), "ScrollViewer").into(),
            &list_state,
            Some(&horizontal),
            window,
            cx,
        );

        let natural = (self.horizontal_alignment != HorizontalAlignment::Stretch
            && !shared
                .columns
                .iter()
                .any(|column| matches!(column.width, GridLength::Star(_))))
        .then_some(content_width + border.left + border.right);
        let header = shared.render_header(window, cx);
        let key_shared = shared.clone();
        let has_width = self.style.size.width.is_some();
        let max_width = self.style.max_size.width;
        let mut root = div();
        *root.style() = self.style;
        root.id(self.id.clone())
            .role(Role::Grid)
            .when_some(self.label, |root, label| root.aria_label(label))
            .test_support()
            .on_key_down(move |event, window, cx| {
                if key_shared.key_down(event, window, cx) {
                    cx.stop_propagation();
                }
            })
            .flex()
            .flex_col()
            .when_some(natural, |root, width| {
                // Narrower than `MaxWidth` and than the parent, where the columns scroll.
                let max = match max_width {
                    Some(Length::Definite(DefiniteLength::Absolute(AbsoluteLength::Pixels(
                        max,
                    )))) => max,
                    _ => px(f32::INFINITY),
                };
                root.w(px(width).min(max)).max_w_full()
            })
            .when(natural.is_none() && !has_width, |root| root.w_full())
            .overflow_hidden()
            .bg(hsla(background))
            .border_t(px(border.top))
            .border_r(px(border.right))
            .border_b(px(border.bottom))
            .border_l(px(border.left))
            .border_color(hsla(border_brush))
            .rounded(px(radius.top_left))
            .text_color(hsla(foreground))
            .child(header)
            .child(body)
    }
}
