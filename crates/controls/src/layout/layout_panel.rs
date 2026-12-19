//! `LayoutPanel`.
//!
//! Port of `controls/dev/LayoutPanel/LayoutPanel.cpp` (microsoft-ui-xaml
//! `winui3/release/2.5.4-experimental`): a panel whose children are arranged by a
//! [`Layout`], inside its `BorderBrush`, `BorderThickness`, `CornerRadius`, and
//! `Padding`. `MeasureOverride` and `ArrangeOverride` give the layout the panel's
//! size less the padding and border thickness and offset every child by the left
//! and top padding and border.

use gpui::{
    AnyElement, App, ElementId, IntoElement, ParentElement, Refineable as _, RenderOnce,
    StyleRefinement, Styled, Window, div, px,
};
use gpui_winui_core::paint::{BackgroundSizing, Chrome};
use gpui_winui_theme::{Brush, Color, CornerRadius, Thickness};

use crate::common::{
    layouts::{Layout, measured_width, width_probe},
    presenter::chrome_layer,
};

/// A `LayoutPanel`: children arranged by a [`Layout`].
#[derive(IntoElement)]
pub struct LayoutPanel {
    id: ElementId,
    layout: Layout,
    style: StyleRefinement,
    chrome: Chrome,
    padding: Thickness,
    children: Vec<AnyElement>,
}

impl LayoutPanel {
    /// A panel that arranges its children with `layout` (`LayoutPanel.Layout`).
    pub fn new(id: impl Into<ElementId>, layout: Layout) -> Self {
        Self {
            id: id.into(),
            layout,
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

impl Styled for LayoutPanel {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for LayoutPanel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for LayoutPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let border = self.chrome.border_thickness;
        let padding = self.padding;
        let width = measured_width((self.id.clone(), "width"), window, cx);
        let available = *width.read(cx);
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
        root.child(
            // The layout's available size: the panel less padding and border.
            div()
                .relative()
                .w_full()
                .child(width_probe(width))
                .child(self.layout.arrange(self.children, available)),
        )
    }
}
