//! "Accessibility" sample pages.

use super::PageFn;

mod color_contrast;
mod common;
mod keyboard;
mod screen_reader;

/// Pages in this group.
pub const PAGES: &[(&str, PageFn)] = &[
    ("AccessibilityColorContrast", color_contrast::page),
    ("AccessibilityKeyboard", keyboard::page),
    ("AccessibilityScreenReader", screen_reader::page),
];
