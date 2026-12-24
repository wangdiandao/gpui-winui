//! `StackPanel`.
//!
//! The XAML `StackPanel`: children stacked vertically or horizontally with
//! `Spacing`. In a vertical panel children stretch to its width; in a horizontal
//! one, to its height.

use gpui::{
    AnyElement, App, IntoElement, ParentElement, Refineable as _, RenderOnce, StyleRefinement,
    Styled, Window, div, px,
};
use gpui_winui_core::paint::{BackgroundSizing, Chrome};
use gpui_winui_theme::{Brush, Color, CornerRadius, Thickness};

use crate::common::presenter::chrome_layer;

pub use crate::common::Orientation;

/// A XAML `StackPanel`: children in one row or column.
#[derive(IntoElement)]
pub struct StackPanel {
    style: StyleRefinement,
    orientation: Orientation,
    spacing: f32,
    background: Option<Brush>,
    padding: Thickness,
    children: Vec<AnyElement>,
}

impl Default for StackPanel {
    fn default() -> Self {
        Self::new()
    }
}

impl StackPanel {
    /// A vertical panel without spacing.
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            orientation: Orientation::Vertical,
            spacing: 0.0,
            background: None,
            padding: Thickness::default(),
            children: Vec::new(),
        }
    }

    /// `Orientation`.
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Shorthand for `orientation(Orientation::Horizontal)`.
    pub fn horizontal(self) -> Self {
        self.orientation(Orientation::Horizontal)
    }

    /// `Spacing`.
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing;
        self
    }

    /// `Background`.
    pub fn background(mut self, brush: Brush) -> Self {
        self.background = Some(brush);
        self
    }

    /// `Padding`.
    pub fn padding(mut self, padding: Thickness) -> Self {
        self.padding = padding;
        self
    }
}

impl Styled for StackPanel {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for StackPanel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for StackPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let padding = self.padding;
        let mut root = div()
            .relative()
            .flex()
            .gap(px(self.spacing))
            .pl(px(padding.left))
            .pt(px(padding.top))
            .pr(px(padding.right))
            .pb(px(padding.bottom));
        root = match self.orientation {
            Orientation::Vertical => root.flex_col(),
            Orientation::Horizontal => root.flex_row(),
        };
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
        root.children(self.children)
    }
}
