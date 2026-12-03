use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId, Hsla,
    InspectorElementId, IntoElement, LayoutId, Length, ParentElement, Pixels, Refineable as _,
    RenderOnce, Size, Style, StyleRefinement, Styled, Window, point, px, size,
};
use gpui_winui_foundation::{
    ColorSpec, CornerRadiusRole, Direction, LogicalEdges, current_winui_theme,
};

use crate::layout::common::{PanelChrome, ResolvedPanelChrome, TrackSpec, resolve_tracks_1d};

/// WinUI 3 track sizing unit for [`RowDefinition`], [`ColumnDefinition`], and
/// [`crate::layout::TwoPaneView`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GridLength {
    /// Sizes the track to fit the intrinsic size of its children.
    Auto,
    /// Sizes the track to an exact logical pixel length.
    Px(f32),
    /// Allocates a proportional share of remaining space after `Px` and `Auto` tracks.
    Star(f32),
}

impl Default for GridLength {
    fn default() -> Self {
        Self::Star(1.0)
    }
}

impl GridLength {
    /// Creates an auto-sized track (`GridLength::Auto`).
    pub const fn auto() -> Self {
        Self::Auto
    }

    /// Creates a fixed-pixel track (`GridLength::Px`).
    pub const fn px(value: f32) -> Self {
        Self::Px(value)
    }

    /// Creates a proportional star-weighted track (`GridLength::Star`).
    pub const fn star(weight: f32) -> Self {
        Self::Star(weight)
    }
}

/// Row track definition inside a WinUI 3 [`Grid`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RowDefinition {
    /// Track height rule (defaults to `GridLength::Star(1.0)`).
    pub height: GridLength,
    /// Minimum row height in logical pixels (defaults to `0.0`).
    pub min_height: f32,
    /// Maximum row height in logical pixels (defaults to `f32::INFINITY`).
    pub max_height: f32,
}

impl Default for RowDefinition {
    fn default() -> Self {
        Self::new(GridLength::Star(1.0))
    }
}

impl RowDefinition {
    /// Creates a [`RowDefinition`] with the given [`GridLength`].
    pub const fn new(height: GridLength) -> Self {
        Self {
            height,
            min_height: 0.0,
            max_height: f32::INFINITY,
        }
    }

    /// Creates an auto-sized row (`GridLength::Auto`).
    pub const fn auto() -> Self {
        Self::new(GridLength::Auto)
    }

    /// Creates a fixed-height row (`GridLength::Px`).
    pub const fn px(height: f32) -> Self {
        Self::new(GridLength::Px(height))
    }

    /// Creates a star-weighted row (`GridLength::Star`).
    pub const fn star(weight: f32) -> Self {
        Self::new(GridLength::Star(weight))
    }

    /// Sets the minimum row height in logical pixels.
    pub const fn min_height(mut self, min: f32) -> Self {
        self.min_height = min;
        self
    }

    /// Sets the maximum row height in logical pixels.
    pub const fn max_height(mut self, max: f32) -> Self {
        self.max_height = max;
        self
    }

    pub(crate) fn as_track(self) -> TrackSpec {
        TrackSpec {
            length: self.height,
            min: self.min_height,
            max: self.max_height,
        }
    }
}

/// Column track definition inside a WinUI 3 [`Grid`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColumnDefinition {
    /// Track width rule (defaults to `GridLength::Star(1.0)`).
    pub width: GridLength,
    /// Minimum column width in logical pixels (defaults to `0.0`).
    pub min_width: f32,
    /// Maximum column width in logical pixels (defaults to `f32::INFINITY`).
    pub max_width: f32,
}

impl Default for ColumnDefinition {
    fn default() -> Self {
        Self::new(GridLength::Star(1.0))
    }
}

impl ColumnDefinition {
    /// Creates a [`ColumnDefinition`] with the given [`GridLength`].
    pub const fn new(width: GridLength) -> Self {
        Self {
            width,
            min_width: 0.0,
            max_width: f32::INFINITY,
        }
    }

    /// Creates an auto-sized column (`GridLength::Auto`).
    pub const fn auto() -> Self {
        Self::new(GridLength::Auto)
    }

