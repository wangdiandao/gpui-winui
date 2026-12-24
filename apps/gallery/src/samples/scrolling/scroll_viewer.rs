//! Port of WinUI-Gallery `Samples/ScrollViewer/ScrollViewerPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, Entity, IntoElement, ParentElement, Render, SharedString,
    Styled, Window, div, img, px,
};
use gpui_winui::{
    ComboBox, Grid, GridItem, GridLength, HorizontalAlignment, ScrollBarVisibility, ScrollMode,
    ScrollViewHandle, ScrollViewer, Slider, VerticalAlignment, ZoomMode,
};

use crate::{catalog::GALLERY_ROOT, control_example::ControlExample, sample_definition};

/// `cliff.jpg`'s natural size (`Stretch="None"`).
const CLIFF_SIZE: (f32, f32) = (400.0, 266.0);
/// `zoomCombo` items, in `ZoomMode` order.
const ZOOM_MODES: [&str; 2] = ["Disabled", "Enabled"];
/// `hsmCombo`/`vsmCombo` items, in `ScrollMode` order.
const SCROLL_MODES: [&str; 3] = ["Disabled", "Enabled", "Auto"];
/// `hsbvCombo`/`vsbvCombo` items, in `ScrollBarVisibility` order.
const VISIBILITIES: [&str; 4] = ["Disabled", "Auto", "Hidden", "Visible"];

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| {
        let scroll = ScrollViewHandle::new();
        // ScrollViewerControl.ZoomToFactor(4.0f) in the page constructor.
        scroll.set_zoom_factor(4.0);
        ScrollViewerPage {
            scroll,
            // Every ComboBox has SelectedIndex="1".
            zoom_mode: 1,
            horizontal_mode: 1,
            vertical_mode: 1,
            horizontal_visibility: 1,
            vertical_visibility: 1,
        }
    })
    .into()
}

struct ScrollViewerPage {
    scroll: ScrollViewHandle,
    zoom_mode: usize,
    horizontal_mode: usize,
    vertical_mode: usize,
    horizontal_visibility: usize,
    vertical_visibility: usize,
}

fn scroll_mode(index: usize) -> ScrollMode {
    [ScrollMode::Disabled, ScrollMode::Enabled, ScrollMode::Auto][index]
}

fn visibility(index: usize) -> ScrollBarVisibility {
    [
        ScrollBarVisibility::Disabled,
        ScrollBarVisibility::Auto,
        ScrollBarVisibility::Hidden,
        ScrollBarVisibility::Visible,
    ][index]
}

/// A `ComboBox` of the options grid (`HorizontalAlignment="Stretch"`) whose
/// `SelectionChanged` stores the index with `set`.
fn option_combo(
    page: &Entity<ScrollViewerPage>,
    id: &'static str,
    label: &'static str,
    items: &'static [&'static str],
    selected: usize,
    set: fn(&mut ScrollViewerPage, usize),
) -> ComboBox {
    let page = page.clone();
    ComboBox::new(id)
        .accessibility_label(label)
        .stretch(true)
        .items(items.iter().copied())
        .selected_index(Some(selected))
        .on_selection_changed(move |index, _, cx| {
            if let Some(index) = index {
                page.update(cx, |page, cx| {
                    set(page, index);
                    cx.notify();
                })
            }
        })
}

/// A label in the `Auto` column, `VerticalAlignment="Center"`.
fn label(text: &'static str, row: usize, top: f32) -> GridItem {
    GridItem::new(div().mt(px(top)).mr(px(10.0)).child(text))
        .row(row)
        .vertical_alignment(VerticalAlignment::Center)
}

/// A centered section title spanning both columns.
fn title(text: &'static str, row: usize, top: f32, bottom: f32) -> GridItem {
    GridItem::new(
        div()
            .mt(px(top))
            .mb(px(bottom))
            .child(SharedString::from(text)),
    )
    .row(row)
    .column_span(2)
    .horizontal_alignment(HorizontalAlignment::Center)
}

