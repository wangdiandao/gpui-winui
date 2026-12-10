//! Port of WinUI-Gallery `Samples/ToolTip/ToolTipPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Bounds, Context, IntoElement, ParentElement, Render, Styled, Window,
    div, img, point, px, size,
};
use gpui_winui::{Button, ToolTip, ToolTipExt, ToolTipPlacement};

use crate::{catalog::GALLERY_ROOT, control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ToolTipPage).into()
}

struct ToolTipPage;

impl Render for ToolTipPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "tooltip-1",
                    sample_definition!("ToolTip/ButtonSimpleTooltip.txt"),
                )
                .example(
                    Button::new("simple")
                        .content("Show a simple ToolTip.")
                        .tool_tip("simple-tooltip", ToolTip::new("Simple ToolTip")),
                )
                .source(include_str!("tool_tip.rs")),
            )
            .child(
                ControlExample::new(
                    "tooltip-2",
                    sample_definition!("ToolTip/TextblockOffsetTooltip.txt"),
                )
                .example(
                    div().child("TextBlock with an offset ToolTip.").tool_tip(
                        "offset-tooltip",
                        ToolTip::new("Offset information.").vertical_offset(-80.0),
                    ),
                ),
            )
            .child(
                ControlExample::new(
                    "tooltip-3",
                    sample_definition!("ToolTip/ImageTooltipPlacementrect.txt"),
                )
                .example(
                    img(std::path::Path::new(GALLERY_ROOT).join("Assets/SampleMedia/cliff.jpg"))
                        .w(px(400.0))
                        .h(px(266.0))
                        .tool_tip(
                            "image-tooltip",
                            ToolTip::new("Non-occluding information.")
                                .placement(ToolTipPlacement::Right)
                                .placement_rect(Bounds {
                                    origin: point(px(0.0), px(0.0)),
                                    size: size(px(400.0), px(266.0)),
                                }),
                        ),
                ),
            )
    }
}
