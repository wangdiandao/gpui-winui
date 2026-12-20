//! Port of WinUI-Gallery `Pages/ItemPage.xaml`: the page header, the description,
//! and the sample page in a vertical scroll viewer.

use gpui::{AnyView, App, Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use gpui_winui::{
    InfoBar, InfoBarSeverity, ScrollViewHandle, ScrollViewer, active_theme,
    paint::hsla,
    text::{TextSpec, TypeRamp},
    theme::keys,
};

use crate::{catalog::Item, samples};

pub struct ItemPage {
    item: &'static Item,
    content: Option<AnyView>,
    scroll: ScrollViewHandle,
}

impl ItemPage {
    pub fn new(item: &'static Item, window: &mut Window, cx: &mut App) -> Self {
        let content = samples::page(&item.unique_id).map(|page| page(window, cx));
        Self {
            item,
            content,
            scroll: ScrollViewHandle::new(),
        }
    }
}

impl Render for ItemPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = active_theme(cx).clone();
        let title = TextSpec::ramp(&theme, TypeRamp::Title);
        let body = TextSpec::ramp(&theme, TypeRamp::Body);
        // PageHeader: Margin="36,24,36,0", TitleTextBlockStyle title.
        let header = div()
            .mt(px(24.0))
            .mx(px(36.0))
            .font(title.font())
            .text_size(title.size)
            .line_height(title.line_height(window))
            .child(self.item.title.clone());
        // contentRoot: Padding="36,0,36,36"; descriptionText: Margin="0,4,24,0", MaxWidth="1064".
        let description = (!self.item.description.is_empty()).then(|| {
            div()
                .mt(px(4.0))
                .mr(px(24.0))
                .max_w(px(1064.0))
                .font(body.font())
                .text_size(body.size)
                .line_height(body.line_height(window))
                .child(self.item.description.clone())
        });
        // rootPanel row 0: the InfoBar shown for `Item.IsExperimental`.
        let experimental = self.item.is_experimental.then(|| {
            InfoBar::new("ExperimentalInfoBar")
                .title("Experimental")
                .message(
                    "This sample uses an experimental Windows App SDK API that may change before release.",
                )
                .severity(InfoBarSeverity::Warning)
                .closable(false)
                .is_open(true)
        });
        div()
            .size_full()
            .flex()
            .flex_col()
            .text_color(hsla(theme.color(keys::TEXT_FILL_COLOR_PRIMARY_BRUSH)))
            .children(experimental)
            .child(header)
            .child(
                ScrollViewer::new("svPanel")
                    .track_scroll(&self.scroll)
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .px(px(36.0))
                            .pb(px(36.0))
                            .children(description)
                            .children(self.content.clone()),
                    ),
            )
    }
}
