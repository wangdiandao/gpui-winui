//! Port of WinUI-Gallery `Samples/RelativePanel/RelativePanelPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{Relation, RelativeItem, RelativePanel, Shape, theme::Thickness};

use crate::{control_example::ControlExample, resources::named, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| RelativePanelPage).into()
}

struct RelativePanelPage;

fn rectangle(color: &str) -> Shape {
    Shape::rectangle()
        .w(px(50.0))
        .h(px(50.0))
        .fill(named(color))
}

impl Render for RelativePanelPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().flex().flex_col().child(
            ControlExample::new(
                "relativepanel-1",
                sample_definition!("RelativePanel/RelativepanelControl.txt"),
            )
            .example(
                RelativePanel::new("RelativePanel1")
                    .w(px(300.0))
                    .item(RelativeItem::new("Rectangle1", rectangle("Red")))
                    .item(
                        RelativeItem::new("Rectangle2", rectangle("Blue"))
                            .margin(Thickness::new(8.0, 0.0, 0.0, 0.0))
                            .relation(Relation::RightOf("Rectangle1".into())),
                    )
                    .item(
                        RelativeItem::new("Rectangle3", rectangle("Green"))
                            .relation(Relation::AlignRightWithPanel),
                    )
                    .item(
                        RelativeItem::new("Rectangle4", rectangle("Yellow"))
                            .margin(Thickness::new(0.0, 8.0, 0.0, 0.0))
                            .relation(Relation::AlignHorizontalCenterWith("Rectangle3".into()))
                            .relation(Relation::Below("Rectangle3".into())),
                    ),
            )
            .source(include_str!("relative_panel.rs")),
        )
    }
}
