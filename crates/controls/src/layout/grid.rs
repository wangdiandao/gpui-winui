//! `Grid`.
//!
//! XAML's `Grid` panel (`dxaml/xcp/core/core/elements/Grid.cpp` behavior): rows and
//! columns sized in pixels, automatically (to content), or proportionally (`*`),
//! with `RowSpacing`/`ColumnSpacing`, and children placed by `Grid.Row`,
//! `Grid.Column`, `Grid.RowSpan`, and `Grid.ColumnSpan`.
//!
//! GPUI's CSS grid only offers equal tracks, so the panel measures its children
//! itself: each child is measured as a layout root, track sizes are resolved as XAML
//! does (pixel, then auto, then star), and each child is arranged in its cell.

use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, ParentElement, Pixels, Refineable as _, Size, Style,
    StyleRefinement, Styled, Window, point, px, size,
};
use gpui_winui_core::paint::{BackgroundSizing, paint_background};
use gpui_winui_theme::{Brush, CornerRadius, Thickness};

use super::alignment::{HorizontalAlignment, VerticalAlignment, align};

/// `GridLength`: the size of a row or column definition.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GridLength {
    /// A fixed size in pixels.
    Pixel(f32),
    /// Sized to the largest child in the track.
    Auto,
    /// A weighted share of the remaining space (`1*` is `Star(1.0)`).
    Star(f32),
}

impl GridLength {
    /// Parses a XAML definition list such as `"50, Auto, 2*"`.
    pub fn parse_list(text: &str) -> Vec<Self> {
        text.split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| {
                if s.eq_ignore_ascii_case("auto") {
                    Self::Auto
                } else if let Some(weight) = s.strip_suffix('*') {
                    Self::Star(if weight.is_empty() {
                        1.0
                    } else {
                        weight.parse().unwrap_or(1.0)
                    })
                } else {
                    Self::Pixel(s.parse().unwrap_or(0.0))
                }
            })
            .collect()
    }
}

/// A child of a [`Grid`] with its attached properties.
pub struct GridItem {
    row: usize,
    column: usize,
    row_span: usize,
    column_span: usize,
    horizontal: HorizontalAlignment,
    vertical: VerticalAlignment,
    element: AnyElement,
}

impl GridItem {
    /// Places `element` in row 0, column 0, stretched in both directions.
    pub fn new(element: impl IntoElement) -> Self {
        Self {
            row: 0,
            column: 0,
            row_span: 1,
            column_span: 1,
            horizontal: HorizontalAlignment::Stretch,
            vertical: VerticalAlignment::Stretch,
            element: element.into_any_element(),
        }
    }

    /// `Grid.Row`.
    pub fn row(mut self, row: usize) -> Self {
        self.row = row;
        self
    }

    /// `Grid.Column`.
    pub fn column(mut self, column: usize) -> Self {
        self.column = column;
        self
    }

    /// `Grid.RowSpan`.
    pub fn row_span(mut self, span: usize) -> Self {
        self.row_span = span.max(1);
        self
    }

    /// `Grid.ColumnSpan`.
    pub fn column_span(mut self, span: usize) -> Self {
        self.column_span = span.max(1);
        self
    }

    /// `HorizontalAlignment` of the child in its cell.
    pub fn horizontal_alignment(mut self, alignment: HorizontalAlignment) -> Self {
        self.horizontal = alignment;
        self
    }

    /// `VerticalAlignment` of the child in its cell.
    pub fn vertical_alignment(mut self, alignment: VerticalAlignment) -> Self {
        self.vertical = alignment;
        self
    }
}

impl<E: IntoElement> From<E> for GridItem {
    fn from(element: E) -> Self {
        Self::new(element)
    }
}

/// A XAML `Grid` panel.
pub struct Grid {
    id: ElementId,
    style: StyleRefinement,
    columns: Vec<GridLength>,
    rows: Vec<GridLength>,
    column_spacing: f32,
    row_spacing: f32,
    background: Option<Brush>,
    corner_radius: CornerRadius,
    padding: Thickness,
    items: Vec<GridItem>,
}

