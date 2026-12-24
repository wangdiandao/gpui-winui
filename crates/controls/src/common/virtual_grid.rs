//! A wrapping grid of equally sized cells that builds only the cells in view.
//!
//! XAML's `ItemsWrapGrid` and the `UniformGridLayout` of `ItemsRepeater` realize the
//! items near the viewport and arrange the others by arithmetic. The viewport here is
//! the content mask, so the grid also virtualizes inside an application's
//! `ScrollViewer`, as `ItemsRepeater` does with its effective viewport.

use std::{ops::Range, rc::Rc};

use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId,
    InspectorElementId, LayoutId, Pixels, Size, Style, Window, point, px, size,
};

use super::layouts::UniformGridLayout;

/// Builds the element of a cell. The size is the cell size, or `None` for the item
/// that is built to measure it.
type CellBuilder = Rc<dyn Fn(usize, Option<Size<Pixels>>, &mut Window, &mut App) -> AnyElement>;

/// Receives the window bounds of every cell, in or out of view.
type BoundsRecorder = Rc<dyn Fn(usize, Bounds<Pixels>)>;

/// How the cell size is found.
#[derive(Clone, Copy)]
enum Cells {
    /// Every cell takes the size of the first item (`ItemsWrapGrid`).
    FirstItem { max_columns: Option<usize> },
    /// The layout computes the cells from the available width.
    Uniform(UniformGridLayout),
}

/// The arrangement for one width.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Arrangement {
    columns: usize,
    cell: Size<Pixels>,
    gap: Size<Pixels>,
}

impl Arrangement {
    fn rows(&self, count: usize) -> usize {
        count.div_ceil(self.columns.max(1))
    }

    fn size(&self, count: usize) -> Size<Pixels> {
        let extent = |n: usize, cell: Pixels, gap: Pixels| {
            cell * n as f32 + gap * n.saturating_sub(1) as f32
        };
        size(
            extent(self.columns.min(count), self.cell.width, self.gap.width),
            extent(self.rows(count), self.cell.height, self.gap.height),
        )
    }

    fn cell_bounds(
        &self,
        index: usize,
        grid: Bounds<Pixels>,
        right_to_left: bool,
    ) -> Bounds<Pixels> {
        let (row, column) = (index / self.columns, index % self.columns);
        let x = (self.cell.width + self.gap.width) * column as f32;
        let y = (self.cell.height + self.gap.height) * row as f32;
        let left = if right_to_left {
            grid.right() - x - self.cell.width
        } else {
            grid.left() + x
        };
        Bounds {
            origin: point(left, grid.top() + y),
            size: self.cell,
        }
    }

    /// The rows that intersect `view` vertically.
    fn rows_in(&self, count: usize, grid: Bounds<Pixels>, view: Bounds<Pixels>) -> Range<usize> {
        let rows = self.rows(count);
        let pitch = f32::from(self.cell.height + self.gap.height);
        if view.size.height <= px(0.0) || view.size.width <= px(0.0) {
            return 0..0;
        }
        if pitch <= 0.0 {
            return 0..rows;
        }
        let row = |y: Pixels| (f32::from(y - grid.top()) / pitch).max(0.0);
        let first = row(view.top()).floor() as usize;
        let last = row(view.bottom()).ceil() as usize;
        first.min(rows)..last.min(rows)
    }
}

/// The grid element; see the module documentation.
pub(crate) struct VirtualGrid {
    count: usize,
    cells: Cells,
    right_to_left: bool,
    pinned: Option<usize>,
    record: Option<BoundsRecorder>,
    build: CellBuilder,
}

