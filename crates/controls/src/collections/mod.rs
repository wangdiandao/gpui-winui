//! Collection controls (WinUI 3 Gallery "Collections").
//!
//! The controls are data driven: an item count and an item template closure that
//! builds the content of an item from its index. Selection is controlled: pass the
//! selected indices in and apply the changes the `on_selection_changed` callbacks
//! report.

mod flip_view;
mod item_container;
mod items_view;
mod list_box;
mod list_view;
mod list_view_item;
mod parts;
mod selection;
mod table_view;
mod tree_view;

use crate::common::layouts as layout;
pub use crate::common::layouts::{
    ItemsStretch, Layout, LinedFlowItemsStretch, LinedFlowLayout, NonVirtualizingLayout,
    Orientation, StackLayout, UniformGridLayout,
};
pub use flip_view::FlipView;
pub use item_container::ItemContainer;
pub use items_view::{ContainerBuilder, ItemsRepeater, ItemsView};
pub use list_box::ListBox;
pub use list_view::{
    ElementBuilder, GridView, GroupHeaderBuilder, ItemsAlignment, ListView, ListViewBase,
    ListViewScrollHandle, ScrollIntoViewAlignment, ScrollPosition, SelectionHandler,
};
pub use list_view_item::{GridViewItem, ItemKind, ListViewBaseItem, ListViewItem};
pub use parts::{ContentAlignment, IndexHandler, ItemTemplate};
pub use selection::{Gesture, SelectionChangedEvent, SelectionMode, SelectionState};
pub use table_view::{
    SortDirection, TableView, TableViewCellEditEndingEvent, TableViewColumn, TableViewDensity,
    TableViewEditAction, TableViewFrozenEdge, TableViewGridLinesVisibility, TableViewGroup,
    TableViewSelectionMode, TableViewSortCycle, TableViewSortedEvent,
};
pub use tree_view::{
    TreeNodeSelectionState, TreeView, TreeViewNode, toggle_tree_selection, tree_selection_state,
};
