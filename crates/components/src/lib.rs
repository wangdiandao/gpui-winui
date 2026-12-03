//! Core WinUI 3 (Fluent Design System) control families for GPUI.
#![warn(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]

#[cfg(feature = "actions")]
pub mod actions;
#[cfg(feature = "display")]
pub mod display;
#[cfg(feature = "feedback")]
pub mod feedback;
#[cfg(feature = "inputs")]
pub mod inputs;
#[cfg(feature = "navigation")]
pub mod navigation;
#[cfg(feature = "overlays")]
pub mod overlays;
#[cfg(feature = "selection")]
pub mod selection;
#[cfg(feature = "surfaces")]
pub mod surfaces;

#[cfg(feature = "display")]
pub use display::{Icon, Surface, SurfaceKind, TextBlock};
#[cfg(feature = "navigation")]
pub use navigation::{
    BreadcrumbBar, BreadcrumbItem, NavigationView, NavigationViewBadge, NavigationViewEntry,
    NavigationViewItem, NavigationViewItemHeader, NavigationViewItemSeparator,
    NavigationViewPaneDisplayMode, Pivot, PivotItem, SelectorBar, SelectorBarItem, TabView,
    TabViewItem, TabWidthMode,
};
#[cfg(feature = "overlays")]
pub use overlays::{
    ContentDialog, ContentDialogButton, Flyout, FlyoutPlacement, MenuFlyout, MenuFlyoutEntry,
    MenuFlyoutItem, MenuFlyoutSeparator, MenuFlyoutSubItem, RadioMenuFlyoutItem, TeachingTip,
    TeachingTipPlacement, ToggleMenuFlyoutItem,
};

/// Registers component-level key bindings for enabled WinUI 3 control families.
pub fn init(_cx: &mut gpui::App) {}
