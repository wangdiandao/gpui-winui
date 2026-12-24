//! Port of WinUI-Gallery `Samples/ParallaxView/ParallaxViewPage.xaml`: an image
//! behind a `ListView` and behind a `ScrollView` that scrolls more slowly than its
//! source (`controls/dev/ParallaxView/ParallaxView.cpp`).

use std::rc::Rc;

use gpui::{
    AnyView, App, AppContext, Context, InteractiveElement, IntoElement, ObjectFit, ParentElement,
    Render, SharedString, Styled, StyledImage, Window, div, img, px,
};
use gpui_winui::{
    ListView, ListViewScrollHandle, ScrollView, ScrollViewHandle, active_theme,
    paint::hsla,
    text::{TextSpec, TypeRamp},
    theme::{Color, keys},
};

use super::support::{BoundsProbe, named};
use crate::{
    catalog::groups,
    control_example::ControlExample,
    sample_definition,
    samples::collections::data::{image_size, media},
};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ParallaxViewPage::new()).into()
}

/// `VerticalShift="500"`.
const VERTICAL_SHIFT: f32 = 500.0;
/// `ParallaxView.MaxRatio` default.
const MAX_RATIO: f32 = 1.0;
/// The height of the example area: `ControlExample Height="750"` less the header
/// row, the source expander, and the presenter's padding.
const EXAMPLE_HEIGHT: f32 = 632.0;

/// The `Rectangle` fills of the `ScrollView` example.
const RECTANGLES: [&str; 19] = [
    "AliceBlue",
    "AntiqueWhite",
    "Aqua",
    "Aquamarine",
    "Azure",
    "Beige",
    "Bisque",
    "BlanchedAlmond",
    "BlueViolet",
    "Brown",
    "BurlyWood",
    "CadetBlue",
    "Chartreuse",
    "Chocolate",
    "Coral",
    "CornflowerBlue",
    "Cornsilk",
    "Crimson",
    "Cyan",
];

struct ParallaxViewPage {
    /// `Items`: every catalog item, ordered by title.
    items: Rc<Vec<SharedString>>,
    list_scroll: ListViewScrollHandle,
    list_frame: BoundsProbe,
    list_header: BoundsProbe,
    scroll_view: ScrollViewHandle,
    scroll_frame: BoundsProbe,
}

impl ParallaxViewPage {
    fn new() -> Self {
        let mut items: Vec<SharedString> = groups()
            .iter()
            .flat_map(|group| group.items.iter().map(|item| item.title.clone().into()))
            .collect();
        items.sort_by_key(|title: &SharedString| title.to_lowercase());
        Self {
            items: Rc::new(items),
            list_scroll: ListViewScrollHandle::new(),
            list_frame: BoundsProbe::new(),
            list_header: BoundsProbe::new(),
            scroll_view: ScrollViewHandle::new(),
            scroll_frame: BoundsProbe::new(),
        }
    }

    /// The `ListView`'s vertical offset and scrollable extent, from its first
    /// visible item: items are `ListViewItemMinHeight` tall.
    fn list_offset(&self, cx: &App) -> (f32, f32) {
        let item_height = active_theme(cx).double(keys::LIST_VIEW_ITEM_MIN_HEIGHT) as f32;
        let header = self
            .list_header
            .get()
            .map_or(0.0, |bounds| f32::from(bounds.size.height));
        let viewport = self
            .list_frame
            .get()
            .map_or(EXAMPLE_HEIGHT, |bounds| f32::from(bounds.size.height));
        let extent = (header + item_height * self.items.len() as f32 - viewport).max(0.0);
        let offset = match self.list_scroll.position() {
            Some(position) if position.item == 0 => f32::from(position.offset),
            Some(position) => {
                header + item_height * position.item as f32 + f32::from(position.offset)
            }
            None => 0.0,
        };
        (offset.min(extent), extent)
    }
}

