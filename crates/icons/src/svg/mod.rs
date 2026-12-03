//! Embedded Fluent UI System Icons 20×20 SVG catalog grouped by domain.
//!
//! Every SVG uses an explicit `xmlns="http://www.w3.org/2000/svg"`,
//! `viewBox="0 0 20 20"`, and `fill="currentColor"` paths so GPUI's `resvg`
//! rasterizer tints them cleanly via `.text_color(...)`.

macro_rules! svg {
    ($body:expr) => {
        concat!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" width="20" height="20">"#,
            $body,
            r#"</svg>"#,
        )
    };
}

macro_rules! path_svg {
    ($d:expr) => {
        svg!(concat!(r#"<path fill="currentColor" d=""#, $d, r#""/>"#))
    };
    (evenodd, $d:expr) => {
        svg!(concat!(
            r#"<path fill="currentColor" fill-rule="evenodd" d=""#,
            $d,
            r#""/>"#
        ))
    };
}

pub(crate) mod actions;
pub(crate) mod chrome;
pub(crate) mod formatting;
pub(crate) mod media;
pub(crate) mod media_extended;
pub(crate) mod navigation;
pub(crate) mod system;
