//! "Styles" sample pages.

use super::PageFn;

mod acrylic;
mod animated_icon;
mod compact_sizing;
mod icon_element;
mod line;
mod radial_gradient_brush;
mod shape;
mod system_backdrop_element;
mod system_backdrops;
mod theme_shadow;

/// Pages in this group.
pub const PAGES: &[(&str, PageFn)] = &[
    ("Acrylic", acrylic::page),
    ("AnimatedIcon", animated_icon::page),
    ("CompactSizing", compact_sizing::page),
    ("IconElement", icon_element::page),
    ("Line", line::page),
    ("RadialGradientBrush", radial_gradient_brush::page),
    ("Shape", shape::page),
    ("SystemBackdropElement", system_backdrop_element::page),
    ("SystemBackdrops", system_backdrops::page),
    ("ThemeShadow", theme_shadow::page),
];
