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

/// A XAML named color (`Microsoft.UI.Colors`) used by WinUI-Gallery samples, as a
/// brush. Unknown names are transparent.
pub fn named(name: &str) -> Brush {
    let argb = match name {
        "Aqua" => 0xFF00_FFFF,
        "Black" => 0xFF00_0000,
        "Blue" => 0xFF00_00FF,
        "DarkBlue" => 0xFF00_008B,
        "DarkGoldenRod" => 0xFFB8_860B,
        "DarkGray" => 0xFFA9_A9A9,
        "DarkGreen" => 0xFF00_6400,
        "Gold" => 0xFFFF_D700,
        "Gray" => 0xFF80_8080,
        "Green" => 0xFF00_8000,
        "LightGray" => 0xFFD3_D3D3,
        "Magenta" => 0xFFFF_00FF,
        "Red" => 0xFFFF_0000,
        "SkyBlue" => 0xFF87_CEEB,
        "SteelBlue" => 0xFF46_82B4,
        "White" => 0xFFFF_FFFF,
        "Yellow" => 0xFFFF_FF00,
        _ => 0,
    };
    Brush::Solid(gpui_winui::theme::Color::from_argb(argb))
}