impl VirtualGrid {
    fn new(
        count: usize,
        cells: Cells,
        build: impl Fn(usize, Option<Size<Pixels>>, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        Self {
            count,
            cells,
            right_to_left: false,
            pinned: None,
            record: None,
            build: Rc::new(build),
        }
    }

    /// `ItemsWrapGrid`: cells of the first item's size, wrapped at the available width
    /// or after `max_columns` (`MaximumRowsOrColumns`).
    pub(crate) fn wrap(
        count: usize,
        max_columns: Option<usize>,
        build: impl Fn(usize, Option<Size<Pixels>>, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        Self::new(count, Cells::FirstItem { max_columns }, build)
    }

    /// `UniformGridLayout`. `None` when the layout has no item height: its rows are then
    /// as tall as their content and cannot be placed without building every item.
    pub(crate) fn uniform(
        count: usize,
        layout: UniformGridLayout,
        build: impl Fn(usize, Option<Size<Pixels>>, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Option<Self> {
        (layout.min_item_height > 0.0).then(|| Self::new(count, Cells::Uniform(layout), build))
    }

    /// `FlowDirection="RightToLeft"`.
    pub(crate) fn right_to_left(mut self, right_to_left: bool) -> Self {
        self.right_to_left = right_to_left;
        self
    }

    /// Keeps item `index` built out of view: the item with keyboard focus or the tab
    /// stop has to stay in the element tree to receive keys.
    pub(crate) fn pinned(mut self, index: Option<usize>) -> Self {
        self.pinned = index.filter(|&index| index < self.count);
        self
    }

    /// Reports the bounds of every cell on each frame.
    pub(crate) fn record_bounds(
        mut self,
        record: impl Fn(usize, Bounds<Pixels>) + 'static,
    ) -> Self {
        self.record = Some(Rc::new(record));
        self
    }
}

impl Cells {
    fn arrange(self, first: Size<Pixels>, count: usize, width: Pixels) -> Arrangement {
        match self {
            Self::FirstItem { max_columns } => {
                // `max_columns` rows do not wrap: they overflow a narrower grid.
                let columns = max_columns.unwrap_or_else(|| {
                    let fits = f32::from(width) / f32::from(first.width).max(1.0);
                    // Layout rounding must not push the last cell of a full row down.
                    (fits + 0.001).floor() as usize
                });
                Arrangement {
                    columns: columns.clamp(1, count.max(1)),
                    cell: first,
                    gap: Size::default(),
                }
            }
            Self::Uniform(layout) => {
                // An unconstrained width fits every item on one line.
                let line = (layout.min_item_width + layout.min_column_spacing) * count as f32;
                let (columns, cell_width, cell_height) = layout.arrange(if width == px(f32::MAX) {
                    line
                } else {
                    f32::from(width)
                });
                Arrangement {
                    columns,
                    cell: size(px(cell_width), px(cell_height)),
                    gap: size(px(layout.min_column_spacing), px(layout.min_row_spacing)),
                }
            }
        }
    }
}

/// The first item, built and laid out to measure the cells.
pub(crate) struct Measured {
    first: Option<AnyElement>,
    cell: Size<Pixels>,
}

impl Element for VirtualGrid {
    type RequestLayoutState = Measured;
    type PrepaintState = Vec<AnyElement>;

    fn id(&self) -> Option<ElementId> {
        None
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
        let (cells, count) = (self.cells, self.count);
        let mut measured = Measured {
            first: None,
            cell: Size::default(),
        };
        if matches!(cells, Cells::FirstItem { .. }) && count > 0 {
            let mut first = (self.build)(0, None, window, cx);
            let space = size(AvailableSpace::MaxContent, AvailableSpace::MaxContent);
            measured.cell = first.layout_as_root(space, window, cx);
            measured.first = Some(first);
        }
        let first = measured.cell;
        let layout =
            window.request_measured_layout(Style::default(), move |known, available, _, _| {
                let width = known.width.unwrap_or(match available.width {
                    AvailableSpace::Definite(width) => width,
                    AvailableSpace::MinContent => px(0.0),
                    AvailableSpace::MaxContent => px(f32::MAX),
                });
                let content = cells.arrange(first, count, width).size(count);
                let width = known.width.unwrap_or(match available.width {
                    AvailableSpace::Definite(width) => width,
                    AvailableSpace::MinContent | AvailableSpace::MaxContent => content.width,
                });
                size(width, known.height.unwrap_or(content.height))
            });
        (layout, measured)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        measured: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let arrangement = self
            .cells
            .arrange(measured.cell, self.count, bounds.size.width);
        let cell_bounds = |index| arrangement.cell_bounds(index, bounds, self.right_to_left);
        if let Some(record) = &self.record {
            for index in 0..self.count {
                record(index, cell_bounds(index));
            }
        }
        let view = window.content_mask().bounds;
        let rows = arrangement.rows_in(self.count, bounds, view);
        let first = rows.start * arrangement.columns;
        let last = (rows.end * arrangement.columns).min(self.count);
        let mut elements = Vec::new();
        let mut place = |index: usize, window: &mut Window, cx: &mut App| {
            let cell = cell_bounds(index);
            let mut element = match measured.first.take_if(|_| index == 0) {
                Some(first) => first,
                None => {
                    let mut element = (self.build)(index, Some(arrangement.cell), window, cx);
                    let space = cell.size.map(AvailableSpace::Definite);
                    element.layout_as_root(space, window, cx);
                    element
                }
            };
            element.prepaint_at(cell.origin, window, cx);
            elements.push(element);
        };
        // Items keep their order, which is the Tab order.
        let pinned = self.pinned;
        if let Some(index) = pinned.filter(|&index| index < first) {
            place(index, window, cx);
        }
        for index in first..last {
            let cell = cell_bounds(index);
            let in_view = cell.right() > view.left() && cell.left() < view.right();
            if in_view || pinned == Some(index) {
                place(index, window, cx);
            }
        }
        if let Some(index) = pinned.filter(|&index| index >= last) {
            place(index, window, cx);
        }
        elements
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        elements: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        for element in elements {
            element.paint(window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds(x: f32, y: f32, w: f32, h: f32) -> Bounds<Pixels> {
        Bounds {
            origin: point(px(x), px(y)),
            size: size(px(w), px(h)),
        }
    }

    #[test]
    fn first_item_cells_wrap_at_the_width_or_the_maximum() {
        let first = size(px(100.0), px(50.0));
        let columns = |max_columns, count, width| {
            Cells::FirstItem { max_columns }
                .arrange(first, count, px(width))
                .columns
        };
        assert_eq!(columns(None, 10, 300.0), 3);
        assert_eq!(columns(None, 10, 299.999), 3);
        assert_eq!(columns(None, 10, 299.0), 2);
        assert_eq!(columns(None, 10, 10.0), 1);
        assert_eq!(columns(None, 2, 1000.0), 2);
        assert_eq!(columns(Some(4), 10, 10.0), 4);
    }

    #[test]
    fn only_rows_in_view_are_selected() {
        let grid = Arrangement {
            columns: 2,
            cell: size(px(100.0), px(50.0)),
            gap: size(px(0.0), px(10.0)),
        };
        // 20 items in 10 rows of 60 px, scrolled by 125 px in a 100 px viewport.
        let area = bounds(0.0, -125.0, 200.0, 590.0);
        assert_eq!(grid.size(20), size(px(200.0), px(590.0)));
        assert_eq!(grid.rows_in(20, area, bounds(0.0, 0.0, 200.0, 100.0)), 2..4);
        assert_eq!(
            grid.rows_in(20, area, bounds(0.0, 900.0, 200.0, 9.0)),
            10..10
        );
        assert_eq!(grid.rows_in(20, area, bounds(0.0, 0.0, 200.0, 0.0)), 0..0);
        assert_eq!(
            grid.cell_bounds(3, area, false),
            bounds(100.0, -65.0, 100.0, 50.0)
        );
        assert_eq!(
            grid.cell_bounds(2, area, true),
            bounds(100.0, -65.0, 100.0, 50.0)
        );
    }
}
