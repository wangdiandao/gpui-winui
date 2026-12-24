//! Port of WinUI-Gallery `Samples/AnnotatedScrollBar/AnnotatedScrollBarPage.xaml`.
//!
//! The `ItemsRepeater` with a `UniformGridLayout` is laid out as a wrapping row of tiles.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, SharedString, Styled,
    Window, div, px, rgb,
};
use gpui_winui::{
    AnnotatedScrollBar, AnnotatedScrollBarLabel, ScrollBarVisibility, ScrollView, ScrollViewHandle,
    Slider,
};

use crate::{control_example::ControlExample, sample_definition};

const AZURE_COUNT: usize = 32;
const CRIMSON_COUNT: usize = 50;
const CYAN_COUNT: usize = 8;
const FUCHSIA_COUNT: usize = 70;
const GOLD_COUNT: usize = 90;
const ITEM_WIDTH: f32 = 120.0;
const ITEM_HEIGHT: f32 = 90.0;
/// `MaxHeight="500"` of the scroll bar, also the slider's `Maximum` and `Value`.
const MAX_HEIGHT: f64 = 500.0;

/// The `Microsoft.UI.Colors` the page fills its collection with, and `LightGray`.
const AZURE: u32 = 0xF0FFFF;
const CRIMSON: u32 = 0xDC143C;
const CYAN: u32 = 0x00FFFF;
const FUCHSIA: u32 = 0xFF00FF;
const GOLD: u32 = 0xFFD700;
const LIGHT_GRAY: u32 = 0xD3D3D3;

const GROUPS: [(&str, usize, u32); 5] = [
    ("Azure", AZURE_COUNT, AZURE),
    ("Crimson", CRIMSON_COUNT, CRIMSON),
    ("Cyan", CYAN_COUNT, CYAN),
    ("Fuchsia", FUCHSIA_COUNT, FUCHSIA),
    ("Gold", GOLD_COUNT, GOLD),
];

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| AnnotatedScrollBarPage {
        scroll: ScrollViewHandle::new(),
        max_height: MAX_HEIGHT,
    })
    .into()
}

struct AnnotatedScrollBarPage {
    scroll: ScrollViewHandle,
    max_height: f64,
}

/// `GetItemsPerRow`: the repeater is the viewport minus its `Margin="2"`.
fn items_per_row(scroll: &ScrollViewHandle) -> usize {
    let width = scroll.viewport_size().width - 4.0;
    if width <= 0.0 {
        1
    } else {
        ((width / ITEM_WIDTH) as usize).max(1)
    }
}

fn offset_of_item(index: usize, per_row: usize) -> f32 {
    ITEM_HEIGHT * (index / per_row) as f32
}

fn item_color(index: usize) -> &'static str {
    let mut start = 0;
    for (name, count, _) in GROUPS {
        if index < start + count {
            return name;
        }
        start += count;
    }
    GROUPS[GROUPS.len() - 1].0
}

/// `GetOffsetLabel`.
fn offset_label(offset: f32, per_row: usize) -> SharedString {
    let mut end = 0;
    for (index, (_, count, _)) in GROUPS.iter().enumerate() {
        end += count;
        if index + 1 == GROUPS.len() || offset <= offset_of_item(end - 1, per_row) {
            return item_color(end - 1).into();
        }
    }
    item_color(end).into()
}

impl Render for AnnotatedScrollBarPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let per_row = items_per_row(&self.scroll);
        // PopulateLabelCollection.
        let mut start = 0;
        let labels: Vec<_> = GROUPS
            .iter()
            .map(|(name, count, _)| {
                let label = AnnotatedScrollBarLabel::new(*name, offset_of_item(start, per_row));
                start += count;
                label
            })
            .collect();
        let tiles = GROUPS.iter().flat_map(|(_, count, color)| {
            (0..*count).map(move |_| {
                // Grid Width="112" Height="82" Margin="4" CornerRadius="4".
                div()
                    .m(px(4.0))
                    .w(px(112.0))
                    .h(px(82.0))
                    .rounded(px(4.0))
                    .bg(rgb(*color))
            })
        });
        div().flex().flex_col().child(
            ControlExample::new(
                "annotated-scroll-bar-1",
                sample_definition!("AnnotatedScrollBar/AnnotatedscrollbarLinkedScrollview.txt"),
            )
            .example(
                div()
                    .flex()
                    .flex_row()
                    .w_full()
                    .child(
                        ScrollView::new("scrollView")
                            .track_scroll(&self.scroll)
                            .flex_1()
                            .max_w(px(800.0))
                            .max_h(px(500.0))
                            .h(px(500.0))
                            .background(gpui_winui::theme::Brush::Solid(
                                gpui_winui::theme::Color::from_argb(0xFF00_0000 | LIGHT_GRAY),
                            ))
                            .vertical_scroll_bar_visibility(ScrollBarVisibility::Hidden)
                            .child(
                                div()
                                    .m(px(2.0))
                                    .flex()
                                    .flex_row()
                                    .flex_wrap()
                                    .children(tiles),
                            ),
                    )
                    .child(
                        div()
                            .ml(px(4.0))
                            .mr(px(48.0))
                            .max_h(px(self.max_height as f32))
                            .h(px(500.0))
                            .child(
                                AnnotatedScrollBar::new("annotatedScrollBar", &self.scroll)
                                    .labels(labels)
                                    .on_detail_label_requested(move |offset, _, _| {
                                        Some(offset_label(offset, per_row))
                                    }),
                            ),
                    ),
            )
            .options(
                div()
                    .min_w(px(200.0))
                    .flex()
                    .flex_col()
                    // Upstream clips this line at the options pane's MaxWidth="320".
                    .child(div().whitespace_normal().child(
                        "Changing the AnnotatedScrollBar height refreshes its Labels layout.",
                    ))
                    .child(
                        Slider::new("AnnotatedScrollBarMaxHeightSlider")
                            .mt(px(10.0))
                            .header("AnnotatedScrollBar maximum height:")
                            .range(100.0, MAX_HEIGHT)
                            .value(self.max_height)
                            .on_change(move |value, _, cx| {
                                // AnnotatedScrollBarMaxHeightSlider_ValueChanged:
                                // annotatedScrollBar.MaxHeight = slider.Value.
                                entity.update(cx, |page, cx| {
                                    page.max_height = value;
                                    cx.notify();
                                })
                            }),
                    ),
            )
            .source(include_str!("annotated_scroll_bar.rs")),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offset_labels_follow_the_color_groups() {
        assert_eq!(offset_label(0.0, 5), "Azure");
        // Crimson starts at item 32 → row 6 with five per row.
        assert_eq!(offset_label(offset_of_item(40, 5), 5), "Crimson");
        assert_eq!(offset_label(1.0e9, 5), "Gold");
    }
}
