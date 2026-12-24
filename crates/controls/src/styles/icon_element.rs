//! The `IconElement` family: `FontIcon`, `SymbolIcon`, `PathIcon`, `BitmapIcon`,
//! and `ImageIcon`.
//!
//! An icon draws in its inherited `Foreground` (GPUI's inherited text color).
//! `FontIcon` and `SymbolIcon` default to a 20 px glyph (`FontIcon.FontSize` and
//! `SymbolIcon`'s fixed size in microsoft-ui-xaml `FontIcon.cpp`/`SymbolIcon.cpp`).

use std::{path::PathBuf, sync::Arc};

use gpui::{
    App, Asset, Bounds, Hsla, ImageCacheError, ImageSource, IntoElement, ObjectFit, ParentElement,
    Pixels, Refineable as _, RenderImage, RenderOnce, Rgba, SharedString, StyleRefinement, Styled,
    StyledImage as _, Window, canvas, div, img, px,
};
use gpui_winui_core::{paint::hsla, text::TextSpec, theme};
use gpui_winui_icons::Glyph;
use gpui_winui_theme::Color;

use super::geometry::{Geometry, GeometryPaint, translate};

/// The default `FontSize` of `FontIcon` and the size of `SymbolIcon`.
const ICON_FONT_SIZE: f32 = 20.0;

/// A glyph from a font (`FontIcon`).
#[derive(IntoElement)]
pub struct FontIcon {
    style: StyleRefinement,
    glyph: SharedString,
    family: Option<SharedString>,
    size: f32,
    foreground: Option<Color>,
}

impl FontIcon {
    /// A glyph from the symbol font (`SymbolThemeFontFamily`).
    pub fn new(glyph: Glyph) -> Self {
        Self::text(glyph.char().to_string())
    }

    /// A glyph string, such as `"\u{E790}"`.
    pub fn text(glyph: impl Into<SharedString>) -> Self {
        Self {
            style: StyleRefinement::default(),
            glyph: glyph.into(),
            family: None,
            size: ICON_FONT_SIZE,
            foreground: None,
        }
    }

    /// `FontFamily`, such as `"Segoe MDL2 Assets"`.
    pub fn font_family(mut self, family: impl Into<SharedString>) -> Self {
        self.family = Some(family.into());
        self
    }

    /// `FontSize`.
    pub fn font_size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// `Foreground`; inherited by default.
    pub fn foreground(mut self, color: Color) -> Self {
        self.foreground = Some(color);
        self
    }
}

impl Styled for FontIcon {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for FontIcon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx);
        let spec = match &self.family {
            Some(family) => TextSpec::new(family, self.size, 400.0),
            None => TextSpec::symbol(theme, self.size),
        };
        let mut root = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .font(spec.font())
            .text_size(spec.size)
            .line_height(spec.line_height(window));
        if let Some(color) = self.foreground {
            root = root.text_color(hsla(color));
        }
        root.style().refine(&self.style);
        root.child(self.glyph)
    }
}

/// `Symbol`: the glyphs of `SymbolIcon`, valued by their code point in the symbol font.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
#[repr(u32)]
pub enum Symbol {
    Previous = 0xE100,
    Next = 0xE101,
    Play = 0xE102,
    Pause = 0xE103,
    Edit = 0xE104,
    Save = 0xE105,
    Clear = 0xE106,
    Delete = 0xE107,
    Remove = 0xE108,
    Add = 0xE109,
    Cancel = 0xE10A,
    Accept = 0xE10B,
    More = 0xE10C,
    Redo = 0xE10D,
    Undo = 0xE10E,
    Home = 0xE10F,
    Up = 0xE110,
    Forward = 0xE111,
    Back = 0xE112,
    Favorite = 0xE113,
    Camera = 0xE114,
    Setting = 0xE115,
    Video = 0xE116,
    Sync = 0xE117,
    Download = 0xE118,
    Mail = 0xE119,
    Find = 0xE11A,
}

impl Symbol {
    /// The glyph.
    pub fn glyph(self) -> Glyph {
        Glyph::new(char::from_u32(self as u32).unwrap_or(' '))
    }
}

/// A `SymbolIcon`: a glyph of the symbol theme font.
#[derive(IntoElement)]
pub struct SymbolIcon {
    icon: FontIcon,
}

impl SymbolIcon {
    /// The icon for `symbol`.
    pub fn new(symbol: Symbol) -> Self {
        Self {
            icon: FontIcon::new(symbol.glyph()),
        }
    }

    /// `Foreground`; inherited by default.
    pub fn foreground(mut self, color: Color) -> Self {
        self.icon = self.icon.foreground(color);
        self
    }
}