    /// Creates a fixed-width column (`GridLength::Px`).
    pub const fn px(width: f32) -> Self {
        Self::new(GridLength::Px(width))
    }

    /// Creates a star-weighted column (`GridLength::Star`).
    pub const fn star(weight: f32) -> Self {
        Self::new(GridLength::Star(weight))
    }

    /// Sets the minimum column width in logical pixels.
    pub const fn min_width(mut self, min: f32) -> Self {
        self.min_width = min;
        self
    }

    /// Sets the maximum column width in logical pixels.
    pub const fn max_width(mut self, max: f32) -> Self {
        self.max_width = max;
        self
    }

    pub(crate) fn as_track(self) -> TrackSpec {
        TrackSpec {
            length: self.width,
            min: self.min_width,
            max: self.max_width,
        }
    }
}

/// Positioned child inside a WinUI 3 [`Grid`] carrying attached `row`, `column`, `row_span`, and
/// `column_span` placement properties.
pub struct GridItem {
    row: usize,
    column: usize,
    row_span: usize,
    column_span: usize,
    element: AnyElement,
}

impl GridItem {
    /// Wraps `child` as a [`GridItem`] defaulting to row `0`, column `0`, span `1 × 1`.
    pub fn new(child: impl IntoElement) -> Self {
        Self {
            row: 0,
            column: 0,
            row_span: 1,
            column_span: 1,
            element: child.into_any_element(),
        }
    }

    /// Sets the zero-based starting row index.
    pub fn row(mut self, row: usize) -> Self {
        self.row = row;
        self
    }

    /// Sets the zero-based starting column index.
    pub fn column(mut self, column: usize) -> Self {
        self.column = column;
        self
    }

    /// Sets the number of rows spanned by this item (clamped to at least `1`).
    pub fn row_span(mut self, span: usize) -> Self {
        self.row_span = span.max(1);
        self
    }

    /// Sets the number of columns spanned by this item (clamped to at least `1`).
    pub fn column_span(mut self, span: usize) -> Self {
        self.column_span = span.max(1);
        self
    }
}

/// WinUI 3 [`Grid`] 2D track layout supporting `Auto`, `Px`, and `Star` row/column definitions,
/// min/max track constraints, inter-track spacing, cell spans, and RTL column mirroring.
#[derive(IntoElement)]
pub struct Grid {
    id: Option<ElementId>,
    style: StyleRefinement,
    rows: Vec<RowDefinition>,
    columns: Vec<ColumnDefinition>,
    row_spacing: Pixels,
    column_spacing: Pixels,
    chrome: PanelChrome,
    items: Vec<GridItem>,
}

impl Grid {
    /// Creates an empty [`Grid`]. When no row or column definitions are provided, WinUI 3 defaults
    /// to a single `1*` row and single `1*` column.
    pub fn new() -> Self {
        Self {
            id: None,
            style: StyleRefinement::default(),
            rows: Vec::new(),
            columns: Vec::new(),
            row_spacing: px(0.0),
            column_spacing: px(0.0),
            chrome: PanelChrome::default(),
            items: Vec::new(),
        }
    }

    /// Assigns an optional [`ElementId`] to the grid container.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Appends a single [`RowDefinition`].
    pub fn row_definition(mut self, def: RowDefinition) -> Self {
        self.rows.push(def);
        self
    }

    /// Replaces the grid's row definitions.
    pub fn row_definitions(mut self, defs: impl IntoIterator<Item = RowDefinition>) -> Self {
        self.rows = defs.into_iter().collect();
        self
    }

    /// Appends a single [`ColumnDefinition`].
    pub fn column_definition(mut self, def: ColumnDefinition) -> Self {
        self.columns.push(def);
        self
    }

    /// Replaces the grid's column definitions.
    pub fn column_definitions(mut self, defs: impl IntoIterator<Item = ColumnDefinition>) -> Self {
        self.columns = defs.into_iter().collect();
        self
    }

    /// Sets vertical spacing between adjacent rows (defaults to `0 epx`).
    pub fn row_spacing(mut self, spacing: impl Into<Pixels>) -> Self {
        self.row_spacing = spacing.into().max(px(0.0));
        self
    }