impl Grid {
    /// An empty grid with one star row and column.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            columns: Vec::new(),
            rows: Vec::new(),
            column_spacing: 0.0,
            row_spacing: 0.0,
            background: None,
            corner_radius: CornerRadius::default(),
            padding: Thickness::default(),
            items: Vec::new(),
        }
    }

    /// `ColumnDefinitions`.
    pub fn columns(mut self, columns: impl IntoIterator<Item = GridLength>) -> Self {
        self.columns = columns.into_iter().collect();
        self
    }

    /// `RowDefinitions`.
    pub fn rows(mut self, rows: impl IntoIterator<Item = GridLength>) -> Self {
        self.rows = rows.into_iter().collect();
        self
    }

    /// `ColumnSpacing`.
    pub fn column_spacing(mut self, spacing: f32) -> Self {
        self.column_spacing = spacing;
        self
    }

    /// `RowSpacing`.
    pub fn row_spacing(mut self, spacing: f32) -> Self {
        self.row_spacing = spacing;
        self
    }

    /// `Background`.
    pub fn background(mut self, brush: Brush) -> Self {
        self.background = Some(brush);
        self
    }

    /// `CornerRadius` (clips the background).
    pub fn corner_radius(mut self, radius: CornerRadius) -> Self {
        self.corner_radius = radius;
        self
    }

    /// `Padding`.
    pub fn padding(mut self, padding: Thickness) -> Self {
        self.padding = padding;
        self
    }

    /// Adds a child with its placement.
    pub fn item(mut self, item: impl Into<GridItem>) -> Self {
        self.items.push(item.into());
        self
    }

    /// Adds children.
    pub fn items(mut self, items: impl IntoIterator<Item = GridItem>) -> Self {
        self.items.extend(items);
        self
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

impl IntoElement for Grid {
    type Element = GridElement;

    fn into_element(self) -> Self::Element {
        let items = self
            .items
            .into_iter()
            .map(|item| {
                let cell = align(item.horizontal, item.vertical, item.element);
                Placed {
                    row: item.row,
                    column: item.column,
                    row_span: item.row_span,
                    column_span: item.column_span,
                    element: cell,
                }
            })
            .collect();
        GridElement {
            id: self.id,
            style: self.style,
            columns: self.columns,
            rows: self.rows,
            column_spacing: self.column_spacing,
            row_spacing: self.row_spacing,
            background: self.background,
            corner_radius: self.corner_radius,
            padding: self.padding,
            items,
        }
    }
}

struct Placed {
    row: usize,
    column: usize,
    row_span: usize,
    column_span: usize,
    element: AnyElement,
}

/// The element a [`Grid`] lays out as.
pub struct GridElement {
    id: ElementId,
    style: StyleRefinement,
    columns: Vec<GridLength>,
    rows: Vec<GridLength>,
    column_spacing: f32,
    row_spacing: f32,
    background: Option<Brush>,
    corner_radius: CornerRadius,
    padding: Thickness,
    items: Vec<Placed>,
}

#[derive(Default, Clone, Copy)]
struct GridState {
    desired: Option<Size<Pixels>>,
}

/// Resolves track sizes. `content[i]` is the largest single-span child in track `i`;
/// `available` is the space for the tracks, if known.
pub(crate) fn resolve_tracks(
    definitions: &[GridLength],
    content: &[f32],
    spacing: f32,
    available: Option<f32>,
) -> Vec<f32> {
    let gaps = spacing * definitions.len().saturating_sub(1) as f32;
    let mut sizes: Vec<f32> = definitions
        .iter()
        .zip(content)
        .map(|(definition, content)| match definition {
            GridLength::Pixel(size) => *size,
            GridLength::Auto => *content,
            GridLength::Star(_) => 0.0,
        })
        .collect();
    let weight: f32 = definitions
        .iter()
        .map(|d| match d {
            GridLength::Star(w) => *w,
            _ => 0.0,
        })
        .sum();
    if weight > 0.0 {
        let fixed: f32 = sizes.iter().sum::<f32>() + gaps;
        match available {
            Some(available) => {
                let remaining = (available - fixed).max(0.0);
                for (size, definition) in sizes.iter_mut().zip(definitions) {
                    if let GridLength::Star(w) = definition {
                        *size = remaining * w / weight;
                    }
                }
            }
            None => {
                // Measured with infinite space, star tracks size to content, keeping
                // their proportions.
                let unit = definitions
                    .iter()
                    .zip(content)
                    .filter_map(|(d, c)| match d {
                        GridLength::Star(w) if *w > 0.0 => Some(c / w),
                        _ => None,
                    })
                    .fold(0.0, f32::max);
                for (size, definition) in sizes.iter_mut().zip(definitions) {
                    if let GridLength::Star(w) = definition {
                        *size = unit * w;
                    }
                }
            }
        }
    }
    sizes
}

fn offsets(sizes: &[f32], spacing: f32) -> Vec<f32> {
    let mut offset = 0.0;
    sizes
        .iter()
        .map(|size| {
            let start = offset;
            offset += size + spacing;
            start
        })
        .collect()
}

fn span(sizes: &[f32], start: usize, span: usize, spacing: f32) -> f32 {
    let end = (start + span).min(sizes.len());
    let tracks = &sizes[start.min(end)..end];
    tracks.iter().sum::<f32>() + spacing * tracks.len().saturating_sub(1) as f32
}

impl GridElement {
    fn definitions(&self) -> (Vec<GridLength>, Vec<GridLength>) {
        let or_star = |d: &Vec<GridLength>| {
            if d.is_empty() {
                vec![GridLength::Star(1.0)]
            } else {
                d.clone()
            }
        };
        (or_star(&self.columns), or_star(&self.rows))
    }
}

impl Element for GridElement {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        global_id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let desired = window.with_element_state(
            global_id.expect("Grid has an id"),
            |state: Option<GridState>, _| {
                let state = state.unwrap_or_default();
                (state.desired, state)
            },
        );
        let mut style = Style::default();
        style.refine(&self.style);
        if let Some(desired) = desired {
            // An auto-sized grid takes its measured size (from the previous frame).
            if style.size.width == gpui::Length::Auto {
                style.min_size.width = desired.width.into();
            }
            if style.size.height == gpui::Length::Auto {
                style.min_size.height = desired.height.into();
            }
        }
        (window.request_layout(style, None, cx), ())
    }

    fn prepaint(
        &mut self,
        global_id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let (columns, rows) = self.definitions();
        let padding = self.padding;
        let inner_width = f32::from(bounds.size.width) - padding.left - padding.right;
        let inner_height = f32::from(bounds.size.height) - padding.top - padding.bottom;

        // Measure: children in fixed tracks get that space; others get infinite space.
        let mut column_content = vec![0.0f32; columns.len()];
        let mut row_content = vec![0.0f32; rows.len()];
        let fixed = |definitions: &[GridLength], start: usize, count: usize, spacing: f32| {
            let tracks = &definitions[start..start + count];
            tracks
                .iter()
                .all(|d| matches!(d, GridLength::Pixel(_)))
                .then(|| {
                    tracks
                        .iter()
                        .map(|d| match d {
                            GridLength::Pixel(p) => *p,
                            _ => 0.0,
                        })
                        .sum::<f32>()
                        + spacing * (count - 1) as f32
                })
        };
        let mut placements = Vec::with_capacity(self.items.len());
        for item in &mut self.items {
            let (column, row, column_span, row_span) = {
                let c = item.column.min(columns.len() - 1);
                let r = item.row.min(rows.len() - 1);
                (
                    c,
                    r,
                    item.column_span.min(columns.len() - c),
                    item.row_span.min(rows.len() - r),
                )
            };
            let available = size(
                fixed(&columns, column, column_span, self.column_spacing)
                    .map_or(AvailableSpace::MaxContent, |w| {
                        AvailableSpace::Definite(px(w))
                    }),
                fixed(&rows, row, row_span, self.row_spacing)
                    .map_or(AvailableSpace::MaxContent, |h| {
                        AvailableSpace::Definite(px(h))
                    }),
            );
            let measured = item.element.layout_as_root(available, window, cx);
            if column_span == 1 {
                column_content[column] = column_content[column].max(f32::from(measured.width));
            }
            if row_span == 1 {
                row_content[row] = row_content[row].max(f32::from(measured.height));
            }
            placements.push((column, row, column_span, row_span));
        }
        let explicit_width = self.style.size.width.is_some();
        let explicit_height = self.style.size.height.is_some();
        let desired_columns = resolve_tracks(&columns, &column_content, self.column_spacing, None);
        let desired_rows = resolve_tracks(&rows, &row_content, self.row_spacing, None);
        let desired = size(
            px(
                span(&desired_columns, 0, columns.len(), self.column_spacing)
                    + padding.left
                    + padding.right,
            ),
            px(span(&desired_rows, 0, rows.len(), self.row_spacing) + padding.top + padding.bottom),
        );
        let column_sizes = resolve_tracks(
            &columns,
            &column_content,
            self.column_spacing,
            Some(inner_width.max(0.0)),
        );
        let row_sizes = resolve_tracks(
            &rows,
            &row_content,
            self.row_spacing,
            Some(inner_height.max(0.0)),
        );
        let changed = window.with_element_state(
            global_id.expect("Grid has an id"),
            |state: Option<GridState>, _| {
                let mut state = state.unwrap_or_default();
                let next = Some(desired);
                let changed = state.desired != next
                    && ((!explicit_width && desired.width > bounds.size.width)
                        || (!explicit_height && desired.height > bounds.size.height)
                        || state.desired.is_none());
                state.desired = next;
                (changed, state)
            },
        );
        if changed {
            window.request_animation_frame();
        }

        let column_offsets = offsets(&column_sizes, self.column_spacing);
        let row_offsets = offsets(&row_sizes, self.row_spacing);
        for (item, (column, row, column_span, row_span)) in self.items.iter_mut().zip(placements) {
            let cell = size(
                px(span(
                    &column_sizes,
                    column,
                    column_span,
                    self.column_spacing,
                )),
                px(span(&row_sizes, row, row_span, self.row_spacing)),
            );
            item.element.layout_as_root(
                size(
                    AvailableSpace::Definite(cell.width),
                    AvailableSpace::Definite(cell.height),
                ),
                window,
                cx,
            );
            let origin = point(
                bounds.origin.x + px(padding.left + column_offsets[column]),
                bounds.origin.y + px(padding.top + row_offsets[row]),
            );
            item.element.prepaint_at(origin, window, cx);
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
        if let Some(background) = &self.background {
            paint_background(
                bounds,
                background,
                BackgroundSizing::OuterBorderEdge,
                Thickness::default(),
                self.corner_radius,
                window,
            );
        }
        for item in &mut self.items {
            item.element.paint(window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_resolve_pixel_auto_and_star() {
        let defs = GridLength::parse_list("50, Auto, *, 2*");
        assert_eq!(
            defs,
            vec![
                GridLength::Pixel(50.0),
                GridLength::Auto,
                GridLength::Star(1.0),
                GridLength::Star(2.0)
            ]
        );
        let sizes = resolve_tracks(&defs, &[0.0, 30.0, 0.0, 0.0], 10.0, Some(230.0));
        assert_eq!(sizes, vec![50.0, 30.0, 40.0, 80.0]);
        let desired = resolve_tracks(&defs, &[0.0, 30.0, 20.0, 10.0], 0.0, None);
        assert_eq!(desired, vec![50.0, 30.0, 20.0, 40.0]);
    }
}
