//! Port of WinUI-Gallery `Samples/SemanticZoom/SemanticZoomPage.xaml`.

use std::rc::Rc;

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{
    GridView, ListView, ListViewScrollHandle, ScrollIntoViewAlignment, SelectionMode, SemanticZoom,
    active_theme,
    paint::hsla,
    text::{TextSpec, TypeRamp},
    theme::keys,
};

use crate::{
    catalog::{self, Item},
    control_example::ControlExample,
    sample_definition,
};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| SemanticZoomPage {
        zoomed_in: true,
        zoomed_in_scroll: ListViewScrollHandle::new(),
        pending_group: None,
    })
    .into()
}

struct SemanticZoomPage {
    zoomed_in: bool,
    zoomed_in_scroll: ListViewScrollHandle,
    /// The group picked in the zoomed-out view, shown once the zoomed-in view is laid out.
    pending_group: Option<usize>,
}

/// `cvsGroups`: the catalog items flattened, with the index of each group's first item.
fn grouped_items() -> (Vec<&'static Item>, Vec<usize>) {
    let mut items = Vec::new();
    let mut starts = Vec::new();
    for group in catalog::groups() {
        starts.push(items.len());
        items.extend(group.items.iter());
    }
    (items, starts)
}

impl Render for SemanticZoomPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = active_theme(cx).clone();
        let base = TextSpec::ramp(&theme, TypeRamp::BodyStrong);
        let body = TextSpec::ramp(&theme, TypeRamp::Body);
        let subtitle = TextSpec::ramp(&theme, TypeRamp::Subtitle);
        let subtitle_height = subtitle.line_height(window);
        let body_height = body.line_height(window);
        let base_height = base.line_height(window);
        let foreground = hsla(theme.color(keys::TEXT_FILL_COLOR_PRIMARY_BRUSH));
        let header_foreground = hsla(theme.color(keys::APPLICATION_FOREGROUND_THEME_BRUSH));
        let groups = catalog::groups();
        let (items, starts) = grouped_items();
        let items = Rc::new(items);
        let starts = Rc::new(starts);

        // MakeVisible: the zoomed-in view shows the group picked in the zoomed-out view.
        if self.zoomed_in
            && let Some(group) = self.pending_group.take()
        {
            self.zoomed_in_scroll
                .scroll_into_view(starts[group], ScrollIntoViewAlignment::Leading);
        }

        let template_items = items.clone();
        let header_starts = starts.clone();
        // GridView SelectionMode="None" with GroupStyle ZoomedInGroupHeaderTemplate.
        let zoomed_in_view = GridView::new("ZoomedInView", items.len(), move |ix, _, _| {
            let item = template_items[ix];
            // ZoomedInTemplate: StackPanel MinWidth="200" Margin="12,6,12,6".
            div()
                .min_w(px(200.0))
                .mx(px(12.0))
                .my(px(6.0))
                .flex()
                .flex_col()
                .child(
                    div()
                        .font(base.font())
                        .text_size(base.size)
                        .line_height(base_height)
                        .child(item.title.clone()),
                )
                .child(
                    div()
                        .w(px(300.0))
                        .font(body.font())
                        .text_size(body.size)
                        .line_height(body_height)
                        .child(item.subtitle.clone()),
                )
                .into_any_element()
        })
        .selection_mode(SelectionMode::None)
        .group_header({
            let subtitle = subtitle.clone();
            move |ix, _, _| {
                let group = header_starts.binary_search(&ix).ok()?;
                // ZoomedInGroupHeaderTemplate.
                Some(
                    div()
                        .font(subtitle.font())
                        .text_size(subtitle.size)
                        .line_height(subtitle_height)
                        .text_color(header_foreground)
                        .child(groups[group].title.clone())
                        .into_any_element(),
                )
            }
        })
        .item_label({
            let items = items.clone();
            move |ix| items[ix].title.clone().into()
        })
        .track_scroll(&self.zoomed_in_scroll)
        .size_full();

        let entity = cx.entity();
        // ListView SelectionMode="None" with ZoomedOutTemplate.
        let zoomed_out_view = ListView::new("ZoomedOutView", groups.len(), move |ix, _, _| {
            div()
                .font(subtitle.font())
                .text_size(subtitle.size)
                .line_height(subtitle_height)
                .child(groups[ix].title.clone())
                .into_any_element()
        })
        .selection_mode(SelectionMode::None)
        .item_click_enabled(true)
        .on_item_click(move |ix, _, cx| {
            entity.update(cx, |page, cx| {
                page.zoomed_in = true;
                page.pending_group = Some(ix);
                cx.notify();
            })
        })
        .item_label(move |ix| groups[ix].title.clone().into())
        .size_full();

        let view_entity = cx.entity();
        div().flex().flex_col().text_color(foreground).child(
            ControlExample::new(
                "semantic-zoom-1",
                sample_definition!("SemanticZoom/SimpleSemanticzoom.txt"),
            )
            .example(
                SemanticZoom::new("Control1")
                    .h(px(500.0))
                    .w_full()
                    .is_zoomed_in_view_active(self.zoomed_in)
                    .zoomed_in_view(zoomed_in_view)
                    .zoomed_out_view(zoomed_out_view)
                    .on_view_change(move |zoomed_in, _, cx| {
                        view_entity.update(cx, |page, cx| {
                            page.zoomed_in = zoomed_in;
                            cx.notify();
                        })
                    }),
            )
            .source(include_str!("semantic_zoom.rs")),
        )
    }
}
