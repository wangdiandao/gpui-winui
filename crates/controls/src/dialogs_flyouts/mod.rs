//! Dialogs and flyouts (WinUI 3 Gallery "Dialogs & flyouts").

mod button_flyout;
mod content_dialog;
mod flyout;
mod menu_flyout;
mod popup;
mod teaching_tip;

pub use crate::common::overlay::{FlyoutHandle, FlyoutPlacementMode, FlyoutShowMode};
pub use button_flyout::ButtonFlyout;
pub use content_dialog::{ContentDialog, ContentDialogButton, ContentDialogResult};
pub use flyout::Flyout;
pub use menu_flyout::{
    KeyboardAccelerator, MenuFlyout, MenuFlyoutItem, MenuFlyoutItemBase, MenuFlyoutSeparator,
    MenuFlyoutSubItem, RadioMenuFlyoutItem, ToggleMenuFlyoutItem,
};
pub use popup::Popup;
pub use teaching_tip::{
    TeachingTip, TeachingTipCloseReason, TeachingTipHeroContentPlacementMode,
    TeachingTipPlacementMode,
};
