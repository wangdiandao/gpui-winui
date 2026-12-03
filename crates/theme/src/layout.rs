use crate::{Direction, generated::*};

/// Official Windows responsive layout width classes (in logical `epx`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum WindowWidthClass {
    /// Small window width (`<= 640 epx`), e.g. `NavigationView` `LeftMinimal` overlay mode.
    Small,
    /// Medium window width (`641..=1007 epx`), e.g. `NavigationView` `LeftCompact` 48 epx icon rail.
    Medium,
    /// Large desktop width (`>= 1008 epx`), e.g. `NavigationView` `Left` expanded 320 epx pane.
    Large,
}

impl WindowWidthClass {
    /// Classifies an available logical width in `epx` into [`Self::Small`], [`Self::Medium`],
    /// or [`Self::Large`].
    ///
    /// Non-finite (`NaN`, infinities) and negative widths resolve to [`Self::Small`].
    pub fn from_width(width: f32) -> Self {
        if !width.is_finite() || width <= WINUI_SYS_LAYOUT_BREAKPOINT_SMALL_MAX {
            Self::Small
        } else if width >= WINUI_SYS_LAYOUT_BREAKPOINT_LARGE_MIN {
            Self::Large
        } else {
            Self::Medium
        }
    }
}

/// Official WinUI 3 sizing density modes (`Standard` vs. `Compact`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Density {
    /// Windows 11 default balanced touch-and-mouse sizing (32 epx controls, 40 epx rows).
    #[default]
    Standard,
    /// WinUI `DensityStyles/Compact.xaml` sizing for information-dense desktop layouts (24 epx controls, 32 epx rows).
    Compact,
}

impl Density {
    /// Resolves this density mode to its [`DensityMetrics`].
    pub const fn metrics(self) -> DensityMetrics {
        match self {
            Self::Standard => DensityMetrics::STANDARD,
            Self::Compact => DensityMetrics::COMPACT,
        }
    }
}

/// Structural control dimensions in `epx` for a [`Density`] mode.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DensityMetrics {
    /// Standard control minimum height (`Button`, `TextBox`, `ComboBox`).
    pub control_height: f32,
    /// Row height for `ListView` and list items.
    pub list_item_height: f32,
    /// Row height for `NavigationView` items.
    pub nav_item_height: f32,
    /// Default spacing between sibling items.
    pub item_spacing: f32,
    /// Horizontal content padding inside controls.
    pub padding_horizontal: f32,
    /// Vertical content padding inside controls.
    pub padding_vertical: f32,
    /// Optional font size delta applied to control content (`0.0` by default).
    pub font_size_delta: f32,
}

impl DensityMetrics {
    /// Official WinUI 3 Standard density metrics.
    pub const STANDARD: Self = WINUI_CTRL_DENSITY_STANDARD;

    /// Official WinUI 3 Compact density metrics (`DensityStyles/Compact.xaml`).
    pub const COMPACT: Self = WINUI_CTRL_DENSITY_COMPACT;
}

/// Pure layout policy carried by [`crate::WinUiTheme`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct LayoutPolicy {
    /// Active sizing density (`Standard` or `Compact`).
    pub density: Density,
    /// Logical horizontal layout direction (`Ltr` or `Rtl`).
    pub direction: Direction,
}

impl LayoutPolicy {
    /// Returns the active [`DensityMetrics`] for [`Self::density`].
    pub const fn metrics(self) -> DensityMetrics {
        self.density.metrics()
    }

    /// Maps logical `(start, end)` values into physical `(left, right)` order.
    pub const fn horizontal<T: Copy>(self, start: T, end: T) -> (T, T) {
        match self.direction {
            Direction::Ltr => (start, end),
            Direction::Rtl => (end, start),
        }
    }

    /// Classifies a logical window width in `epx` into a [`WindowWidthClass`].
    pub fn width_class(width: f32) -> WindowWidthClass {
        WindowWidthClass::from_width(width)
    }
}
