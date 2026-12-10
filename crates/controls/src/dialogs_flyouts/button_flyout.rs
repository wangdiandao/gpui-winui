//! The `Flyout` property of buttons (`Button.Flyout`): a `Flyout` or a
//! `MenuFlyout` that a button opens with `ShowAt(button)`.

use gpui::{AnyElement, App, IntoElement, Window};

use super::{Flyout, MenuFlyout};
use crate::common::overlay::{FlyoutHandle, FlyoutPlacementMode};

/// A flyout owned by a button, such as `DropDownButton.Flyout` or `SplitButton.Flyout`.
pub enum ButtonFlyout {
    /// A `Flyout`.
    Flyout(Flyout),
    /// A `MenuFlyout`.
    Menu(MenuFlyout),
}

impl From<Flyout> for ButtonFlyout {
    fn from(flyout: Flyout) -> Self {
        Self::Flyout(flyout)
    }
}

impl From<MenuFlyout> for ButtonFlyout {
    fn from(flyout: MenuFlyout) -> Self {
        Self::Menu(flyout)
    }
}

impl ButtonFlyout {
    /// Overrides `Placement`, as `FlyoutShowOptions.Placement` does.
    pub fn placement(self, placement: FlyoutPlacementMode) -> Self {
        match self {
            Self::Flyout(flyout) => Self::Flyout(flyout.placement(placement)),
            Self::Menu(flyout) => Self::Menu(flyout.placement(placement)),
        }
    }

    /// Attaches the flyout to its owner, which is built with the flyout's handle.
    pub fn attach<E: IntoElement>(
        self,
        owner: impl FnOnce(&FlyoutHandle, &mut Window, &mut App) -> E + 'static,
    ) -> AnyElement {
        match self {
            Self::Flyout(flyout) => flyout.target(owner).into_any_element(),
            Self::Menu(flyout) => flyout.target(owner).into_any_element(),
        }
    }
}
