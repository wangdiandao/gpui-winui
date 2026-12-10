//! Port of WinUI-Gallery `Samples/IconElement/IconElementPage.xaml`.

use std::path::Path;

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{BitmapIcon, Button, FontIcon, Geometry, ImageIcon, PathIcon, Symbol, SymbolIcon};

use crate::{catalog::GALLERY_ROOT, control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| IconElementPage).into()
}

struct IconElementPage;

/// A `BodyTextBlockStyle` paragraph with `Margin="0,0,0,12"`.
fn paragraph(text: &'static str) -> impl IntoElement {
    div().mb(px(12.0)).child(text)
}

impl Render for IconElementPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let slices = Path::new(GALLERY_ROOT).join("Assets/SampleMedia/Slices.png");
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "iconelement-1",
                    sample_definition!("IconElement/IconElementBitmapiconMulticolorBitmapImage.txt"),
                )
                .example(
                    div()
                        .flex()
                        .flex_col()
                        .child(paragraph("The ShowAsMonochrome property (true by default) will result in a solid block of the foreground color if the property is set to true and the icon is more than one color. This behavior can be ignored by setting the ShowAsMonochrome property to false."))
                        .child(div().flex().child(BitmapIcon::new(slices.clone()).w(px(50.0)))),
                )
                .source(include_str!("icon_element.rs")),
            )
            .child(
                ControlExample::new(
                    "iconelement-2",
                    sample_definition!("IconElement/IconElementFonticonGlyphSpecificFont.txt"),
                )
                .example(
                    div()
                        .flex()
                        .flex_col()
                        .items_start()
                        .child(paragraph("Use FontIcon as the icon for a control if you want to specify a Glyph value from a FontFamily. Windows 10 uses the Segoe MDL2 Assets FontFamily and that is what this example is showing."))
                        .child(
                            Button::new("ExampleButton1")
                                .accessibility_label("ExampleButton1")
                                .content(
                                    FontIcon::text("\u{E790}")
                                        .font_family("Segoe MDL2 Assets")
                                        .into_any_element(),
                                ),
                        ),
                )
                .source(include_str!("icon_element.rs")),
            )
            .child(
                ControlExample::new(
                    "iconelement-3",
                    sample_definition!("IconElement/IconElementImageiconBitmapImageButton.txt"),
                )
                .example(
                    div()
                        .flex()
                        .flex_col()
                        .items_start()
                        .child(paragraph("To use an ImageIcon as the icon for a control, you can set image that has a file format supported by the Image class. The two examples here show a PNG and SVG image as the icon."))
                        .child(
                            // `Button Width="100"`: the icon fills the button inside its
                            // 11 px side padding and 1 px border.
                            Button::new("ImageExample1")
                                .accessibility_label("ImageExample1")
                                .content(ImageIcon::new(slices).w(px(100.0 - 24.0)).into_any_element()),
                        ),
                )
                .source(include_str!("icon_element.rs")),
            )
            .child(
                ControlExample::new(
                    "iconelement-5",
                    sample_definition!("IconElement/IconElementPathiconButton.txt"),
                )
                .example(
                    div()
                        .flex()
                        .flex_col()
                        .items_start()
                        .child(paragraph("To use a PathIcon as the icon for a control, you specify the path data of the image you are trying to display. The path data draws a series of connected lines and curves."))
                        .child(
                            Button::new("Example1Button")
                                .accessibility_label("Example1Button")
                                .content(
                                    PathIcon::new(
                                        Geometry::parse("F1 M 16,12 20,2L 20,16 1,16")
                                            .unwrap_or_default(),
                                    )
                                    .into_any_element(),
                                ),
                        ),
                )
                .source(include_str!("icon_element.rs")),
            )
            .child(
                ControlExample::new(
                    "iconelement-6",
                    sample_definition!("IconElement/IconElementSymboliconButton.txt"),
                )
                .example(
                    div()
                        .flex()
                        .flex_col()
                        .items_start()
                        .child(paragraph("To use a SymbolIcon as the icon for a control, you specify the enum value for the glyph you would like to display. SymbolIcon's enum is based off of icons from the Segoe MDL2 font used by Windows 10."))
                        .child(
                            Button::new("AcceptButton")
                                .accessibility_label("AcceptButton")
                                .content(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .items_center()
                                        .child(SymbolIcon::new(Symbol::Accept))
                                        .child("Accept")
                                        .into_any_element(),
                                ),
                        ),
                )
                .source(include_str!("icon_element.rs")),
            )
    }
}
