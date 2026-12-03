use gpui::{
    AnyElement, App, Hsla, IntoElement, ParentElement, Pixels, RenderOnce, StyleRefinement, Styled,
    Window, px,
};
use gpui_base::StyledExt as _;
use gpui_winui_foundation::{ColorSpec, CornerRadiusRole, LogicalEdges};

use crate::layout::{
    Orientation,
    grid::{ColumnDefinition, Grid, GridItem, RowDefinition},
};

/// WinUI CommunityToolkit [`UniformGrid`] arranging children into equal-sized rows and columns,
/// supporting optional explicit `rows`/`columns`, `first_column` offset, and inter-cell spacing.
#[derive(IntoElement)]
pub struct UniformGrid {
    style: StyleRefinement,
    rows: Option<usize>,
    columns: Option<usize>,
    first_column: usize,
    row_spacing: Pixels,
    column_spacing: Pixels,
    orientation: Orientation,
    background: Option<ColorSpec>,
    background_hsla: Option<Hsla>,
    border_brush: Option<ColorSpec>,
    border_brush_hsla: Option<Hsla>,
    border_thickness: Pixels,
    corner_radius: Option<Pixels>,
    corner_role: Option<CornerRadiusRole>,
    padding: Option<LogicalEdges>,
    children: Vec<AnyElement>,
}

impl UniformGrid {
    /// Creates a [`UniformGrid`] with automatic square-ish dimensions and `0 epx` spacing.
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            rows: None,
            columns: None,
            first_column: 0,
            row_spacing: px(0.0),
            column_spacing: px(0.0),
            orientation: Orientation::Horizontal,
            background: None,
            background_hsla: None,
            border_brush: None,
            border_brush_hsla: None,
            border_thickness: px(0.0),
            corner_radius: None,
            corner_role: None,
            padding: None,
            children: Vec::new(),
        }
    }

    /// Sets an explicit row count (`0` restores automatic calculation).
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = (rows > 0).then_some(rows);
        self
    }

    /// Sets an explicit column count (`0` restores automatic calculation).
    pub fn columns(mut self, columns: usize) -> Self {
        self.columns = (columns > 0).then_some(columns);
        self
    }

    /// Sets the number of leading empty cells skipped in the first row (defaults to `0`).
    pub fn first_column(mut self, first_column: usize) -> Self {
        self.first_column = first_column;
        self
    }

    /// Sets vertical spacing between adjacent rows.
    pub fn row_spacing(mut self, spacing: impl Into<Pixels>) -> Self {
        self.row_spacing = spacing.into().max(px(0.0));
        self
    }

    /// Sets horizontal spacing between adjacent columns.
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

    /// Sets the primary fill direction (`Horizontal` fills row-by-row; `Vertical` fills column-by-column).
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Sets uniform padding on all four sides.
    pub fn padding(mut self, padding: impl Into<Pixels>) -> Self {
        self.padding = Some(LogicalEdges::all(f32::from(padding.into()).max(0.0)));
        self
    }

    /// Sets direction-aware [`LogicalEdges`] padding.
    pub fn padding_edges(mut self, edges: LogicalEdges) -> Self {
        self.padding = Some(edges);
        self
    }

    /// Sets the semantic background [`ColorSpec`] or [`gpui_winui_foundation::ColorRole`].
    pub fn background(mut self, color: impl Into<ColorSpec>) -> Self {
        self.background = Some(color.into());
        self.background_hsla = None;
        self
    }

    /// Sets an explicit GPUI [`Hsla`] background fill.
    pub fn background_hsla(mut self, color: impl Into<Hsla>) -> Self {
        self.background_hsla = Some(color.into());
        self.background = None;
        self
    }

    /// Sets the semantic border brush [`ColorSpec`].
    pub fn border_brush(mut self, color: impl Into<ColorSpec>) -> Self {
        self.border_brush = Some(color.into());
        self.border_brush_hsla = None;
        self
    }

    /// Sets an explicit GPUI [`Hsla`] border brush color.
    pub fn border_brush_hsla(mut self, color: impl Into<Hsla>) -> Self {
        self.border_brush_hsla = Some(color.into());
        self.border_brush = None;
        self
    }

    /// Sets uniform border thickness in logical pixels.
    pub fn border_thickness(mut self, thickness: impl Into<Pixels>) -> Self {
        self.border_thickness = thickness.into().max(px(0.0));
        self
    }

    /// Sets the corner radius from a WinUI [`CornerRadiusRole`].
    pub fn corner_radius(mut self, role: CornerRadiusRole) -> Self {
        self.corner_role = Some(role);
        self.corner_radius = None;
        self
    }

    /// Sets an explicit uniform corner radius in logical pixels.
    pub fn corner_radius_px(mut self, radius: impl Into<Pixels>) -> Self {
        self.corner_radius = Some(radius.into().max(px(0.0)));
        self.corner_role = None;
        self
    }

    /// Resolves `(rows, columns)` from explicit constraints, child count, and `first_column`.
    pub fn resolve_dimensions(
        rows: Option<usize>,
        columns: Option<usize>,
        child_count: usize,
        first_column: usize,
    ) -> (usize, usize) {
        let effective = child_count.saturating_add(first_column).max(1);
        match (rows, columns) {
            (Some(r), Some(c)) => (r.max(1), c.max(1)),
            (None, Some(c)) => {
                let c = c.max(1);
                let r = effective.div_ceil(c).max(1);
                (r, c)
            }
            (Some(r), None) => {
                let r = r.max(1);
                let c = effective.div_ceil(r).max(1);
                (r, c)
            }
            (None, None) => {
                let c = (effective as f64).sqrt().ceil() as usize;
                let c = c.max(1);
                let r = effective.div_ceil(c).max(1);
                (r, c)
            }
        }
    }
}

impl Default for UniformGrid {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for UniformGrid {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for UniformGrid {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for UniformGrid {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let first_col = match self.columns {
            Some(c) if c > 0 => self.first_column.min(c - 1),
            _ => self.first_column,
        };
        let (rows, cols) =
            Self::resolve_dimensions(self.rows, self.columns, self.children.len(), first_col);
        let effective_first = first_col.min(cols.saturating_sub(1));

        let mut grid = Grid::new()
            .row_definitions((0..rows).map(|_| RowDefinition::star(1.0)))
            .column_definitions((0..cols).map(|_| ColumnDefinition::star(1.0)))
            .row_spacing(self.row_spacing)
            .column_spacing(self.column_spacing)
            .border_thickness(self.border_thickness);

        if let Some(bg) = self.background_hsla {
            grid = grid.background_hsla(bg);
        } else if let Some(bg) = self.background {
            grid = grid.background(bg);
        }
        if let Some(brush) = self.border_brush_hsla {
            grid = grid.border_brush_hsla(brush);
        } else if let Some(brush) = self.border_brush {
            grid = grid.border_brush(brush);
        }
        if let Some(radius) = self.corner_radius {
            grid = grid.corner_radius_px(radius);
        } else if let Some(role) = self.corner_role {
            grid = grid.corner_radius(role);
        }
        if let Some(edges) = self.padding {
            grid = grid.padding_edges(edges);
        }

        let max_slots = rows.saturating_mul(cols);
        for (i, child) in self.children.into_iter().enumerate() {
            let slot = i + effective_first;
            if slot >= max_slots {
                break;
            }
            let (r, c) = match self.orientation {
                Orientation::Horizontal => (slot / cols, slot % cols),
                Orientation::Vertical => (slot % rows, slot / rows),
            };
            grid = grid.item(GridItem::new(child).row(r).column(c));
        }

        grid.refine_style(&self.style)
    }
}
