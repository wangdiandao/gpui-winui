//! "Layout" sample pages.

use super::PageFn;

mod border;
mod canvas;
mod expander;
mod grid;
mod layout_panel;
mod relative_panel;
mod split_view;
mod stack_panel;
mod variable_sized_wrap_grid;
mod viewbox;
mod wrap_panel;

/// Pages in this group.
pub const PAGES: &[(&str, PageFn)] = &[
    ("Border", border::page),
    ("Canvas", canvas::page),
    ("Expander", expander::page),
    ("Grid", grid::page),
    ("LayoutPanel", layout_panel::page),
    ("RelativePanel", relative_panel::page),
    ("SplitView", split_view::page),
    ("StackPanel", stack_panel::page),
    ("VariableSizedWrapGrid", variable_sized_wrap_grid::page),
    ("Viewbox", viewbox::page),
    ("WrapPanel", wrap_panel::page),
];
