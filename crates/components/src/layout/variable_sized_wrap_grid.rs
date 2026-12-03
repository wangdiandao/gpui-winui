use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId, Hsla,
    InspectorElementId, IntoElement, LayoutId, Length, ParentElement, Pixels, Refineable as _,
    RenderOnce, Style, StyleRefinement, Styled, Window, point, px, size,
};
use gpui_winui_foundation::{
    ColorSpec, CornerRadiusRole, Direction, LogicalEdges, current_winui_theme,
};

use crate::layout::{
    Orientation,
    common::{PanelChrome, ResolvedPanelChrome},
};

/// Tile item inside a WinUI 3 [`VariableSizedWrapGrid`] carrying `row_span` and `column_span`.
pub struct VariableSizedWrapGridItem {
    row_span: usize,
    column_span: usize,
    element: AnyElement,
}

impl VariableSizedWrapGridItem {
    /// Creates a `1 × 1` [`VariableSizedWrapGridItem`].
    pub fn new(child: impl IntoElement) -> Self {
        Self {
            row_span: 1,
            column_span: 1,
            element: child.into_any_element(),
        }
    }

    /// Sets the number of rows spanned by this tile (clamped to at least `1`).
    pub fn row_span(mut self, span: usize) -> Self {
        self.row_span = span.max(1);
        self
    }

    /// Sets the number of columns spanned by this tile (clamped to at least `1`).
    pub fn column_span(mut self, span: usize) -> Self {
        self.column_span = span.max(1);
        self
    }
}

/// WinUI 3 [`VariableSizedWrapGrid`] packing tiles of variable `row_span × column_span` multiples
/// of a uniform base cell size (`item_width × item_height`) along either `Vertical` (default) or
/// `Horizontal` orientation.
#[derive(IntoElement)]
pub struct VariableSizedWrapGrid {
    id: Option<ElementId>,
    style: StyleRefinement,
    item_width: Option<Pixels>,
    item_height: Option<Pixels>,
    maximum_rows_or_columns: Option<usize>,
    orientation: Orientation,
    row_spacing: Pixels,
    column_spacing: Pixels,
    chrome: PanelChrome,
    items: Vec<VariableSizedWrapGridItem>,
}

impl VariableSizedWrapGrid {
    /// Creates an empty [`VariableSizedWrapGrid`] with `Orientation::Vertical` (matching WinUI 3).
    pub fn new() -> Self {
        Self {
            id: None,
            style: StyleRefinement::default(),
            item_width: None,
            item_height: None,
            maximum_rows_or_columns: None,
            orientation: Orientation::Vertical,
            row_spacing: px(0.0),
            column_spacing: px(0.0),
            chrome: PanelChrome::default(),
            items: Vec::new(),
        }
    }

