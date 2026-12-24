//! `WrapPanel`.
//!
//! Port of `controls/dev/WrapPanel/WrapPanel.cpp` (microsoft-ui-xaml
//! `winui3/release/2.5.4-experimental`): children flow in lines along `Orientation`
//! with `ItemSpacing` between items and `LineSpacing` between lines, inside
//! `Padding`. `ItemsStretch="Last"` stretches the final item to the end of its line.

use gpui::{
    AnyElement, App, IntoElement, ParentElement, Refineable as _, RenderOnce, StyleRefinement,
    Styled, Window, div, px,
};
use gpui_winui_theme::Thickness;

use super::stack_panel::Orientation;

/// `WrapPanelItemsStretch`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum WrapPanelItemsStretch {
    /// Items keep their desired size.
    #[default]
    None,
    /// The final item fills the rest of its line.
    Last,
}

/// A WinUI `WrapPanel`: children in lines that wrap at the panel's edge.
#[derive(IntoElement)]
pub struct WrapPanel {
    style: StyleRefinement,
    orientation: Orientation,
    item_spacing: f32,
    line_spacing: f32,
    padding: Thickness,
    stretch: WrapPanelItemsStretch,
    children: Vec<AnyElement>,
}

impl Default for WrapPanel {
    fn default() -> Self {
        Self::new()
    }
}

impl WrapPanel {
    /// A horizontal panel without spacing.
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            orientation: Orientation::Horizontal,
            item_spacing: 0.0,
            line_spacing: 0.0,
            padding: Thickness::default(),
            stretch: WrapPanelItemsStretch::None,
            children: Vec::new(),
        }
    }

    /// `Orientation` (horizontal by default).
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// `ItemSpacing`.
    pub fn item_spacing(mut self, spacing: f32) -> Self {
        self.item_spacing = spacing;
        self
    }

    /// `LineSpacing`.
    pub fn line_spacing(mut self, spacing: f32) -> Self {
        self.line_spacing = spacing;
        self
    }

    /// `Padding`.
    pub fn padding(mut self, padding: Thickness) -> Self {
        self.padding = padding;
        self
    }

    /// `ItemsStretch`.
    pub fn items_stretch(mut self, stretch: WrapPanelItemsStretch) -> Self {
        self.stretch = stretch;
        self
    }
}

impl Styled for WrapPanel {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for WrapPanel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for WrapPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let horizontal = self.orientation == Orientation::Horizontal;
        let padding = self.padding;
        let mut root = div()
            .flex()
            .flex_wrap()
            .items_start()
            .content_start()
            .pl(px(padding.left))
            .pt(px(padding.top))
            .pr(px(padding.right))
            .pb(px(padding.bottom));
        root = if horizontal {
            root.flex_row()
                .gap_x(px(self.item_spacing))
                .gap_y(px(self.line_spacing))
        } else {
            root.flex_col()
                .gap_y(px(self.item_spacing))
                .gap_x(px(self.line_spacing))
        };
        root.style().refine(&self.style);
        let last = self.children.len().saturating_sub(1);
        let stretch = self.stretch == WrapPanelItemsStretch::Last;
        root.children(self.children.into_iter().enumerate().map(|(index, child)| {
            let cell = div().flex().flex_none();
            let cell = if horizontal {
                cell.flex_col()
            } else {
                cell.flex_row()
            };
            let cell = if stretch && index == last {
                cell.flex_grow(1.0)
            } else {
                cell
            };
            cell.child(child)
        }))
    }
}
