//! `ScrollView`.
//!
//! Port of `DefaultScrollViewStyle` in `controls/dev/ScrollView/ScrollView.xaml`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`) and `ScrollView.cpp`. The
//! template is the `ScrollViewer` layout around a `ScrollPresenter`: overlaid scroll bars
//! inside `ScrollViewScrollBarsMargin`, a corner separator, and `CornerRadius` from
//! `ControlCornerRadius`. Differences from `ScrollViewer` follow `ScrollView.cpp`: arrow
//! keys scroll 15% of the viewport with animation, scroll-bar arrows step an eighth of
//! the viewport (`ScrollBarController`), and `ContentOrientation` decides which axes the
//! content is measured against.

use gpui::{
    AnyElement, App, ElementId, IntoElement, ParentElement, Refineable, RenderOnce,
    StyleRefinement, Styled, Window,
};
use gpui_winui_core::theme;
use gpui_winui_theme::{Brush, Thickness, keys};

use super::{
    handle::ScrollViewHandle,
    scroll_viewer::{Host, HostConfig, LineStep, ScrollBarVisibility, ScrollMode, ZoomMode},
};
use crate::common::style::StyleExt;

/// `ScrollView::OnKeyDown`'s `smallScrollProportion`.
const SMALL_SCROLL_PROPORTION: f32 = 0.15;
/// `ScrollBarController::s_defaultViewportToSmallChangeRatio`.
const VIEWPORT_TO_SMALL_CHANGE_RATIO: f32 = 8.0;

/// `ScrollingContentOrientation`: the axes along which the content is not constrained.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ContentOrientation {
    /// The content is as wide as the viewport and scrolls vertically.
    #[default]
    Vertical,
    /// The content is as tall as the viewport and scrolls horizontally.
    Horizontal,
    /// The content is unconstrained and scrolls both ways.
    None,
    /// The content is constrained on both axes.
    Both,
}

/// A WinUI `ScrollView`: content that scrolls inside a viewport, with animated keyboard
/// and programmatic scrolls and a content orientation.
///
/// ```
/// use gpui::{div, prelude::*};
/// use gpui_winui_controls::scrolling::{ScrollView, ScrollViewHandle};
///
/// // Keep the handle in the view that renders the scroll view.
/// let handle = ScrollViewHandle::new();
/// let page = ScrollView::new("page")
///     .track_scroll(&handle)
///     .size_full()
///     .child(div().child("Content"));
/// ```
#[derive(IntoElement)]
pub struct ScrollView {
    host: Host,
    orientation: ContentOrientation,
    horizontal_visibility: ScrollBarVisibility,
    vertical_visibility: ScrollBarVisibility,
}

impl ScrollView {
    /// A `ScrollView` with the default style: vertical content orientation and
    /// `Auto` scroll bars.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            host: Host {
                id: id.into(),
                handle: None,
                config: HostConfig {
                    horizontal_visibility: ScrollBarVisibility::Auto,
                    vertical_visibility: ScrollBarVisibility::Auto,
                    horizontal_mode: ScrollMode::Auto,
                    vertical_mode: ScrollMode::Auto,
                    zoom_mode: ZoomMode::Disabled,
                    tab_stop: false,
                    line_step: LineStep::Proportion(SMALL_SCROLL_PROPORTION),
                    bar_step: LineStep::Proportion(1.0 / VIEWPORT_TO_SMALL_CHANGE_RATIO),
                    animate_keys: true,
                    bar_margin: keys::SCROLL_VIEW_SCROLL_BARS_MARGIN,
                    separator: keys::SCROLL_VIEW_SCROLL_BARS_SEPARATOR_BACKGROUND,
                    corner_radius: Default::default(),
                    background: None,
                    padding: Thickness::default(),
                },
                style: StyleRefinement::default(),
                children: Vec::new(),
                accessibility_label: None,
            },
            orientation: ContentOrientation::Vertical,
            horizontal_visibility: ScrollBarVisibility::Auto,
            vertical_visibility: ScrollBarVisibility::Auto,
        }
    }

    /// Uses `handle` for offsets, zoom, and programmatic scrolls (`ScrollTo`,
    /// `ScrollBy`, `ZoomTo`, `AddScrollVelocity`). Without it the view retains its own
    /// position.
    pub fn track_scroll(mut self, handle: &ScrollViewHandle) -> Self {
        self.host.handle = Some(handle.clone());
        self
    }

    /// Sets `ContentOrientation`.
    pub fn content_orientation(mut self, orientation: ContentOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Sets `HorizontalScrollBarVisibility` (`Auto`, `Visible`, or `Hidden`).
    pub fn horizontal_scroll_bar_visibility(mut self, visibility: ScrollBarVisibility) -> Self {
        self.horizontal_visibility = visibility;
        self
    }

    /// Sets `VerticalScrollBarVisibility` (`Auto`, `Visible`, or `Hidden`).
    pub fn vertical_scroll_bar_visibility(mut self, visibility: ScrollBarVisibility) -> Self {
        self.vertical_visibility = visibility;
        self
    }

    /// Sets `HorizontalScrollMode`.
    pub fn horizontal_scroll_mode(mut self, mode: ScrollMode) -> Self {
        self.host.config.horizontal_mode = mode;
        self
    }

    /// Sets `VerticalScrollMode`.
    pub fn vertical_scroll_mode(mut self, mode: ScrollMode) -> Self {
        self.host.config.vertical_mode = mode;
        self
    }

    /// Sets `ZoomMode`.
    pub fn zoom_mode(mut self, mode: ZoomMode) -> Self {
        self.host.config.zoom_mode = mode;
        self
    }

    /// Sets `IsTabStop`.
    pub fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.host.config.tab_stop = tab_stop;
        self
    }

    /// Sets `Background`.
    pub fn background(mut self, background: Brush) -> Self {
        self.host.config.background = Some(background);
        self
    }

    /// Sets `Padding`.
    pub fn padding(mut self, padding: Thickness) -> Self {
        self.host.config.padding = padding;
        self
    }

    /// Sets the accessible name (`AutomationProperties.Name`).
    pub fn accessibility_label(mut self, label: impl Into<gpui::SharedString>) -> Self {
        self.host.accessibility_label = Some(label.into());
        self
    }
}

impl ParentElement for ScrollView {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.host.children.extend(elements);
    }
}

impl Styled for ScrollView {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.host.style
    }
}

impl RenderOnce for ScrollView {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let style = theme.control_style("ScrollView", None);
        self.host.config.corner_radius = style.corner_radius("CornerRadius").unwrap_or_default();
        let (constrain_x, constrain_y) = match self.orientation {
            ContentOrientation::Vertical => (true, false),
            ContentOrientation::Horizontal => (false, true),
            ContentOrientation::None => (false, false),
            ContentOrientation::Both => (true, true),
        };
        let axis = |constrained: bool, visibility: ScrollBarVisibility| {
            if constrained {
                ScrollBarVisibility::Disabled
            } else {
                visibility
            }
        };
        self.host.config.horizontal_visibility = axis(constrain_x, self.horizontal_visibility);
        self.host.config.vertical_visibility = axis(constrain_y, self.vertical_visibility);
        // The CornerRadius setter, under any style the application set.
        let radius = self.host.config.corner_radius;
        let mut base = gpui::div()
            .rounded_tl(gpui::px(radius.top_left))
            .rounded_tr(gpui::px(radius.top_right))
            .rounded_br(gpui::px(radius.bottom_right))
            .rounded_bl(gpui::px(radius.bottom_left));
        base.style().refine(&self.host.style);
        self.host.style = base.style().clone();
        self.host.render(window, cx)
    }
}
