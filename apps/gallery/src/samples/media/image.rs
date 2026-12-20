//! Port of WinUI-Gallery `Samples/Image/ImagePage.xaml`.

use std::path::{Path, PathBuf};

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{Image, RadioButtons, Stretch};

use crate::{catalog::GALLERY_ROOT, control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    // StretchNone is checked.
    cx.new(|_| ImagePage { stretch: 0 }).into()
}

struct ImagePage {
    stretch: usize,
}

/// The "Image stretch mode" radio buttons, parsed as `Stretch` by `ImageStretch_Checked`.
const STRETCHES: [(&str, Stretch); 4] = [
    ("None", Stretch::None),
    ("Fill", Stretch::Fill),
    ("Uniform", Stretch::Uniform),
    ("UniformToFill", Stretch::UniformToFill),
];

fn asset(name: &str) -> PathBuf {
    Path::new(GALLERY_ROOT)
        .join("Assets/SampleMedia")
        .join(name)
}

impl Render for ImagePage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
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
                    // StretchImage keeps the default `VerticalAlignment="Stretch"`, so its
                    // fixed 100x100 size is centered in the taller example area.
                    .example(
                        crate::control_example::horizontal_stack().child(
                            Image::new(asset("valley.jpg"))
                                .w(px(100.0))
                                .h(px(100.0))
                                .stretch(STRETCHES[self.stretch].1),
                        ),
                    )
                    .options(
                        RadioButtons::new("ImageStretch")
                            .header("Image stretch mode")
                            .items(STRETCHES.map(|(name, _)| name))
                            .selected_index(Some(self.stretch))
                            .on_change(move |index, _, cx| {
                                entity.update(cx, |page, cx| {
                                    page.stretch = index;
                                    cx.notify();
                                })
                            }),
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
