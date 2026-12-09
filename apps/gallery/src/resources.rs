//! Resources the WinUI-Gallery app defines in `App.xaml` and `Styles/*.xaml`
//! (WinUI-Gallery v3.0.4). Each is an alias of a WinUI resource or a literal there.

use gpui_winui::theme::{Brush, ResourceKey, Theme, ThemeVariant, keys};

/// `GalleryBackgroundBrush`: `SolidBackgroundFillColorBaseBrush`, or
/// `SystemColorWindowColor` in High Contrast.
pub fn gallery_background(theme: &Theme) -> Brush {
    high_contrast_or(theme, keys::SOLID_BACKGROUND_FILL_COLOR_BASE_BRUSH)
}

/// `GalleryBorderBrush`: `CardStrokeColorDefaultBrush`, or `SystemColorWindowColor`
/// in High Contrast.
pub fn gallery_border(theme: &Theme) -> Brush {
    high_contrast_or(theme, keys::CARD_STROKE_COLOR_DEFAULT_BRUSH)
}

/// `ControlExampleDisplayBrush` (`Controls/ControlExample.xaml`):
/// `SolidBackgroundFillColorBaseBrush`, or `SystemColorWindowColor` in High Contrast.
pub fn control_example_display(theme: &Theme) -> Brush {
    high_contrast_or(theme, keys::SOLID_BACKGROUND_FILL_COLOR_BASE_BRUSH)
}

/// `ControlExampleDisplayBorderThickness`: 0, or 1 in High Contrast.
pub fn control_example_display_border(theme: &Theme) -> f32 {
    if theme.variant() == ThemeVariant::HighContrast {
        1.0
    } else {
        0.0
    }
}

/// `Breakpoint640Plus`.
pub const BREAKPOINT_640_PLUS: f32 = 641.0;

fn high_contrast_or(theme: &Theme, key: ResourceKey) -> Brush {
    if theme.variant() == ThemeVariant::HighContrast {
        Brush::Solid(theme.color(keys::SYSTEM_COLOR_WINDOW_COLOR))
    } else {
        theme.brush(key)
    }
}
