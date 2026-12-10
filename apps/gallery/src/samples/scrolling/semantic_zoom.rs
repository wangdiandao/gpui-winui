//! Port of WinUI-Gallery `Samples/SemanticZoom/SemanticZoomPage.xaml`.
//!
//! Pending: the zoomed-in `GridView` and zoomed-out `ListView` need the collection
//! ports; until then their item templates are laid out in `ScrollViewer`s.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    AnyView, App, AppContext, Context, ElementId, InteractiveElement, IntoElement, ParentElement,
    Render, StatefulInteractiveElement, Styled, Window, canvas, div, px,
};
use gpui_winui::{
    ScrollViewHandle, ScrollViewer, ScrollingAnimationMode, SemanticZoom, active_theme,
    paint::hsla,
    text::{TextSpec, TypeRamp},
    theme::keys,
};

use crate::{catalog, control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| SemanticZoomPage {
        zoomed_in: true,
        zoomed_in_scroll: ScrollViewHandle::new(),
        zoomed_out_scroll: ScrollViewHandle::new(),
        pending_group: None,
        group_tops: Rc::default(),
    })
    .into()
}

struct SemanticZoomPage {
    zoomed_in: bool,
    zoomed_in_scroll: ScrollViewHandle,
    zoomed_out_scroll: ScrollViewHandle,
    pending_group: Option<usize>,
    /// Content offsets of the group headers, recorded while painting.
    group_tops: Rc<RefCell<Vec<f32>>>,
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
        let groups = catalog::groups();

        // Scroll the zoomed-in view to a group chosen in the zoomed-out view.
        if self.zoomed_in
            && let Some(group) = self.pending_group.take()
        {
            match self.group_tops.borrow().get(group).copied() {
                Some(top) => self.zoomed_in_scroll.scroll_to(
                    0.0,
                    top,
                    ScrollingAnimationMode::Disabled,
                    window,
                    cx,
                ),
                // Not laid out yet: try again next frame.
                None => self.pending_group = Some(group),
            }
        }
        let tops = self.group_tops.clone();
        tops.borrow_mut().resize(catalog::groups().len(), 0.0);

        let entity = cx.entity();
        let zoomed_in_view =
            ScrollViewer::new("ZoomedInView")
                .track_scroll(&self.zoomed_in_scroll)
                .size_full()
                .children(groups.iter().enumerate().map(|(index, group)| {
                    let tops = tops.clone();
                    let scroll = self.zoomed_in_scroll.clone();
                    // ZoomedInGroupHeaderTemplate, then ZoomedInTemplate items.
                    div()
                        .relative()
                        .flex()
                        .flex_col()
                        .child(
                            canvas(
                                move |bounds, _, _| {
                                    let viewport = scroll.scroll_handle().bounds().origin.y;
                                    let top = f32::from(bounds.origin.y - viewport)
                                        + scroll.vertical_offset();
                                    if let Some(slot) = tops.borrow_mut().get_mut(index) {
                                        *slot = top;
                                    }
                                },
                                |_, _, _, _| {},
                            )
                            .absolute()
                            .inset_0()
                            .size_full(),
                        )
                        .child(
                            div()
                                .font(subtitle.font())
                                .text_size(subtitle.size)
                                .line_height(subtitle_height)
                                .text_color(hsla(
                                    theme.color(keys::APPLICATION_FOREGROUND_THEME_BRUSH),
                                ))
                                .child(group.title.clone()),
                        )
                        .child(div().flex().flex_row().flex_wrap().children(
                            group.items.iter().map(|item| {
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
                            }),
                        ))
                }));
        let zoomed_out_view = ScrollViewer::new("ZoomedOutView")
            .track_scroll(&self.zoomed_out_scroll)
            .size_full()
            .children(groups.iter().enumerate().map(|(index, group)| {
                let entity = entity.clone();
                div()
                    .id(ElementId::NamedInteger("zoomed-out".into(), index as u64))
                    .cursor_pointer()
                    .font(subtitle.font())
                    .text_size(subtitle.size)
                    .line_height(subtitle_height)
                    .child(group.title.clone())
                    .on_click(move |_, _, cx| {
                        entity.update(cx, |page, cx| {
                            page.zoomed_in = true;
                            page.pending_group = Some(index);
                            cx.notify();
                        })
                    })
            }));
        let view_entity = entity.clone();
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