/// `ParallaxView` with a `cliff.jpg` `Image`: the image is arranged
/// `VerticalShift` taller than the view (widened by the same ratio) and moved up
/// by `Min(MaxRatio, shift / extent) * offset` (the clamped, relative case).
fn parallax(frame: &BoundsProbe, offset: f32, extent: f32) -> impl IntoElement {
    let path = media("cliff.jpg");
    let aspect = image_size(&path).map_or(1.5, |(w, h)| w as f32 / h.max(1) as f32);
    let (width, height) = frame.get().map_or((0.0, EXAMPLE_HEIGHT), |bounds| {
        (f32::from(bounds.size.width), f32::from(bounds.size.height))
    });
    let image_height = height + VERTICAL_SHIFT;
    let image_width = image_height * aspect;
    // HorizontalAlignment="Stretch": a narrower child is centered.
    let left = if image_width < width {
        (width - image_width) / 2.0
    } else {
        0.0
    };
    let shift = if extent > 0.0 {
        (VERTICAL_SHIFT / extent).min(MAX_RATIO) * offset
    } else {
        0.0
    };
    let shift = shift.min(VERTICAL_SHIFT.min(MAX_RATIO * extent));
    div()
        .absolute()
        .inset_0()
        .overflow_hidden()
        .child(
            img(path)
                .absolute()
                .left(px(left))
                .top(px(-shift))
                .w(px(image_width))
                .h(px(image_height))
                .object_fit(ObjectFit::Contain),
        )
        .child(frame.layer())
}

/// The 28 px white `TextBlock` with `MaxWidth="280"`.
fn caption(content: &'static str, window: &Window, cx: &App) -> impl IntoElement {
    let spec = TextSpec::ramp(active_theme(cx), TypeRamp::Body).with_size(28.0);
    div()
        .max_w(px(280.0))
        .font(spec.font())
        .text_size(spec.size)
        .line_height(spec.line_height(window))
        .text_color(hsla(named("White")))
        .text_center()
        .child(content)
}

impl Render for ParallaxViewPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = active_theme(cx).clone();
        let source = include_str!("parallax_view.rs");

        let (list_offset, list_extent) = self.list_offset(cx);
        let items = self.items.clone();
        let item_foreground = theme.color(keys::SYSTEM_CONTROL_FOREGROUND_ALT_HIGH_BRUSH);
        let header_probe = self.list_header.clone();
        let list = ListView::new("listView", items.len(), move |ix, _, _| {
            div()
                .text_color(hsla(item_foreground))
                .child(items[ix].clone())
                .into_any_element()
        })
        .item_label({
            let items = self.items.clone();
            move |ix| items[ix].clone().into()
        })
        .header(move |window, cx| {
            div()
                .relative()
                .w_full()
                .flex()
                .justify_center()
                .child(caption(
                    "Scroll the list to see parallaxing of image",
                    window,
                    cx,
                ))
                .child(header_probe.layer())
                .into_any_element()
        })
        .accessibility_label("all samples")
        .track_scroll(&self.list_scroll)
        // Background="#80000000".
        .bg(hsla(Color::from_argb(0x8000_0000)))
        .size_full();
        let list_example = div()
            .id("parallax-list")
            .relative()
            .w_full()
            .h(px(EXAMPLE_HEIGHT))
            .on_scroll(cx.listener(|_, _, _, cx| cx.notify()))
            .on_mouse_move(cx.listener(|_, _, _, cx| cx.notify()))
            .child(parallax(&self.list_frame, list_offset, list_extent))
            .child(list);

        let scroll_offset = self.scroll_view.vertical_offset();
        let scroll_extent = self.scroll_view.scrollable_height();
        let scroll_example = div()
            .id("parallax-scroll")
            .relative()
            .w_full()
            .h(px(EXAMPLE_HEIGHT))
            .on_scroll(cx.listener(|_, _, _, cx| cx.notify()))
            .on_mouse_move(cx.listener(|_, _, _, cx| cx.notify()))
            .child(parallax(&self.scroll_frame, scroll_offset, scroll_extent))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .justify_center()
                    .child(caption(
                        "Scroll the rectangles to see parallaxing of image",
                        window,
                        cx,
                    )),
            )
            .child(
                ScrollView::new("scrollView")
                    .track_scroll(&self.scroll_view)
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left_0()
                    .w(px(150.0))
                    .child(
                        div().flex().flex_col().children(
                            RECTANGLES
                                .iter()
                                .map(|color| div().h(px(150.0)).bg(hsla(named(color)))),
                        ),
                    ),
            );

        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "Example1",
                    sample_definition!("ParallaxView/ParallaxViewParallaxListview.txt"),
                )
                .example(list_example)
                .source(source),
            )
            .child(
                ControlExample::new(
                    "Example2",
                    sample_definition!("ParallaxView/ParallaxViewParallaxScrollview.txt"),
                )
                .example(scroll_example)
                .source(source),
            )
    }
}