    /// Assigns an optional [`ElementId`].
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the base unit cell width (when omitted, falls back to the first item's measured width,
    /// matching WinUI 3 `NaN` behavior).
    pub fn item_width(mut self, width: impl Into<Pixels>) -> Self {
        self.item_width = Some(width.into().max(px(1.0)));
        self
    }

    /// Sets the base unit cell height (when omitted, falls back to the first item's measured
    /// height, matching WinUI 3 `NaN` behavior).
    pub fn item_height(mut self, height: impl Into<Pixels>) -> Self {
        self.item_height = Some(height.into().max(px(1.0)));
        self
    }

    /// Caps the number of rows (in `Vertical` orientation) or columns (in `Horizontal` orientation)
    /// before wrapping (`0` clears the cap).
    pub fn maximum_rows_or_columns(mut self, max: usize) -> Self {
        self.maximum_rows_or_columns = (max > 0).then_some(max);
        self
    }

    /// Sets the packing [`Orientation`] (`Vertical` fills down columns first; `Horizontal` fills
    /// across rows first).
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Sets optional vertical spacing between adjacent cell rows.
    pub fn row_spacing(mut self, spacing: impl Into<Pixels>) -> Self {
        self.row_spacing = spacing.into().max(px(0.0));
        self
    }

    /// Sets optional horizontal spacing between adjacent cell columns.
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

    /// Appends a [`VariableSizedWrapGridItem`].
    pub fn item(mut self, item: VariableSizedWrapGridItem) -> Self {
        self.items.push(item);
        self
    }

    /// Appends multiple [`VariableSizedWrapGridItem`]s.
    pub fn items(mut self, items: impl IntoIterator<Item = VariableSizedWrapGridItem>) -> Self {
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

impl Default for VariableSizedWrapGrid {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for VariableSizedWrapGrid {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for VariableSizedWrapGrid {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.items
            .extend(elements.into_iter().map(VariableSizedWrapGridItem::new));
    }
}

impl RenderOnce for VariableSizedWrapGrid {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let chrome = self.chrome.resolve(&theme);
        let is_rtl = theme.layout.direction == Direction::Rtl;

        VariableSizedWrapGridElement {
            id: self.id,
            style: self.style,
            item_width: self.item_width.map(f32::from),
            item_height: self.item_height.map(f32::from),
            maximum_rows_or_columns: self.maximum_rows_or_columns,
            orientation: self.orientation,
            row_spacing: f32::from(self.row_spacing).max(0.0),
            column_spacing: f32::from(self.column_spacing).max(0.0),
            chrome,
            is_rtl,
            items: self.items,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct PackedCell {
    row: usize,
    col: usize,
    row_span: usize,
    col_span: usize,
}

struct VariableSizedWrapGridElement {
    id: Option<ElementId>,
    style: StyleRefinement,
    item_width: Option<f32>,
    item_height: Option<f32>,
    maximum_rows_or_columns: Option<usize>,
    orientation: Orientation,
    row_spacing: f32,
    column_spacing: f32,
    chrome: ResolvedPanelChrome,
    is_rtl: bool,
    items: Vec<VariableSizedWrapGridItem>,
}

impl VariableSizedWrapGridElement {
    fn resolve_unit_cell(&mut self, window: &mut Window, cx: &mut App) -> (f32, f32) {
        if let (Some(w), Some(h)) = (self.item_width, self.item_height) {
            return (w.max(1.0), h.max(1.0));
        }
        let first_size = self
            .items
            .first_mut()
            .map(|first| {
                let sz = first.element.layout_as_root(
                    size(AvailableSpace::MinContent, AvailableSpace::MinContent),
                    window,
                    cx,
                );
                (f32::from(sz.width).max(1.0), f32::from(sz.height).max(1.0))
            })
            .unwrap_or((100.0, 100.0));
        (
            self.item_width.unwrap_or(first_size.0).max(1.0),
            self.item_height.unwrap_or(first_size.1).max(1.0),
        )
    }

    fn pack_items(
        &self,
        cell_w: f32,
        cell_h: f32,
        avail_w: Option<f32>,
        avail_h: Option<f32>,
    ) -> (Vec<PackedCell>, usize, usize) {
        if self.items.is_empty() {
            return (Vec::new(), 0, 0);
        }

        let mut placements = Vec::with_capacity(self.items.len());

        match self.orientation {
            Orientation::Horizontal => {
                let fit_cols = avail_w.map(|w| {
                    let step = cell_w + self.column_spacing;
                    (((w + self.column_spacing) / step).floor() as usize).max(1)
                });
                let max_cols = match (self.maximum_rows_or_columns, fit_cols) {
                    (Some(m), Some(f)) => m.min(f).max(1),
                    (Some(m), None) => m.max(1),
                    (None, Some(f)) => f.max(1),
                    (None, None) => self
                        .items
                        .iter()
                        .map(|i| i.column_span)
                        .sum::<usize>()
                        .max(1),
                };

                // occupied[row][col]
                let mut occupied: Vec<Vec<bool>> = Vec::new();
                let mut used_rows = 0usize;
                let mut used_cols = 0usize;

                for item in &self.items {
                    let rspan = item.row_span.max(1);
                    let cspan = item.column_span.max(1).min(max_cols);

                    let mut r = 0usize;
                    let (row, col) = 'search: loop {
                        while occupied.len() < r + rspan {
                            occupied.push(vec![false; max_cols]);
                        }
                        for c in 0..=(max_cols - cspan) {
                            let mut fits = true;
                            'check: for dr in 0..rspan {
                                for dc in 0..cspan {
                                    if occupied[r + dr][c + dc] {
                                        fits = false;
                                        break 'check;
                                    }
                                }
                            }
                            if fits {
                                break 'search (r, c);
                            }
                        }
                        r += 1;
                    };
                    for dr in 0..rspan {
                        for dc in 0..cspan {
                            occupied[row + dr][col + dc] = true;
                        }
                    }
                    used_rows = used_rows.max(row + rspan);
                    used_cols = used_cols.max(col + cspan);
                    placements.push(PackedCell {
                        row,
                        col,
                        row_span: rspan,
                        col_span: cspan,
                    });
                }

                (placements, used_rows, used_cols)
            }
            Orientation::Vertical => {
                let fit_rows = avail_h.map(|h| {
                    let step = cell_h + self.row_spacing;
                    (((h + self.row_spacing) / step).floor() as usize).max(1)
                });
                let max_rows = match (self.maximum_rows_or_columns, fit_rows) {
                    (Some(m), Some(f)) => m.min(f).max(1),
                    (Some(m), None) => m.max(1),
                    (None, Some(f)) => f.max(1),
                    (None, None) => self.items.iter().map(|i| i.row_span).sum::<usize>().max(1),
                };

                // occupied[col][row]
                let mut occupied: Vec<Vec<bool>> = Vec::new();
                let mut used_rows = 0usize;
                let mut used_cols = 0usize;

                for item in &self.items {
                    let rspan = item.row_span.max(1).min(max_rows);
                    let cspan = item.column_span.max(1);

                    let mut c = 0usize;
                    let (row, col) = 'search: loop {
                        while occupied.len() < c + cspan {
                            occupied.push(vec![false; max_rows]);
                        }
                        for r in 0..=(max_rows - rspan) {
                            let mut fits = true;
                            'check: for dc in 0..cspan {
                                for dr in 0..rspan {
                                    if occupied[c + dc][r + dr] {
                                        fits = false;
                                        break 'check;
                                    }
                                }
                            }
                            if fits {
                                break 'search (r, c);
                            }
                        }
                        c += 1;
                    };
                    for dc in 0..cspan {
                        for dr in 0..rspan {
                            occupied[col + dc][row + dr] = true;
                        }
                    }
                    used_rows = used_rows.max(row + rspan);
                    used_cols = used_cols.max(col + cspan);
                    placements.push(PackedCell {
                        row,
                        col,
                        row_span: rspan,
                        col_span: cspan,
                    });
                }

                (placements, used_rows, used_cols)
            }
        }
    }
}

impl Element for VariableSizedWrapGridElement {
    type RequestLayoutState = (f32, f32);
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

        let (cell_w, cell_h) = self.resolve_unit_cell(window, cx);
        let needs_auto_w = matches!(style.size.width, Length::Auto);
        let needs_auto_h = matches!(style.size.height, Length::Auto);

        if needs_auto_w || needs_auto_h {
            let avail_w = match style.size.width {
                Length::Definite(gpui::DefiniteLength::Absolute(gpui::AbsoluteLength::Pixels(
                    w,
                ))) => Some((f32::from(w) - f32::from(self.chrome.horizontal_inset())).max(0.0)),
                _ => None,
            };
            let avail_h = match style.size.height {
                Length::Definite(gpui::DefiniteLength::Absolute(gpui::AbsoluteLength::Pixels(
                    h,
                ))) => Some((f32::from(h) - f32::from(self.chrome.vertical_inset())).max(0.0)),
                _ => None,
            };

            let (_, rows, cols) = self.pack_items(cell_w, cell_h, avail_w, avail_h);
            let total_w = if cols > 0 {
                cols as f32 * cell_w + (cols - 1) as f32 * self.column_spacing
            } else {
                0.0
            };
            let total_h = if rows > 0 {
                rows as f32 * cell_h + (rows - 1) as f32 * self.row_spacing
            } else {
                0.0
            };

            if needs_auto_w {
                style.size.width = (px(total_w) + self.chrome.horizontal_inset()).into();
            }
            if needs_auto_h {
                style.size.height = (px(total_h) + self.chrome.vertical_inset()).into();
            }
        }

        (window.request_layout(style, None, cx), (cell_w, cell_h))
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        unit_cell: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let (cell_w, cell_h) = *unit_cell;
        let inner_w =
            (f32::from(bounds.size.width) - f32::from(self.chrome.horizontal_inset())).max(0.0);
        let inner_h =
            (f32::from(bounds.size.height) - f32::from(self.chrome.vertical_inset())).max(0.0);

        let (placements, _, used_cols) =
            self.pack_items(cell_w, cell_h, Some(inner_w), Some(inner_h));
        let total_grid_w = if used_cols > 0 {
            (used_cols as f32 * cell_w + (used_cols - 1) as f32 * self.column_spacing).max(inner_w)
        } else {
            inner_w
        };

        let content_origin =
            bounds.origin + point(self.chrome.inset_left(), self.chrome.inset_top());

        for (item, cell) in self.items.iter_mut().zip(placements) {
            let w =
                cell.col_span as f32 * cell_w + (cell.col_span - 1) as f32 * self.column_spacing;
            let h = cell.row_span as f32 * cell_h + (cell.row_span - 1) as f32 * self.row_spacing;
            let logical_x = cell.col as f32 * (cell_w + self.column_spacing);
            let x = if self.is_rtl {
                (total_grid_w - logical_x - w).max(0.0)
            } else {
                logical_x
            };
            let y = cell.row as f32 * (cell_h + self.row_spacing);

            item.element.layout_as_root(
                size(
                    AvailableSpace::Definite(px(w)),
                    AvailableSpace::Definite(px(h)),
                ),
                window,
                cx,
            );
            item.element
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
