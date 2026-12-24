//! Layouts for `ItemsRepeater`, `ItemsView`, and `LayoutPanel`: `StackLayout`,
//! `UniformGridLayout`, `LinedFlowLayout`, and application layouts
//! ([`NonVirtualizingLayout`]).
//!
//! Ports of `controls/dev/Repeater/StackLayout.cpp`, `UniformGridLayout.cpp`, and
//! `controls/dev/LinedFlowLayout` (microsoft-ui-xaml `winui3/release/2.5.4-experimental`).
//! XAML measures each item before arranging it; GPUI lays out with flexbox, so the
//! layouts here compute item sizes from their properties and the available width of
//! the last frame. `UniformGridLayout` needs its item size (`MinItemWidth` and
//! `MinItemHeight`, which XAML otherwise takes from the first item), and
//! `LinedFlowLayout` needs item aspect ratios (`ItemsInfoRequested`).

use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, Div, ElementId, Entity, IntoElement, ParentElement, Pixels, Styled,
    Window, canvas, div, px,
};

pub use crate::common::Orientation;

/// `StackLayout`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StackLayout {
    /// `Orientation`.
    pub orientation: Orientation,
    /// `Spacing` between items.
    pub spacing: f32,
}

/// `UniformGridLayoutItemsStretch`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ItemsStretch {
    /// Items keep their size.
    #[default]
    None,
    /// Items grow to fill the line.
    Fill,
    /// Items grow to fill the line and keep their aspect ratio.
    Uniform,
}

/// `UniformGridLayout`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UniformGridLayout {
    /// `MinItemWidth`.
    pub min_item_width: f32,
    /// `MinItemHeight`.
    pub min_item_height: f32,
    /// `MinColumnSpacing`.
    pub min_column_spacing: f32,
    /// `MinRowSpacing`.
    pub min_row_spacing: f32,
    /// `MaximumRowsOrColumns` (`None` is unlimited).
    pub maximum_rows_or_columns: Option<usize>,
    /// `ItemsStretch`.
    pub items_stretch: ItemsStretch,
}

impl Default for UniformGridLayout {
    fn default() -> Self {
        Self {
            min_item_width: 0.0,
            min_item_height: 0.0,
            min_column_spacing: 0.0,
            min_row_spacing: 0.0,
            maximum_rows_or_columns: None,
            items_stretch: ItemsStretch::None,
        }
    }
}

impl UniformGridLayout {
    /// The column count and item size for `width` of available space.
    pub fn arrange(&self, width: f32) -> (usize, f32, f32) {
        let item = self.min_item_width.max(1.0);
        let spacing = self.min_column_spacing;
        let mut columns = (((width + spacing) / (item + spacing)).floor() as usize).max(1);
        if let Some(max) = self.maximum_rows_or_columns {
            columns = columns.min(max.max(1));
        }
        let fill = ((width - spacing * (columns - 1) as f32) / columns as f32).max(item);
        let (w, h) = match self.items_stretch {
            ItemsStretch::None => (item, self.min_item_height),
            ItemsStretch::Fill => (fill, self.min_item_height),
            ItemsStretch::Uniform => (fill, self.min_item_height * fill / item),
        };
        (columns, w, h)
    }
}

/// `LinedFlowLayoutItemsStretch`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LinedFlowItemsStretch {
    /// Items keep their width; lines are left aligned.
    #[default]
    None,
    /// Items widen to fill each line.
    Fill,
}

/// `LinedFlowLayout`: items flow into lines of equal height, sized by their aspect
/// ratio.
#[derive(Clone)]
pub struct LinedFlowLayout {
    /// `LineHeight`.
    pub line_height: f32,
    /// `LineSpacing`.
    pub line_spacing: f32,
    /// `MinItemSpacing`.
    pub min_item_spacing: f32,
    /// `ItemsStretch`.
    pub items_stretch: LinedFlowItemsStretch,
    /// The desired aspect ratio (width / height) of each item
    /// (`LinedFlowLayoutItemsInfoRequestedEventArgs.SetDesiredAspectRatios`).
    pub aspect_ratio: Rc<dyn Fn(usize) -> f32>,
}

impl LinedFlowLayout {
    /// A layout with `line_height` and item aspect ratios from `aspect_ratio`.
    pub fn new(line_height: f32, aspect_ratio: impl Fn(usize) -> f32 + 'static) -> Self {
        Self {
            line_height,
            line_spacing: 0.0,
            min_item_spacing: 0.0,
            items_stretch: LinedFlowItemsStretch::None,
            aspect_ratio: Rc::new(aspect_ratio),
        }
    }

    /// Breaks `count` items into lines for `width`: each line lists its items and
    /// their widths.
    pub fn lines(&self, count: usize, width: f32) -> Vec<Vec<(usize, f32)>> {
        let mut lines: Vec<Vec<(usize, f32)>> = Vec::new();
        let mut line: Vec<(usize, f32)> = Vec::new();
        let mut used = 0.0;
        for index in 0..count {
            let w = ((self.aspect_ratio)(index) * self.line_height).max(1.0);
            let needed = if line.is_empty() {
                w
            } else {
                used + self.min_item_spacing + w
            };
            if !line.is_empty() && needed > width {
                lines.push(std::mem::take(&mut line));
                used = w;
            } else {
                used = needed;
            }
            line.push((index, w));
        }
        if !line.is_empty() {
            lines.push(line);
        }
        if self.items_stretch == LinedFlowItemsStretch::Fill {
            let last = lines.len().saturating_sub(1);
            for (number, line) in lines.iter_mut().enumerate() {
                let spacing = self.min_item_spacing * line.len().saturating_sub(1) as f32;
                let natural: f32 = line.iter().map(|(_, w)| w).sum();
                let scale = (width - spacing) / natural;
                // The last line is not stretched beyond the scale of the others.
                if number < last || scale < 1.0 {
                    for (_, w) in line.iter_mut() {
                        *w *= scale;
                    }
                }
            }
        }
        lines
    }
}

