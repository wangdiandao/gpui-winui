//! WinUI 3 layout panel controls: [`StackPanel`], [`Grid`], [`WrapPanel`], [`UniformGrid`],
//! [`Canvas`], [`TwoPaneView`], [`GridSplitter`], [`RelativePanel`], [`VariableSizedWrapGrid`],
//! and [`Viewbox`].

mod canvas;
mod common;
mod grid;
mod grid_splitter;
mod relative_panel;
mod stack_panel;
mod two_pane_view;
mod uniform_grid;
mod variable_sized_wrap_grid;
mod viewbox;
mod wrap_panel;

/// Primary layout flow axis for WinUI 3 layout panels (`StackPanel`, `WrapPanel`,
/// `VariableSizedWrapGrid`, and `GridSplitter`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Orientation {
    /// Arranges children vertically from top to bottom (default for [`StackPanel`] and
    /// [`VariableSizedWrapGrid`]).
    #[default]
    Vertical,
    /// Arranges children horizontally from logical start to logical end (mirrors in RTL).
    Horizontal,
}

pub use canvas::{Canvas, CanvasItem};
pub use grid::{ColumnDefinition, Grid, GridItem, GridLength, RowDefinition};
pub use grid_splitter::GridSplitter;
pub use relative_panel::{RelativePanel, RelativePanelItem};
pub use stack_panel::StackPanel;
pub use two_pane_view::{
    TwoPaneView, TwoPaneViewMode, TwoPaneViewPriority, TwoPaneViewTallModeConfiguration,
    TwoPaneViewWideModeConfiguration,
};
pub use uniform_grid::UniformGrid;
pub use variable_sized_wrap_grid::{VariableSizedWrapGrid, VariableSizedWrapGridItem};
pub use viewbox::{Stretch, StretchDirection, Viewbox};
pub use wrap_panel::WrapPanel;
