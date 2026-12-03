//! WinUI 3 core display primitives: [`Icon`], [`FontIcon`], [`PathIcon`], [`TextBlock`], and [`Surface`].

mod icon;
mod surface;
mod text_block;

pub use icon::{FontIcon, Icon, PathIcon};
pub use surface::{Surface, SurfaceKind};
pub use text_block::{TextBlock, TextTrimming};