/// A `NonVirtualizingLayout` subclass written by the application: it arranges
/// every child, in order, for the available width (`MeasureOverride` and
/// `ArrangeOverride`).
pub trait NonVirtualizingLayout {
    /// Arranges `children` for `width` of available space (zero before the first
    /// frame).
    fn arrange(&self, children: Vec<AnyElement>, width: Pixels) -> AnyElement;
}

/// A layout for `ItemsRepeater`, `ItemsView`, and `LayoutPanel`.
#[derive(Clone)]
pub enum Layout {
    /// `StackLayout`.
    Stack(StackLayout),
    /// `UniformGridLayout`.
    UniformGrid(UniformGridLayout),
    /// `LinedFlowLayout`.
    LinedFlow(LinedFlowLayout),
    /// An application layout.
    Custom(Rc<dyn NonVirtualizingLayout>),
}

impl Default for Layout {
    fn default() -> Self {
        Self::Stack(StackLayout::default())
    }
}

impl Layout {
    /// Arranges `items` (one element per item, in order) for the available `width`.
    /// Items placed in a fixed slot are wrapped in a sized box.
    pub fn arrange(&self, items: Vec<AnyElement>, width: Option<Pixels>) -> Div {
        let width = width.map(f32::from).unwrap_or(0.0);
        match self {
            Self::Custom(layout) => div().w_full().child(layout.arrange(items, px(width))),
            Self::Stack(stack) => {
                let panel = div().flex().gap(px(stack.spacing));
                match stack.orientation {
                    Orientation::Vertical => panel.flex_col().w_full(),
                    Orientation::Horizontal => panel.flex_row(),
                }
                .children(items)
            }
            Self::UniformGrid(grid) => {
                let (columns, w, h) = grid.arrange(width);
                let mut rows = Vec::new();
                let mut items = items.into_iter().peekable();
                while items.peek().is_some() {
                    let row = div()
                        .flex()
                        .flex_row()
                        .gap(px(grid.min_column_spacing))
                        .children(items.by_ref().take(columns).map(|item| {
                            div()
                                .flex_none()
                                .overflow_hidden()
                                .w(px(w))
                                .when_some_height(h)
                                .child(item)
                                .into_any_element()
                        }));
                    rows.push(row);
                }
                div()
                    .flex()
                    .flex_col()
                    .gap(px(grid.min_row_spacing))
                    .children(rows)
            }
            Self::LinedFlow(flow) => {
                let mut items: Vec<Option<AnyElement>> = items.into_iter().map(Some).collect();
                let lines = flow.lines(items.len(), width.max(1.0));
                div()
                    .flex()
                    .flex_col()
                    .w_full()
                    .gap(px(flow.line_spacing))
                    .children(lines.into_iter().map(|line| {
                        div()
                            .flex()
                            .flex_row()
                            .gap(px(flow.min_item_spacing))
                            .children(line.into_iter().filter_map(|(index, w)| {
                                let item = items[index].take()?;
                                Some(
                                    div()
                                        .flex_none()
                                        .overflow_hidden()
                                        .w(px(w))
                                        .h(px(flow.line_height))
                                        .child(item),
                                )
                            }))
                    }))
            }
        }
    }
}

/// The width an element had in the last frame, for layouts that need it
/// (`UniformGridLayout`, `LinedFlowLayout`, `ItemsWrapGrid`).
pub(crate) fn measured_width(
    id: impl Into<ElementId>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<Option<Pixels>> {
    window.use_keyed_state(id, cx, |_, _| None)
}

/// An absolutely positioned probe that records its parent's width into `state`
/// and re-renders when it changes.
pub(crate) fn width_probe(state: Entity<Option<Pixels>>) -> impl IntoElement {
    canvas(
        move |bounds: Bounds<Pixels>, window, cx| {
            if *state.read(cx) != Some(bounds.size.width) {
                state.update(cx, |width, _| *width = Some(bounds.size.width));
                super::notify_after_draw(&state, window, cx);
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0()
    .size_full()
}

trait SizedSlot {
    fn when_some_height(self, height: f32) -> Self;
}

impl SizedSlot for Div {
    fn when_some_height(self, height: f32) -> Self {
        if height > 0.0 {
            self.h(px(height))
        } else {
            self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uniform_grid_limits_columns() {
        let grid = UniformGridLayout {
            min_item_width: 150.0,
            min_item_height: 100.0,
            min_column_spacing: 5.0,
            min_row_spacing: 5.0,
            maximum_rows_or_columns: Some(3),
            items_stretch: ItemsStretch::None,
        };
        assert_eq!(grid.arrange(1000.0), (3, 150.0, 100.0));
        assert_eq!(grid.arrange(310.0).0, 2);
        assert_eq!(grid.arrange(10.0).0, 1);
    }

    #[test]
    fn lined_flow_breaks_and_fills_lines() {
        let mut flow = LinedFlowLayout::new(100.0, |_| 1.5);
        flow.min_item_spacing = 10.0;
        let lines = flow.lines(5, 330.0);
        assert_eq!(
            lines.iter().map(Vec::len).collect::<Vec<_>>(),
            vec![2, 2, 1]
        );
        flow.items_stretch = LinedFlowItemsStretch::Fill;
        let lines = flow.lines(5, 330.0);
        assert!((lines[0][0].1 - 160.0).abs() < 0.01);
        assert_eq!(lines[2][0].1, 150.0);
    }
}
