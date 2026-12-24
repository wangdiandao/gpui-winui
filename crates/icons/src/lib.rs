//! Segoe Fluent Icons glyphs, generated from the WinUI-Gallery icon catalog.
//!
//! Glyphs render with the font named by the `SymbolThemeFontFamily` theme resource.
//!
//! ```
//! use gpui_winui_icons::{Glyph, glyphs};
//!
//! assert_eq!(glyphs::GLOBAL_NAV_BUTTON.char(), '\u{E700}');
//! assert_eq!(Glyph::from_name("GlobalNavButton"), Some(glyphs::GLOBAL_NAV_BUTTON));
//! ```

#![deny(missing_docs)]

#[path = "generated.rs"]
pub mod glyphs;

/// A Segoe Fluent Icons glyph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Glyph(char);

impl Glyph {
    /// Wraps a code point.
    pub const fn new(code_point: char) -> Self {
        Self(code_point)
    }

    /// The glyph's code point.
    pub const fn char(self) -> char {
        self.0
    }

    /// Looks up a glyph by its catalog name, such as `GlobalNavButton`.
    pub fn from_name(name: &str) -> Option<Self> {
        catalog()
            .iter()
            .find(|icon| icon.name == name)
            .map(|icon| icon.glyph)
    }
}

/// A catalog entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct IconInfo {
    /// Catalog name.
    pub name: &'static str,
    /// The glyph.
    pub glyph: Glyph,
    /// Search tags.
    pub tags: &'static [&'static str],
    /// Whether the glyph exists only in Segoe Fluent Icons, not Segoe MDL2 Assets.
    pub segoe_fluent_only: bool,
}

/// Every glyph in the WinUI-Gallery catalog, in catalog order.
pub fn catalog() -> &'static [IconInfo] {
    glyphs::CATALOG
}
