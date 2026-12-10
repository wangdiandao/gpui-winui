//! `Image`.
//!
//! The XAML `Image` element: a bitmap or SVG source drawn with a `Stretch` mode.
//! With only one of `Width`/`Height` set, the other follows the source's aspect
//! ratio; animated GIFs play automatically.

use gpui::{
    App, ImageSource, IntoElement, ObjectFit, Refineable as _, RenderOnce, StyleRefinement, Styled,
    StyledImage as _, Window, img,
};

/// `Stretch`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Stretch {
    /// `None`: the natural size, centered and clipped.
    None,
    /// `Fill`: the whole area, ignoring the aspect ratio.
    Fill,
    /// `Uniform`: as large as fits, keeping the aspect ratio.
    #[default]
    Uniform,
    /// `UniformToFill`: covers the area, keeping the aspect ratio, clipped.
    UniformToFill,
}

impl Stretch {
    fn object_fit(self) -> ObjectFit {
        match self {
            Self::None => ObjectFit::None,
            Self::Fill => ObjectFit::Fill,
            Self::Uniform => ObjectFit::Contain,
            Self::UniformToFill => ObjectFit::Cover,
        }
    }
}

/// A XAML `Image`.
#[derive(IntoElement)]
pub struct Image {
    style: StyleRefinement,
    source: ImageSource,
    stretch: Stretch,
}

impl Image {
    /// An image showing `source` (a path, URL, or GPUI image).
    pub fn new(source: impl Into<ImageSource>) -> Self {
        Self {
            style: StyleRefinement::default(),
            source: source.into(),
            stretch: Stretch::Uniform,
        }
    }

    /// `Stretch`.
    pub fn stretch(mut self, stretch: Stretch) -> Self {
        self.stretch = stretch;
        self
    }
}

impl Styled for Image {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Image {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut image = img(self.source)
            .object_fit(self.stretch.object_fit())
            .flex_none();
        image.style().refine(&self.style);
        image
    }
}