impl Render for ScrollViewerPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let zoom = self.scroll.zoom_factor();
        let (min_zoom, max_zoom) = self.scroll.zoom_range();
        let zoom_enabled = self.zoom_mode == 1;
        let slider_scroll = self.scroll.clone();
        let combo = |id, label, items, selected, set| {
            option_combo(&entity, id, label, items, selected, set)
        };
        let options = Grid::new("ScrollViewerOptions")
            .min_w(px(200.0))
            .columns(GridLength::parse_list("Auto, *"))
            .rows(GridLength::parse_list(
                "Auto, Auto, Auto, Auto, Auto, Auto, Auto, Auto",
            ))
            .item(label("ZoomMode", 0, 0.0))
            .item(
                GridItem::new(combo(
                    "zoomCombo",
                    "zoom mode",
                    &ZOOM_MODES,
                    self.zoom_mode,
                    |page, index| page.zoom_mode = index,
                ))
                .column(1),
            )
            .item(
                GridItem::new(
                    div().mt(px(10.0)).child(
                        Slider::new("ZoomSlider")
                            .header("Zoom")
                            // ZoomModeComboBox_SelectionChanged: IsEnabled = SelectedIndex == 1.
                            .disabled(!zoom_enabled)
                            .range(min_zoom as f64, max_zoom as f64)
                            .value(zoom as f64)
                            .on_change(move |value, window, cx| {
                                // ZoomSlider_ValueChanged: ChangeView(null, null, (float)e.NewValue).
                                slider_scroll.change_view(
                                    None,
                                    None,
                                    Some(value as f32),
                                    false,
                                    window,
                                    cx,
                                );
                                window.refresh();
                            }),
                    ),
                )
                .row(1)
                .column_span(2),
            )
            .item(title("ScrollMode", 2, 12.0, 12.0))
            .item(label("Horizontal", 3, 0.0))
            .item(
                GridItem::new(combo(
                    "hsmCombo",
                    "horizontal scroll mode",
                    &SCROLL_MODES,
                    self.horizontal_mode,
                    |page, index| page.horizontal_mode = index,
                ))
                .row(3)
                .column(1),
            )
            .item(label("Vertical", 4, 8.0))
            .item(
                GridItem::new(div().mt(px(8.0)).child(combo(
                    "vsmCombo",
                    "vertical scroll mode",
                    &SCROLL_MODES,
                    self.vertical_mode,
                    |page, index| page.vertical_mode = index,
                )))
                .row(4)
                .column(1),
            )
            .item(title("ScrollbarVisibility", 5, 20.0, 12.0))
            .item(label("Horizontal", 6, 0.0))
            .item(
                GridItem::new(combo(
                    "hsbvCombo",
                    "horizontal scroll bar visibility",
                    &VISIBILITIES,
                    self.horizontal_visibility,
                    |page, index| page.horizontal_visibility = index,
                ))
                .row(6)
                .column(1),
            )
            .item(label("Vertical", 7, 8.0))
            .item(
                GridItem::new(div().mt(px(8.0)).child(combo(
                    "vsbvCombo",
                    "vertical scroll bar visibility",
                    &VISIBILITIES,
                    self.vertical_visibility,
                    |page, index| page.vertical_visibility = index,
                )))
                .row(7)
                .column(1),
            );
        div().flex().flex_col().child(
            ControlExample::new(
                "scroll-viewer-1",
                sample_definition!("ScrollViewer/ContentInsideScrollviewer.txt"),
            )
            .example(
                ScrollViewer::new("ScrollViewerControl")
                    .track_scroll(&self.scroll)
                    .w(px(400.0))
                    .h(px(266.0))
                    .tab_stop(true)
                    .zoom_mode(if zoom_enabled {
                        ZoomMode::Enabled
                    } else {
                        ZoomMode::Disabled
                    })
                    .horizontal_scroll_mode(scroll_mode(self.horizontal_mode))
                    .vertical_scroll_mode(scroll_mode(self.vertical_mode))
                    .horizontal_scroll_bar_visibility(visibility(self.horizontal_visibility))
                    .vertical_scroll_bar_visibility(visibility(self.vertical_visibility))
                    .child(
                        img(std::path::Path::new(GALLERY_ROOT).join("Assets/SampleMedia/cliff.jpg"))
                            .flex_none()
                            .w(px(CLIFF_SIZE.0 * zoom))
                            .h(px(CLIFF_SIZE.1 * zoom)),
                    ),
            )
            .options(options)
            .source(include_str!("scroll_viewer.rs")),
        )
    }
}
