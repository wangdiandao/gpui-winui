//! WinUI 3 core display primitives: [`Icon`], [`FontIcon`], [`SymbolIcon`], [`BitmapIcon`],
//! [`PathIcon`], [`TextBlock`], and [`Surface`].

mod icon;
mod surface;
mod text_block;

pub use icon::{BitmapIcon, FontIcon, Icon, PathIcon, SymbolIcon};
pub use surface::{Surface, SurfaceKind};
pub use text_block::{TextBlock, TextTrimming};
