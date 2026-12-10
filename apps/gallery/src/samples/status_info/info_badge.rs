//! Port of WinUI-Gallery `Samples/InfoBadge/InfoBadgePage.xaml`.
//!
//! The first example embeds the badge in a `NavigationView`, and the style and
//! value options use `ComboBox` and `NumberBox`; those wait for their ports.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{
    Button, InfoBadge, InfoBadgeSeverity, ToolTip, ToolTipExt, active_theme,
    icons::{Glyph, glyphs},
    text::TextSpec,
    theme::Color,
};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| InfoBadgePage).into()
}

struct InfoBadgePage;

impl Render for InfoBadgePage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = active_theme(cx).clone();
        // SymbolIcon renders at 20px.
        let symbol = TextSpec::symbol(&theme, 20.0);
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "infobadge-2",
                    sample_definition!("InfoBadge/DifferentInfobadgeStyles.txt"),
                )
                .stretch()
                .example(
                    div()
                        .flex()
                        .flex_row()
                        .justify_center()
                        .items_center()
                        .gap(px(20.0))
                        .child(
                            InfoBadge::new("infoBadge2")
                                .severity(InfoBadgeSeverity::Attention)
                                .severity_icon(),
                        )
                        .child(
                            InfoBadge::new("infoBadge3")
                                .severity(InfoBadgeSeverity::Attention)
                                .value(Some(10)),
                        )
                        .child(InfoBadge::new("infoBadge4").severity(InfoBadgeSeverity::Attention)),
                )
                .source(include_str!("info_badge.rs")),
            )
            .child(
                ControlExample::new(
                    "infobadge-3",
                    sample_definition!("InfoBadge/PlacingInfobadgeInsideAnother.txt"),
                )
                .stretch()
                .example(
                    div().flex().flex_row().justify_center().child(
                        Button::new("Example3Button")
                            .accessibility_label("Example3Button")
                            .padding(Default::default())
                            .w(px(200.0))
                            .h(px(60.0))
                            .content(
                                div()
                                    .relative()
                                    .size_full()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(
                                        div()
                                            .font(symbol.font())
                                            .text_size(symbol.size)
                                            .child(glyphs::SYNC.char().to_string()),
                                    )
                                    .child(
                                        div().absolute().top_0().right_0().child(
                                            InfoBadge::new("refresh-badge")
                                                // Background="#C42B1C" in the sample.
                                                .background(Color::from_argb(0xFFC4_2B1C))
                                                .icon(Glyph::new('\u{F13C}')),
                                        ),
                                    )
                                    .into_any_element(),
                            )
                            .tool_tip("Example3Button-tooltip", ToolTip::new("Refresh required")),
                    ),
                ),
            )
            .child(
                ControlExample::new(
                    "infobadge-4",
                    sample_definition!("InfoBadge/InfobadgeDynamicValue.txt"),
                )
                .stretch()
                .example(
                    div()
                        .flex()
                        .flex_row()
                        .justify_center()
                        .child(InfoBadge::new("DynamicInfoBadge").value(Some(1))),
                ),
            )
    }
}
