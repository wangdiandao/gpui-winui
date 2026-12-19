//! "Styles" controls: icons, shapes, brushes, and effects.

mod animated_icon;
mod geometry;
mod icon_element;
mod radial_gradient_brush;
mod shapes;
mod system_backdrop_element;

pub use animated_icon::{AnimatedIcon, AnimatedVisualSource};
pub use geometry::{Figure, Geometry, GeometryPaint, Segment};
pub use icon_element::{BitmapIcon, FontIcon, ImageIcon, PathIcon, Symbol, SymbolIcon};
pub use radial_gradient_brush::{
    BrushMappingMode, GradientSpreadMethod, GradientStop, RadialGradientBrush, RadialGradientFill,
};
pub use shapes::Shape;
pub use system_backdrop_element::SystemBackdropElement;