    /// Sets horizontal spacing between adjacent columns (defaults to `0 epx`).
    pub fn column_spacing(mut self, spacing: impl Into<Pixels>) -> Self {
        self.column_spacing = spacing.into().max(px(0.0));
        self
    }

    /// Sets equal row and column spacing.
    pub fn spacing(mut self, spacing: impl Into<Pixels>) -> Self {
        let spacing = spacing.into().max(px(0.0));
        self.row_spacing = spacing;
        self.column_spacing = spacing;
        self
    }

    /// Adds a placed [`GridItem`].
    pub fn item(mut self, item: GridItem) -> Self {
        self.items.push(item);
        self
    }

    /// Adds multiple placed [`GridItem`]s.
    pub fn items(mut self, items: impl IntoIterator<Item = GridItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Sets uniform padding on all four sides.
    pub fn padding(mut self, padding: impl Into<Pixels>) -> Self {
        self.chrome.set_padding(padding);
        self
    }

    /// Sets direction-aware [`LogicalEdges`] padding.
    pub fn padding_edges(mut self, edges: LogicalEdges) -> Self {
        self.chrome.set_padding_edges(edges);
        self
    }

    /// Sets the semantic background [`ColorSpec`] or [`gpui_winui_foundation::ColorRole`].
    pub fn background(mut self, color: impl Into<ColorSpec>) -> Self {
        self.chrome.set_background(color);
        self
    }

    /// Sets an explicit GPUI [`Hsla`] background fill.
    pub fn background_hsla(mut self, color: impl Into<Hsla>) -> Self {
        self.chrome.set_background_hsla(color);
        self
    }

    /// Sets the semantic border brush [`ColorSpec`].
    pub fn border_brush(mut self, color: impl Into<ColorSpec>) -> Self {
        self.chrome.set_border_brush(color);
        self
    }

    /// Sets an explicit GPUI [`Hsla`] border brush color.
    pub fn border_brush_hsla(mut self, color: impl Into<Hsla>) -> Self {
        self.chrome.set_border_brush_hsla(color);
        self
    }

    /// Sets uniform border thickness in logical pixels.
    pub fn border_thickness(mut self, thickness: impl Into<Pixels>) -> Self {
        self.chrome.set_border_thickness(thickness);
        self
    }

    /// Sets the corner radius from a WinUI [`CornerRadiusRole`].
    pub fn corner_radius(mut self, role: CornerRadiusRole) -> Self {
        self.chrome.set_corner_radius(role);
        self
    }

    /// Sets an explicit uniform corner radius in logical pixels.
    pub fn corner_radius_px(mut self, radius: impl Into<Pixels>) -> Self {
        self.chrome.set_corner_radius_px(radius);
        self
    }
}

impl Default for Grid {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for Grid {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Grid {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.items.extend(elements.into_iter().map(GridItem::new));
    }
}

impl RenderOnce for Grid {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let chrome = self.chrome.resolve(&theme);
        let is_rtl = theme.layout.direction == Direction::Rtl;

        let rows = if self.rows.is_empty() {
            vec![RowDefinition::star(1.0)]
        } else {
            self.rows
        };
        let columns = if self.columns.is_empty() {
            vec![ColumnDefinition::star(1.0)]
        } else {
            self.columns
        };

        GridElement {
            id: self.id,
            style: self.style,
            rows,
            columns,
            row_spacing: f32::from(self.row_spacing).max(0.0),
            column_spacing: f32::from(self.column_spacing).max(0.0),
            chrome,
            is_rtl,
            items: self.items,
        }
    }
}

struct GridElement {
    id: Option<ElementId>,
    style: StyleRefinement,
    rows: Vec<RowDefinition>,
    columns: Vec<ColumnDefinition>,
    row_spacing: f32,
    column_spacing: f32,
    chrome: ResolvedPanelChrome,
    is_rtl: bool,
    items: Vec<GridItem>,
}

impl GridElement {
    fn clamped_span(&self, item: &GridItem) -> (usize, usize, usize, usize) {
        let num_rows = self.rows.len();
        let num_cols = self.columns.len();
        let r = item.row.min(num_rows - 1);
        let c = item.column.min(num_cols - 1);
        let rspan = item.row_span.max(1).min(num_rows - r);
        let cspan = item.column_span.max(1).min(num_cols - c);
        (r, c, rspan, cspan)
    }

