//! `Border`.
//!
//! The XAML `Border` element: a background, a border, a corner radius, and padding
//! around its content. Painting matches `gpui_winui_core::paint::Chrome`.

use gpui::{
    AnyElement, App, IntoElement, ParentElement, Refineable as _, RenderOnce, StyleRefinement,
    Styled, Window, div, px,
};
use gpui_winui_core::paint::{BackgroundSizing, Chrome};
use gpui_winui_theme::{Brush, Color, CornerRadius, Thickness};

use crate::common::presenter::chrome_layer;

/// A XAML `Border`: a background, border, and rounded corners around one child.
#[derive(IntoElement)]
pub struct Border {
    style: StyleRefinement,
    chrome: Chrome,
    padding: Thickness,
    children: Vec<AnyElement>,
}

impl Default for Border {
    fn default() -> Self {
        Self::new()
    }
}

impl Border {
    /// A border with no background, brush, or thickness.
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            chrome: Chrome {
                background: Brush::Solid(Color::TRANSPARENT),
                background_sizing: BackgroundSizing::InnerBorderEdge,
                border_brush: Brush::Solid(Color::TRANSPARENT),
                border_thickness: Thickness::default(),
                corner_radius: CornerRadius::default(),
            },
            padding: Thickness::default(),
            children: Vec::new(),
        }
    }

    /// `Background`.
    pub fn background(mut self, brush: Brush) -> Self {
        self.chrome.background = brush;
        self
    }

    /// `BackgroundSizing`.
    pub fn background_sizing(mut self, sizing: BackgroundSizing) -> Self {
        self.chrome.background_sizing = sizing;
        self
    }

    /// `BorderBrush`.
    pub fn border_brush(mut self, brush: Brush) -> Self {
        self.chrome.border_brush = brush;
        self
    }

    /// `BorderThickness`.
    pub fn border_thickness(mut self, thickness: Thickness) -> Self {
        self.chrome.border_thickness = thickness;
        self
    }

    /// `CornerRadius`.
    pub fn corner_radius(mut self, radius: CornerRadius) -> Self {
        self.chrome.corner_radius = radius;
        self
    }

    /// `Padding`.
    pub fn padding(mut self, padding: Thickness) -> Self {
        self.padding = padding;
        self
    }
}

impl Styled for Border {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Border {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Border {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let border = self.chrome.border_thickness;
        let padding = self.padding;
        let mut root = div()
            .relative()
            .flex()
            .flex_col()
            .pl(px(border.left + padding.left))
            .pt(px(border.top + padding.top))
            .pr(px(border.right + padding.right))
            .pb(px(border.bottom + padding.bottom))
            .child(chrome_layer(self.chrome));
        root.style().refine(&self.style);
        root.children(self.children)
    }
}
