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
///
/// Mirrors WinUI 3 `Common_themeresources_any.xaml` (`STANDARD`) and
/// `DensityStyles/Compact.xaml` (`COMPACT`).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DensityMetrics {
    /// Standard control minimum height (`Button`, `TextBox`, `ComboBox`; `TextControlThemeMinHeight`).
    pub control_height: f32,
    /// Standard control minimum width (`TextControlThemeMinWidth`).
    pub control_min_width: f32,
    /// Row height for `ListView` and list items (`ListViewItemMinHeight`).
    pub list_item_height: f32,
    /// Row height for `NavigationView` items (`NavigationViewItemOnLeftMinHeight`).
    pub nav_item_height: f32,
    /// Row height for `TreeView` items (`TreeViewItemMinHeight`).
    pub tree_item_height: f32,
    /// Row height for `MenuFlyout` items (`MenuFlyoutItemMinHeight`).
    pub menu_item_height: f32,
    /// Minimum height for `Expander` / `SettingsExpander` headers (`ExpanderHeaderMinHeight`).
    pub expander_header_height: f32,
    /// Default spacing between sibling items.
    pub item_spacing: f32,
    /// Horizontal content padding inside controls.
    pub padding_horizontal: f32,
    /// Vertical content padding inside controls.
    pub padding_vertical: f32,
    /// Horizontal text padding inside editable inputs (`TextControlThemePadding`).
    pub input_padding_horizontal: f32,
    /// Vertical text padding inside editable inputs (`TextControlThemePadding`).
    pub input_padding_vertical: f32,
    /// `CheckBox` glyph box width and height in `epx`.
    pub checkbox_size: f32,
    /// `RadioButton` outer ring diameter in `epx`.
    pub radio_size: f32,
    /// `ToggleSwitch` track width in `epx`.
    pub toggle_width: f32,
    /// `ToggleSwitch` track height in `epx`.
    pub toggle_height: f32,
    /// `Slider` thumb diameter in `epx`.
    pub slider_thumb_size: f32,
    /// `Slider` rail track thickness in `epx`.
    pub slider_track_thickness: f32,
    /// Optional font size delta applied to control content (`0.0` by default).
    pub font_size_delta: f32,
}

impl DensityMetrics {
    /// Official WinUI 3 Standard density metrics.
    pub const STANDARD: Self = WINUI_CTRL_DENSITY_STANDARD;

    /// Official WinUI 3 Compact density metrics (`DensityStyles/Compact.xaml`).
    pub const COMPACT: Self = WINUI_CTRL_DENSITY_COMPACT;
}

/// WinUI 3 4 epx spatial grid spacing constants and helpers.
pub struct Spacing;

impl Spacing {
    /// Base WinUI 3 spatial grid unit (`4 epx`).
    pub const UNIT: f32 = WINUI_CTRL_GRID_UNIT;
    /// Zero spacing (`0 epx`).
    pub const NONE: f32 = 0.0;
    /// Extra-small spacing (`4 epx`, 1 grid unit).
    pub const XS: f32 = WINUI_SYS_SPACING_XS;
    /// Small spacing (`8 epx`, 2 grid units).
    pub const SM: f32 = WINUI_SYS_SPACING_SM;
    /// Medium spacing (`12 epx`, 3 grid units).
    pub const MD: f32 = WINUI_SYS_SPACING_MD;
    /// Large spacing (`16 epx`, 4 grid units).
    pub const LG: f32 = WINUI_SYS_SPACING_LG;
    /// Extra-large spacing (`20 epx`, 5 grid units).
    pub const XL: f32 = WINUI_SYS_SPACING_XL;
    /// Double-extra-large spacing (`24 epx`, 6 grid units).
    pub const XXL: f32 = WINUI_SYS_SPACING_XXL;
    /// Triple-extra-large spacing (`32 epx`, 8 grid units).
    pub const XXXL: f32 = WINUI_SYS_SPACING_XXXL;

    /// Returns `units * 4.0 epx` on the WinUI 3 4 epx spatial grid.
    pub const fn grid(units: u16) -> f32 {
        (units as f32) * Self::UNIT
    }

    /// Snaps a non-negative `epx` value to the nearest 4 epx grid multiple.
    ///
    /// Invalid or negative values normalize to `0.0`.
    pub fn snap(value: f32) -> f32 {
        let clean = crate::non_negative_f32(value);
        (clean / Self::UNIT).round() * Self::UNIT
    }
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
