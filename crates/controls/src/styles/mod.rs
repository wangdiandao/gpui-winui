//! "Styles" controls: icons, shapes, brushes, and effects.

mod animated_icon;
mod geometry;
mod icon_element;
mod shapes;

pub use animated_icon::{AnimatedIcon, AnimatedVisualSource};
pub use geometry::{Figure, Geometry, GeometryPaint, Segment};
pub use icon_element::{BitmapIcon, FontIcon, ImageIcon, PathIcon, Symbol, SymbolIcon};
pub use shapes::Shape;
