//! `VariableSizedWrapGrid`.
//!
//! The XAML `VariableSizedWrapGrid`: children occupy `ColumnSpan` × `RowSpan` cells
//! of `ItemWidth` × `ItemHeight` and flow in columns (`Orientation="Vertical"`, the
//! default) or rows, wrapping after `MaximumRowsOrColumns`. Each child is centered
//! in its cells; a child without its own size fills them.

use gpui::{
    AnyElement, App, IntoElement, ParentElement, Refineable as _, RenderOnce, StyleRefinement,
    Styled, Window, div, px,
};

use super::stack_panel::Orientation;

/// A child of a [`VariableSizedWrapGrid`] with its spans.
pub struct WrapGridItem {
    row_span: usize,
    column_span: usize,
    element: AnyElement,
}

impl WrapGridItem {
    /// A one-cell item.
    pub fn new(element: impl IntoElement) -> Self {
        Self {
            row_span: 1,
            column_span: 1,
            element: element.into_any_element(),
        }
    }

    /// `VariableSizedWrapGrid.RowSpan`.
    pub fn row_span(mut self, span: usize) -> Self {
        self.row_span = span.max(1);
        self
    }

    /// `VariableSizedWrapGrid.ColumnSpan`.
    pub fn column_span(mut self, span: usize) -> Self {
        self.column_span = span.max(1);
        self
    }
}

/// A XAML `VariableSizedWrapGrid`: equal cells that wrap, with children spanning several.
#[derive(IntoElement)]
pub struct VariableSizedWrapGrid {
    style: StyleRefinement,
    orientation: Orientation,
    item_width: f32,
    item_height: f32,
    maximum: Option<usize>,
    items: Vec<WrapGridItem>,
}

impl VariableSizedWrapGrid {
    /// A grid of `item_width` × `item_height` cells.
    pub fn new(item_width: f32, item_height: f32) -> Self {
        Self {
            style: StyleRefinement::default(),
            orientation: Orientation::Vertical,
            item_width,
            item_height,
            maximum: None,
            items: Vec::new(),
        }
    }

    /// `Orientation`.
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// `MaximumRowsOrColumns`.
    pub fn maximum_rows_or_columns(mut self, maximum: usize) -> Self {
        self.maximum = Some(maximum.max(1));
        self
    }

    /// Adds a child with spans.
    pub fn item(mut self, item: WrapGridItem) -> Self {
        self.items.push(item);
        self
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
            .extend(elements.into_iter().map(|element| WrapGridItem {
                row_span: 1,
                column_span: 1,
                element,
            }));
    }
}

/// Places items of `(span along the flow, span across)` into lines of `limit` cells,
/// each at the first free position in flow order. Returns `(along, across)` origins.
pub(crate) fn place(spans: &[(usize, usize)], limit: usize) -> Vec<(usize, usize)> {
    let mut occupied: Vec<Vec<bool>> = Vec::new();
    let free =
        |occupied: &Vec<Vec<bool>>, line: usize, cell: usize, along: usize, across: usize| {
            (line..line + across).all(|l| {
                (cell..cell + along)
                    .all(|c| occupied.get(l).and_then(|row| row.get(c)) != Some(&true))
            })
        };
    let mut result = Vec::with_capacity(spans.len());
    for &(along, across) in spans {
        let along = along.min(limit);
        let mut line = 0;
        'search: loop {
            for cell in 0..=limit - along {
                if free(&occupied, line, cell, along, across) {
                    for l in line..line + across {
                        if occupied.len() <= l {
                            occupied.resize(l + 1, vec![false; limit]);
                        }
                        occupied[l][cell..cell + along].fill(true);
                    }
                    result.push((cell, line));
                    break 'search;
                }
            }
            line += 1;
        }
    }
    result
}

impl RenderOnce for VariableSizedWrapGrid {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let vertical = self.orientation == Orientation::Vertical;
        let limit = self.maximum.unwrap_or(usize::MAX / 2).min(1024);
        // Flow runs down a column (vertical) or across a row (horizontal).
        let spans: Vec<(usize, usize)> = self
            .items
            .iter()
            .map(|item| {
                if vertical {
                    (item.row_span, item.column_span)
                } else {
                    (item.column_span, item.row_span)
                }
            })
            .collect();
        let origins = place(&spans, limit);
        let (mut columns, mut rows) = (0, 0);
        let mut root = div().relative().flex_none();
        let mut children = Vec::new();
        for ((item, (along, across)), (a, b)) in self.items.into_iter().zip(spans).zip(origins) {
            let (column, row, column_span, row_span) = if vertical {
                (b, a, across, along)
            } else {
                (a, b, along, across)
            };
            columns = columns.max(column + column_span);
            rows = rows.max(row + row_span);
            children.push(
                div()
                    .absolute()
                    .left(px(column as f32 * self.item_width))
                    .top(px(row as f32 * self.item_height))
                    .w(px(column_span as f32 * self.item_width))
                    .h(px(row_span as f32 * self.item_height))
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .child(item.element),
            );
        }
        root = root
            .w(px(columns as f32 * self.item_width))
            .h(px(rows as f32 * self.item_height));
        root.style().refine(&self.style);
        root.children(children)
    }
}

#[cfg(test)]
mod tests {
    use super::place;

    #[test]
    fn gallery_items_fill_columns() {
        // Red 1×1, Blue 2 rows, Green 2 columns, Yellow 2×2; three rows per column.
        let spans = [(1, 1), (2, 1), (1, 2), (2, 2)];
        assert_eq!(place(&spans, 3), vec![(0, 0), (1, 0), (0, 1), (1, 1)]);
    }
}