impl RenderOnce for SymbolIcon {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        // `SymbolIcon` lays its glyph out in a 20×20 box.
        self.icon.size(px(ICON_FONT_SIZE))
    }
}

/// A `PathIcon`: a filled geometry at its natural size.
#[derive(IntoElement)]
pub struct PathIcon {
    style: StyleRefinement,
    data: Geometry,
    foreground: Option<Color>,
}

impl PathIcon {
    /// An icon for `Data`.
    pub fn new(data: Geometry) -> Self {
        Self {
            style: StyleRefinement::default(),
            data,
            foreground: None,
        }
    }

    /// `Foreground`; inherited by default.
    pub fn foreground(mut self, color: Color) -> Self {
        self.foreground = Some(color);
        self
    }
}

impl Styled for PathIcon {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for PathIcon {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let (_, max) = self.data.bounds().unwrap_or(([0.0; 2], [0.0; 2]));
        let mut root = div()
            .relative()
            .flex_none()
            .w(px(max[0].max(0.0)))
            .h(px(max[1].max(0.0)));
        root.style().refine(&self.style);
        let data = self.data;
        let foreground = self.foreground.map(hsla);
        root.child(
            canvas(
                |_, _, _| (),
                move |bounds: Bounds<Pixels>, _, window, _| {
                    let color: Hsla = foreground.unwrap_or_else(|| window.text_style().color);
                    if let Some(path) =
                        data.build(GeometryPaint::Fill, translate(bounds, [0.0, 0.0], 1.0), 1.0)
                    {
                        window.paint_path(path, color);
                    }
                },
            )
            .absolute()
            .inset_0()
            .size_full(),
        )
    }
}

/// A `BitmapIcon` or `ImageIcon`: an image scaled uniformly into the icon.
///
/// The image keeps its colors unless it is made with [`ImageIcon::monochrome`].
#[derive(IntoElement)]
pub struct ImageIcon {
    style: StyleRefinement,
    source: ImageSource,
}

/// `BitmapIcon` shares [`ImageIcon`]'s rendering.
pub type BitmapIcon = ImageIcon;

impl ImageIcon {
    /// An icon showing the image file at `path`.
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self::source(ImageSource::from(path.into()))
    }

    /// `BitmapIcon` with `ShowAsMonochrome` (the WinUI default): the opaque part of the
    /// image file at `path` in the inherited foreground.
    pub fn monochrome(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        Self::source(ImageSource::from(
            move |window: &mut Window, cx: &mut App| {
                let color = Rgba::from(window.text_style().color);
                let channel = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u8;
                let color = [color.r, color.g, color.b, color.a].map(channel);
                window.use_asset::<MonochromeImage>(&(path.clone(), color), cx)
            },
        ))
    }

    /// An icon showing any GPUI image source.
    pub fn source(source: ImageSource) -> Self {
        Self {
            style: StyleRefinement::default(),
            source,
        }
    }
}

/// An image file filled with a color (RGBA), which keeps the image's alpha.
struct MonochromeImage;

impl Asset for MonochromeImage {
    type Source = (PathBuf, [u8; 4]);
    type Output = Result<Arc<RenderImage>, ImageCacheError>;

    fn load(
        source: Self::Source,
        _: &mut App,
    ) -> impl Future<Output = Self::Output> + Send + 'static {
        load_monochrome(source)
    }
}

async fn load_monochrome(
    (path, color): (PathBuf, [u8; 4]),
) -> Result<Arc<RenderImage>, ImageCacheError> {
    let mut pixels = image::load_from_memory(&std::fs::read(path)?)?.into_rgba8();
    fill(&mut pixels, color);
    Ok(Arc::new(RenderImage::new(vec![image::Frame::new(pixels)])))
}

/// Replaces the color of every pixel; [`RenderImage`] pixels are BGRA.
fn fill(pixels: &mut image::RgbaImage, [r, g, b, a]: [u8; 4]) {
    for pixel in pixels.pixels_mut() {
        let alpha = u16::from(pixel.0[3]) * u16::from(a) / 255;
        pixel.0 = [b, g, r, alpha as u8];
    }
}

impl Styled for ImageIcon {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ImageIcon {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut image = img(self.source).object_fit(ObjectFit::Contain).flex_none();
        image.style().refine(&self.style);
        image
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn monochrome_icons_keep_only_the_alpha_of_the_image() {
        let mut pixels =
            image::RgbaImage::from_raw(2, 1, vec![9, 9, 9, 255, 0, 0, 0, 100]).unwrap();
        fill(&mut pixels, [250, 200, 100, 255]);
        assert_eq!(pixels.into_raw(), [100, 200, 250, 255, 100, 200, 250, 100]);
    }
}
