//! `Canvas`.
//!
//! The XAML `Canvas`: children are positioned by `Canvas.Left` and `Canvas.Top` at
//! their desired size (measured with infinite space) and stacked by `Canvas.ZIndex` (ties keep document order).
//! A canvas does not size to its children and does not clip them.

use gpui::{
    AnyElement, App, IntoElement, ParentElement, Refineable as _, RenderOnce, StyleRefinement,
    Styled, Window, div, px,
};
use gpui_winui_core::paint::{BackgroundSizing, Chrome};
use gpui_winui_theme::{Brush, Color, CornerRadius, Thickness};

use crate::common::presenter::chrome_layer;

/// A child of a [`Canvas`] with its attached properties.
pub struct CanvasItem {
    left: f32,
    top: f32,
    z_index: i32,
    element: AnyElement,
}

impl CanvasItem {
    /// Places `element` at `(left, top)`.
    pub fn new(left: f32, top: f32, element: impl IntoElement) -> Self {
        Self {
            left,
            top,
            z_index: 0,
            element: element.into_any_element(),
        }
    }

    /// `Canvas.ZIndex`.
    pub fn z_index(mut self, z_index: i32) -> Self {
        self.z_index = z_index;
        self
    }
}

/// A XAML `Canvas`: children at explicit offsets.
#[derive(IntoElement)]
pub struct Canvas {
    style: StyleRefinement,
    background: Option<Brush>,
    items: Vec<CanvasItem>,
}

impl Default for Canvas {
    fn default() -> Self {
        Self::new()
    }
}

impl Canvas {
    /// An empty canvas.
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            background: None,
            items: Vec::new(),
        }
    }

    /// `Background`.
    pub fn background(mut self, brush: Brush) -> Self {
        self.background = Some(brush);
        self
    }

    /// Adds a positioned child.
    pub fn item(mut self, item: CanvasItem) -> Self {
        self.items.push(item);
        self
    }
}

impl Styled for Canvas {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Canvas {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.items
            .extend(elements.into_iter().map(|element| CanvasItem {
                left: 0.0,
                top: 0.0,
                z_index: 0,
                element,
            }));
    }
}

impl RenderOnce for Canvas {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut root = div().relative().flex_none();
        if let Some(background) = self.background {
            root = root.child(chrome_layer(Chrome {
                background,
                background_sizing: BackgroundSizing::OuterBorderEdge,
                border_brush: Brush::Solid(Color::TRANSPARENT),
                border_thickness: Thickness::default(),
                corner_radius: CornerRadius::default(),
            }));
        }
        root.style().refine(&self.style);
        let mut items = self.items;
        // A stable sort: equal z-indexes keep document order.
        items.sort_by_key(|item| item.z_index);
        root.children(items.into_iter().map(|item| {
            div()
                .absolute()
                .left(px(item.left))
                .top(px(item.top))
                // Children are measured with infinite space: text does not wrap.
                .whitespace_nowrap()
                .child(item.element)
        }))
    }
}
