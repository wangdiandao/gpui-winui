//! Port of WinUI-Gallery `Samples/Image/ImagePage.xaml`.

use std::path::{Path, PathBuf};

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{Image, Stretch};

use crate::{catalog::GALLERY_ROOT, control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ImagePage).into()
}

struct ImagePage;

fn asset(name: &str) -> PathBuf {
    Path::new(GALLERY_ROOT)
        .join("Assets/SampleMedia")
        .join(name)
}

impl Render for ImagePage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "image-1",
                    sample_definition!("Image/BasicImageLocalFile.txt"),
                )
                .example(Image::new(asset("treetops.jpg")).h(px(100.0)))
                .source(include_str!("image.rs")),
            )
            .child(
                ControlExample::new(
                    "image-2",
                    sample_definition!("Image/ImageDecodedRenderingSize.txt"),
                )
                .example(Image::new(asset("treetops.jpg")).h(px(100.0)))
                .source(include_str!("image.rs")),
            )
            .child(
                ControlExample::new("image-3", sample_definition!("Image/ImageStretching.txt"))
                    .example(
                        Image::new(asset("valley.jpg"))
                            .w(px(100.0))
                            .h(px(100.0))
                            .stretch(Stretch::None),
                    )
                    .source(include_str!("image.rs")),
            )
            .child(
                ControlExample::new("image-5", sample_definition!("Image/SvgImage.txt"))
                    .example(Image::new(asset("MirrorPCConsent.svg")).h(px(100.0)))
                    .source(include_str!("image.rs")),
            )
            .child(
                ControlExample::new("image-6", sample_definition!("Image/AnimatedGif.txt"))
                    .example(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(12.0))
                            .child("An Image element automatically plays an animated GIF source.")
                            .child(
                                div()
                                    .flex()
                                    .child(Image::new(asset("animated.gif")).h(px(40.0))),
                            ),
                    )
                    .source(include_str!("image.rs")),
            )
    }
}