    fn solve_columns(
        &mut self,
        available_width: Option<f32>,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<f32> {
        let num_cols = self.columns.len();
        let col_specs: Vec<TrackSpec> = self.columns.iter().map(|c| c.as_track()).collect();
        let mut col_content = vec![0.0f32; num_cols];

        let mut single_col_needed = false;
        let mut multi_col_items = Vec::new();

        for i in 0..self.items.len() {
            let (_, c, _, cspan) = self.clamped_span(&self.items[i]);
            let spans_auto_or_unconstrained = (c..c + cspan).any(|col| {
                matches!(self.columns[col].width, GridLength::Auto)
                    || (available_width.is_none()
                        && matches!(self.columns[col].width, GridLength::Star(_)))
            });
            if !spans_auto_or_unconstrained {
                continue;
            }
            let measured = self.items[i].element.layout_as_root(
                size(AvailableSpace::MinContent, AvailableSpace::MinContent),
                window,
                cx,
            );
            let w = f32::from(measured.width).max(0.0);
            if cspan == 1 {
                col_content[c] = col_content[c].max(w);
                single_col_needed = true;
            } else {
                multi_col_items.push((c, cspan, w));
            }
        }
        let _ = single_col_needed;

        // Distribute multi-column item widths across spanned Auto/unconstrained tracks.
        for (c, cspan, needed_w) in multi_col_items {
            let gap = self.column_spacing * (cspan - 1) as f32;
            let mut current = gap;
            let mut expandable = Vec::new();
            for col in c..c + cspan {
                match self.columns[col].width {
                    GridLength::Px(v) => current += col_specs[col].clamp(v.max(0.0)),
                    GridLength::Auto => {
                        current += col_specs[col].clamp(col_content[col]);
                        expandable.push(col);
                    }
                    GridLength::Star(_) => {
                        if available_width.is_none() {
                            current += col_specs[col].clamp(col_content[col]);
                            expandable.push(col);
                        }
                    }
                }
            }
            let deficit = needed_w - current;
            if deficit > 0.0 && !expandable.is_empty() {
                let share = deficit / expandable.len() as f32;
                for col in expandable {
                    col_content[col] += share;
                }
            }
        }

        resolve_tracks_1d(
            &col_specs,
            &col_content,
            available_width,
            self.column_spacing,
        )
    }

    fn solve_rows(
        &mut self,
        col_widths: &[f32],
        available_height: Option<f32>,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<f32> {
        let num_rows = self.rows.len();
        let row_specs: Vec<TrackSpec> = self.rows.iter().map(|r| r.as_track()).collect();
        let mut row_content = vec![0.0f32; num_rows];
        let mut multi_row_items = Vec::new();

        for i in 0..self.items.len() {
            let (r, c, rspan, cspan) = self.clamped_span(&self.items[i]);
            let spans_auto_or_unconstrained = (r..r + rspan).any(|row| {
                matches!(self.rows[row].height, GridLength::Auto)
                    || (available_height.is_none()
                        && matches!(self.rows[row].height, GridLength::Star(_)))
            });
            if !spans_auto_or_unconstrained {
                continue;
            }
            let cell_w: f32 = col_widths[c..c + cspan].iter().sum::<f32>()
                + self.column_spacing * (cspan - 1) as f32;
            let measured = self.items[i].element.layout_as_root(
                size(
                    AvailableSpace::Definite(px(cell_w)),
                    AvailableSpace::MinContent,
                ),
                window,
                cx,
            );
            let h = f32::from(measured.height).max(0.0);
            if rspan == 1 {
                row_content[r] = row_content[r].max(h);
            } else {
                multi_row_items.push((r, rspan, h));
            }
        }

        for (r, rspan, needed_h) in multi_row_items {
            let gap = self.row_spacing * (rspan - 1) as f32;
            let mut current = gap;
            let mut expandable = Vec::new();
            for row in r..r + rspan {
                match self.rows[row].height {
                    GridLength::Px(v) => current += row_specs[row].clamp(v.max(0.0)),
                    GridLength::Auto => {
                        current += row_specs[row].clamp(row_content[row]);
                        expandable.push(row);
                    }
                    GridLength::Star(_) => {
                        if available_height.is_none() {
                            current += row_specs[row].clamp(row_content[row]);
                            expandable.push(row);
                        }
                    }
                }
            }
            let deficit = needed_h - current;
            if deficit > 0.0 && !expandable.is_empty() {
                let share = deficit / expandable.len() as f32;
                for row in expandable {
                    row_content[row] += share;
                }
            }
        }

        resolve_tracks_1d(&row_specs, &row_content, available_height, self.row_spacing)
    }
}

impl Element for GridElement {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        self.id.clone()
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = Style::default();
        style.refine(&self.style);

        let needs_auto_w = matches!(style.size.width, Length::Auto);
        let needs_auto_h = matches!(style.size.height, Length::Auto);

        if needs_auto_w || needs_auto_h {
            let avail_w = match style.size.width {
                Length::Definite(gpui::DefiniteLength::Absolute(gpui::AbsoluteLength::Pixels(
                    w,
                ))) => Some((f32::from(w) - f32::from(self.chrome.horizontal_inset())).max(0.0)),
                _ => None,
            };
            let col_widths = self.solve_columns(avail_w, window, cx);
            let row_heights = self.solve_rows(&col_widths, None, window, cx);

            if needs_auto_w {
                let total_w: f32 = col_widths.iter().sum::<f32>()
                    + self.column_spacing * self.columns.len().saturating_sub(1) as f32;
                style.size.width = (px(total_w) + self.chrome.horizontal_inset()).into();
            }
            if needs_auto_h {
                let total_h: f32 = row_heights.iter().sum::<f32>()
                    + self.row_spacing * self.rows.len().saturating_sub(1) as f32;
                style.size.height = (px(total_h) + self.chrome.vertical_inset()).into();
            }
        }

        (window.request_layout(style, None, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let inner_w =
            (f32::from(bounds.size.width) - f32::from(self.chrome.horizontal_inset())).max(0.0);
        let inner_h =
            (f32::from(bounds.size.height) - f32::from(self.chrome.vertical_inset())).max(0.0);

        let col_widths = self.solve_columns(Some(inner_w), window, cx);
        let row_heights = self.solve_rows(&col_widths, Some(inner_h), window, cx);

        let mut col_offsets = Vec::with_capacity(col_widths.len());
        let mut cursor_x = 0.0f32;
        for (idx, &w) in col_widths.iter().enumerate() {
            if idx > 0 {
                cursor_x += self.column_spacing;
            }
            col_offsets.push(cursor_x);
            cursor_x += w;
        }
        let total_cols_w = cursor_x.max(inner_w);

        let mut row_offsets = Vec::with_capacity(row_heights.len());
        let mut cursor_y = 0.0f32;
        for (idx, &h) in row_heights.iter().enumerate() {
            if idx > 0 {
                cursor_y += self.row_spacing;
            }
            row_offsets.push(cursor_y);
            cursor_y += h;
        }

        let content_origin =
            bounds.origin + point(self.chrome.inset_left(), self.chrome.inset_top());

        for i in 0..self.items.len() {
            let (r, c, rspan, cspan) = self.clamped_span(&self.items[i]);
            let cell_w: f32 = col_widths[c..c + cspan].iter().sum::<f32>()
                + self.column_spacing * (cspan - 1) as f32;
            let cell_h: f32 = row_heights[r..r + rspan].iter().sum::<f32>()
                + self.row_spacing * (rspan - 1) as f32;

            let logical_x = col_offsets[c];
            let x = if self.is_rtl {
                (total_cols_w - logical_x - cell_w).max(0.0)
            } else {
                logical_x
            };
            let y = row_offsets[r];

            let cell_size: Size<AvailableSpace> = size(
                AvailableSpace::Definite(px(cell_w)),
                AvailableSpace::Definite(px(cell_h)),
            );
            self.items[i].element.layout_as_root(cell_size, window, cx);
            self.items[i]
                .element
                .prepaint_at(content_origin + point(px(x), px(y)), window, cx);
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        _: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.chrome.paint(bounds, window);
        for item in &mut self.items {
            item.element.paint(window, cx);
        }
    }
}
