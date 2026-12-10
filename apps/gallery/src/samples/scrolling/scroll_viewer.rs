//! Port of WinUI-Gallery `Samples/ScrollViewer/ScrollViewerPage.xaml`.
//!
//! Pending: the Options pane (ZoomMode/ScrollMode/ScrollBarVisibility `ComboBox`es and
//! the zoom `Slider`) needs the `ComboBox` and `Slider` ports.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div,
    img, px,
};
use gpui_winui::{ScrollViewHandle, ScrollViewer, ZoomMode};

use crate::{catalog::GALLERY_ROOT, control_example::ControlExample, sample_definition};

/// `cliff.jpg`'s natural size (`Stretch="None"`).
const CLIFF_SIZE: (f32, f32) = (400.0, 266.0);

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| {
        let scroll = ScrollViewHandle::new();
        // ScrollViewerControl.ZoomToFactor(4.0f) in the page constructor.
        scroll.set_zoom_factor(4.0);
        ScrollViewerPage { scroll }
    })
    .into()
}

struct ScrollViewerPage {
    scroll: ScrollViewHandle,
}

impl Render for ScrollViewerPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let zoom = self.scroll.zoom_factor();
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
                    .zoom_mode(ZoomMode::Enabled)
                    // hsbvCombo / vsbvCombo SelectedIndex="1": Auto.
                    .horizontal_scroll_bar_visibility(gpui_winui::ScrollBarVisibility::Auto)
                    .vertical_scroll_bar_visibility(gpui_winui::ScrollBarVisibility::Auto)
                    .child(
                        img(std::path::Path::new(GALLERY_ROOT).join("Assets/SampleMedia/cliff.jpg"))
                            .flex_none()
                            .w(px(CLIFF_SIZE.0 * zoom))
                            .h(px(CLIFF_SIZE.1 * zoom)),
                    ),
            )
            .source(include_str!("scroll_viewer.rs")),
        )
    }
}
