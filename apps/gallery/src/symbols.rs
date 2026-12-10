//! `Symbol` enum values used by sample pages. A `SymbolIcon` renders the enum
//! value as a code point of the symbol font.

use gpui_winui::icons::Glyph;

macro_rules! symbols {
    ($($name:ident = $code:literal),* $(,)?) => {
        $(
            #[doc = concat!("`Symbol.", stringify!($name), "`.")]
            #[allow(non_upper_case_globals)]
            pub const $name: Glyph = Glyph::new($code);
        )*
    };
}

symbols! {
    Play = '\u{E102}',
    Save = '\u{E105}',
    Home = '\u{E10F}',
    Favorite = '\u{E113}',
    Download = '\u{E118}',
    Mail = '\u{E119}',
    Find = '\u{E11A}',
    Help = '\u{E11B}',
    People = '\u{E125}',
    Globe = '\u{E12B}',
    Contact = '\u{E13D}',
    Keyboard = '\u{E144}',
    Refresh = '\u{E149}',
    Shop = '\u{E14D}',
    Message = '\u{E15F}',
    Page2 = '\u{E160}',
    Calendar = '\u{E163}',
    OpenLocal = '\u{E197}',
    Map = '\u{E1C4}',
    Tag = '\u{E1CB}',
    Library = '\u{E1D3}',
    NewFolder = '\u{E1DA}',
}
