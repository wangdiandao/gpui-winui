//! `ScrollViewer`.
//!
//! Port of `DefaultScrollViewerStyle` in
//! `controls/dev/CommonStyles/ScrollViewer_themeresources.xaml` (microsoft-ui-xaml
//! `winui3/release/2.5.4-experimental`) and the in-box `ScrollViewer_Partial.cpp`.
//! The template stacks a `ScrollContentPresenter` spanning the whole control with a
//! vertical `ScrollBar` in the right column and a horizontal one in the bottom row, each
//! inside a `Grid` with `ScrollViewerScrollBarMargin` padding, and a separator in the
//! corner. Scroll bars overlay the content.
//!
//! `ScrollingIndicatorStates` start at `NoIndicator`; moving the mouse over the control or
//! scrolling switches to `MouseIndicator`, and the indicators fade out again
//! `ScrollBarContractDelay` after the last activity, unless the pointer is over a bar or
//! a bar is being dragged.
//!
//! `ZoomMode`: GPUI cannot scale an arbitrary element tree, so the control keeps
//! `ZoomFactor` in its [`ScrollViewHandle`] (Ctrl + wheel changes it when zooming is
//! enabled) and the content sizes itself from [`ScrollViewHandle::zoom_factor`].

use std::time::Duration;

use gpui::{
    AnyElement, App, Bounds, ElementId, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, Pixels, RenderOnce, ScrollDelta, ScrollEvent, StatefulInteractiveElement,
    StyleRefinement, Styled, Task, Window, canvas, div, point, prelude::FluentBuilder as _, px,
};
use gpui_winui_core::{focus::paint_focus_visual, theme, visual_state::duration};
use gpui_winui_theme::{Brush, CornerRadius, ResourceKey, Theme, Thickness, keys};

use super::{
    handle::ScrollViewHandle,
    scroll_bar::{ScrollBar, ScrollBarInput, ScrollingIndicatorMode},
};
use crate::common::{
    bring_into_view::focus_into_view_probes,
    pointer::{keyboard_focused, retained_focus},
    wheel::contain_wheel,
};

/// `ScrollViewerLineDelta` (`ScrollContentPresenter_Partial.cpp`): the arrow-key and
/// scroll-bar arrow step of a `ScrollViewer`, in pixels.
pub const SCROLL_VIEWER_LINE_DELTA: f32 = 16.0;
/// Ctrl + wheel zoom step per wheel line. DirectManipulation zooms natively; GPUI
/// applies this factor per line of wheel delta.
const WHEEL_ZOOM_STEP: f32 = 1.1;

/// `ScrollBarVisibility`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ScrollBarVisibility {
    /// The content is not scrollable on this axis and is sized to the viewport.
    Disabled,
    /// The bar appears when the content is larger than the viewport.
    #[default]
    Auto,
    /// The content scrolls but no bar is shown.
    Hidden,
    /// The bar is always shown; it is disabled when the content fits.
    Visible,
}

/// `ScrollMode`: whether user input (wheel, keyboard) scrolls an axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ScrollMode {
    /// User input does not scroll.
    Disabled,
    /// User input scrolls.
    Enabled,
    /// User input scrolls when the content is larger than the viewport.
    #[default]
    Auto,
}

/// `ZoomMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ZoomMode {
    /// Ctrl + wheel does not zoom.
    #[default]
    Disabled,
    /// Ctrl + wheel changes `ZoomFactor`.
    Enabled,
}

/// How arrow keys and the scroll-bar arrows step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum LineStep {
    /// A fixed number of pixels (`ScrollViewer`).
    Pixels(f32),
    /// A fraction of the viewport (`ScrollView`'s `smallScrollProportion`).
    Proportion(f32),
}

/// Everything a host differs in between `ScrollViewer` and `ScrollView`.
pub(crate) struct HostConfig {
    pub horizontal_visibility: ScrollBarVisibility,
    pub vertical_visibility: ScrollBarVisibility,
    pub horizontal_mode: ScrollMode,
    pub vertical_mode: ScrollMode,
    pub zoom_mode: ZoomMode,
    pub tab_stop: bool,
    pub line_step: LineStep,
    pub bar_step: LineStep,
    pub animate_keys: bool,
    pub bar_margin: ResourceKey,
    pub separator: ResourceKey,
    pub corner_radius: CornerRadius,
    pub background: Option<Brush>,
    pub padding: Thickness,
}

#[derive(Default)]
struct HostState {
    showing: bool,
    hide: Option<Task<()>>,
    bars: [ScrollBarInput; 2],
    bounds: Bounds<Pixels>,
}

impl HostState {
    fn keep_showing(&self) -> bool {
        self.bars
            .iter()
            .any(|bar| bar.pointer_over || bar.scrolling_with_mouse)
    }
}

/// `UpdateScrollControllersVisualState`: show the mouse indicators and restart the
/// countdown that hides them.
fn show_indicators(
    state: &gpui::Entity<HostState>,
    delay: Duration,
    window: &mut Window,
    cx: &mut App,
) {
    let entity = state.clone();
    let task = window.spawn(cx, async move |cx| {
        cx.background_executor().timer(delay).await;
        let _ = cx.update(|_, cx| {
            entity.update(cx, |state, cx| {
                if !state.keep_showing() {
                    state.showing = false;
                    cx.notify();
                }
                state.hide = None;
            })
        });
    });
    state.update(cx, |state, cx| {
        if !state.showing {
            state.showing = true;
            cx.notify();
        }
        state.hide = Some(task);
    });
}

/// Forgets the input of bars that are not shown: a bar that disappears while it is hovered
/// or dragged reports nothing more, and would keep the indicators showing.
fn forget_hidden_bars(
    state: &gpui::Entity<HostState>,
    shown: [bool; 2],
    delay: Duration,
    window: &mut Window,
    cx: &mut App,
) {
    let stale =
        |bar: ScrollBarInput, shown: bool| !shown && (bar.pointer_over || bar.scrolling_with_mouse);
    let bars = state.read(cx).bars;
    if !stale(bars[0], shown[0]) && !stale(bars[1], shown[1]) {
        return;
    }
    state.update(cx, |state, _| {
        for (bar, shown) in state.bars.iter_mut().zip(shown) {
            if !shown {
                *bar = ScrollBarInput::default();
            }
        }
    });
    show_indicators(state, delay, window, cx);
}

/// The vertical scroll bar of a `ScrollViewer` whose content scrolls itself (the
/// virtualizing `ItemsStackPanel` of a `ListView`, or a `GridView`'s wrap grid): the bar at
/// the right edge with `ScrollViewerScrollBarMargin`, shown as a mouse indicator while the
/// pointer moves over `root` or uses the bar, and hidden after `ScrollBarContractDelay`
/// (`ScrollBarVisibility="Auto"`: only when there is something to scroll).
#[cfg(feature = "collections")]
pub(crate) fn vertical_scroll_bar_overlay<E, H>(
    root: E,
    id: ElementId,
    handle: &H,
    window: &mut Window,
    cx: &mut App,
) -> E
where
    E: gpui::ParentElement + InteractiveElement + Styled,
    H: gpui_base::ScrollbarHandle + Clone,
{
    scroll_bars_overlay(root, id, handle, None::<&H>, window, cx)
}

/// [`vertical_scroll_bar_overlay`] with a horizontal scroll bar as well: the horizontal
/// bar along the bottom edge, both with `ScrollBarVisibility="Auto"`, and the
/// `ScrollViewerScrollBarSeparatorBackground` corner while both are shown as mouse
/// indicators.
#[cfg(feature = "collections")]
pub(crate) fn scroll_bars_overlay<E, V, H>(
    root: E,
    id: ElementId,
    vertical: &V,
    horizontal: Option<&H>,
    window: &mut Window,
    cx: &mut App,
) -> E
where
    E: gpui::ParentElement + InteractiveElement + Styled,
    V: gpui_base::ScrollbarHandle + Clone,
    H: gpui_base::ScrollbarHandle + Clone,
{
    let theme = theme(cx).clone();
    let state =
        window.use_keyed_state((id.clone(), "scroll-host"), cx, |_, _| HostState::default());
    let delay = duration(&theme, keys::SCROLL_BAR_CONTRACT_DELAY);
    let scrollable_y =
        f32::from(vertical.content_size().height - vertical.viewport_bounds().size.height);
    let scrollable_x = horizontal.map_or(0.0, |handle| {
        f32::from(handle.content_size().width - handle.viewport_bounds().size.width)
    });
    let show_vertical = scrollable_y > 0.0;
    let show_horizontal = scrollable_x > 0.0;
    forget_hidden_bars(&state, [show_vertical, show_horizontal], delay, window, cx);
    let root = contain_wheel(root.relative(), vertical);
    if !show_vertical && !show_horizontal {
        return root;
    }
    let indicator = if state.read(cx).showing {
        ScrollingIndicatorMode::MouseIndicator
    } else {
        ScrollingIndicatorMode::None
    };
    let margin = theme.thickness(keys::SCROLL_VIEWER_SCROLL_BAR_MARGIN);
    let bar_size = theme.double(keys::SCROLL_BAR_SIZE) as f32;
    let column = bar_size + margin.left + margin.right;
    let row = bar_size + margin.top + margin.bottom;
    let bar_input = |index: usize| {
        let input_state = state.clone();
        move |input: ScrollBarInput, window: &mut Window, cx: &mut App| {
            let released = input_state.update(cx, |host, _| {
                let was = host.bars[index].scrolling_with_mouse;
                host.bars[index] = input;
                was && !input.scrolling_with_mouse
            });
            if released || !input.pointer_over {
                show_indicators(&input_state, delay, window, cx);
            }
        }
    };
    let move_state = state.clone();
    let scroll_state = state.clone();
    let mut root = root
        .on_mouse_move(move |_, window, cx| show_indicators(&move_state, delay, window, cx))
        .on_scroll(move |_, window, cx| show_indicators(&scroll_state, delay, window, cx));
    if show_vertical {
        let bar = ScrollBar::vertical((id.clone(), "VerticalScrollBar"), vertical)
            .indicator_mode(indicator)
            .small_change(SCROLL_VIEWER_LINE_DELTA)
            .on_input(bar_input(0));
        root = root.child(
            div()
                .absolute()
                .top_0()
                .right_0()
                .when(show_horizontal, |el| el.bottom(px(row)))
                .when(!show_horizontal, |el| el.bottom_0())
                .w(px(column))
                .pl(px(margin.left))
                .pt(px(margin.top))
                .pr(px(margin.right))
                .pb(px(margin.bottom))
                .flex()
                .justify_end()
                .child(bar),
        );
    }
    if let Some(handle) = horizontal.filter(|_| show_horizontal) {
        let bar = ScrollBar::horizontal((id.clone(), "HorizontalScrollBar"), handle)
            .indicator_mode(indicator)
            .small_change(SCROLL_VIEWER_LINE_DELTA)
            .on_input(bar_input(1));
        root = root.child(
            div()
                .absolute()
                .left_0()
                .bottom_0()
                .h(px(row))
                .when(show_vertical, |el| el.right(px(column)))
                .when(!show_vertical, |el| el.right_0())
                .pl(px(margin.left))
                .pt(px(margin.top))
                .pr(px(margin.right))
                .pb(px(margin.bottom))
                .child(bar),
        );
    }
    if show_vertical && show_horizontal && indicator == ScrollingIndicatorMode::MouseIndicator {
        // ScrollBarSeparator in the corner cell.
        root = root.child(
            div()
                .absolute()
                .right_0()
                .bottom_0()
                .w(px(column))
                .h(px(row))
                .bg(gpui_winui_core::paint::hsla(
                    theme.color(keys::SCROLL_VIEWER_SCROLL_BAR_SEPARATOR_BACKGROUND),
                )),
        );
    }
    root
}

/// The shared engine of `ScrollViewer` and `ScrollView`.
pub(crate) struct Host {
    pub id: ElementId,
    /// The application's handle; without one the host retains its own.
    pub handle: Option<ScrollViewHandle>,
    pub config: HostConfig,
    pub style: StyleRefinement,
    pub children: Vec<AnyElement>,
    pub accessibility_label: Option<gpui::SharedString>,
}

impl Host {
    pub fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
        let theme = theme(cx).clone();
        let Host {
            id,
            handle,
            config,
            style,
            children,
            accessibility_label,
        } = self;
        let handle = handle.unwrap_or_else(|| {
            window
                .use_keyed_state((id.clone(), "handle"), cx, |_, _| ScrollViewHandle::new())
                .read(cx)
                .clone()
        });
        let state =
            window.use_keyed_state((id.clone(), "scroll-host"), cx, |_, _| HostState::default());
        let focus = retained_focus((id.clone(), "focus"), window, cx);
        let delay = duration(&theme, keys::SCROLL_BAR_CONTRACT_DELAY);

        // Programmatic scrolls and view changes.
        if handle.tick(std::time::Instant::now()) {
            window.request_animation_frame();
        }
        if handle.take_view_changed() {
            show_indicators(&state, delay, window, cx);
        }

        let scrollable = handle.scrollable_size();
        let computed = |visibility: ScrollBarVisibility, extent: f32| match visibility {
            ScrollBarVisibility::Visible => true,
            ScrollBarVisibility::Auto => extent > 0.0,
            ScrollBarVisibility::Hidden | ScrollBarVisibility::Disabled => false,
        };
        let show_vertical = computed(config.vertical_visibility, scrollable.height);
        let show_horizontal = computed(config.horizontal_visibility, scrollable.width);
        forget_hidden_bars(&state, [show_vertical, show_horizontal], delay, window, cx);
        let scrolls = |visibility: ScrollBarVisibility, mode: ScrollMode| {
            visibility != ScrollBarVisibility::Disabled && mode != ScrollMode::Disabled
        };
        let scroll_x = scrolls(config.horizontal_visibility, config.horizontal_mode);
        let scroll_y = scrolls(config.vertical_visibility, config.vertical_mode);

        let indicator = if state.read(cx).showing {
            ScrollingIndicatorMode::MouseIndicator
        } else {
            ScrollingIndicatorMode::None
        };
        let margin = theme.thickness(config.bar_margin);
        let bar_size = theme.double(keys::SCROLL_BAR_SIZE) as f32;
        let row = bar_size + margin.top + margin.bottom;
        let column = bar_size + margin.left + margin.right;
        let line = |viewport: f32| match config.bar_step {
            LineStep::Pixels(step) => step,
            LineStep::Proportion(proportion) => (viewport * proportion).max(1.0),
        };
        let viewport = handle.viewport_size();

        let bar_input = |index: usize, state: &gpui::Entity<HostState>| {
            let state = state.clone();
            move |input: ScrollBarInput, window: &mut Window, cx: &mut App| {
                let released = state.update(cx, |host, _| {
                    let was = host.bars[index].scrolling_with_mouse;
                    host.bars[index] = input;
                    was && !input.scrolling_with_mouse
                });
                if released || !input.pointer_over {
                    show_indicators(&state, delay, window, cx);
                }
            }
        };

        // ScrollContentPresenter.
        let mut presenter = div()
            .id((id.clone(), "presenter"))
            .size_full()
            .flex()
            .flex_col()
            .pl(px(config.padding.left))
            .pt(px(config.padding.top))
            .pr(px(config.padding.right))
            .pb(px(config.padding.bottom))
            .track_scroll(handle.scroll_handle());
        presenter = match (scroll_x, scroll_y) {
            (true, true) => presenter.overflow_scroll(),
            (true, false) => presenter
                .overflow_x_scroll()
                .overflow_y_hidden()
                // The vertical wheel scrolls the viewer around this one.
                .restrict_scroll_to_axis(),
            (false, true) => presenter.overflow_y_scroll().overflow_x_hidden(),
            (false, false) => presenter.overflow_hidden(),
        };
        // HorizontalContentAlignment="Left": with horizontal scrolling the content keeps
        // its own width; otherwise it is measured with the viewport width.
        let content = div()
            .flex()
            .flex_col()
            .flex_none()
            .when(!scroll_x, |el| el.w_full())
            .when(scroll_x, |el| el.min_w_full())
            .when(!scroll_y, |el| el.h_full())
            .children(children);
        presenter = presenter
            .when(scroll_x, |el| el.items_start())
            .child(content);

        let (before_content, after_content) = focus_into_view_probes(
            (id.clone(), "bring-into-view"),
            &handle,
            point(scroll_x, scroll_y),
            window,
            cx,
        );
        let mut base = div();
        *base.style() = style;
        let mut root = base
            .id(id.clone())
            .relative()
            .overflow_hidden()
            .when_some(config.background.clone(), |el, background| {
                el.bg(gpui_winui_core::paint::background(&background))
            })
            .child(before_content);
        root = contain_wheel(root, &handle)
            .child(presenter)
            .child(after_content);
        if let Some(label) = accessibility_label {
            root = root.role(gpui::Role::ScrollView).aria_label(label);
        }

        if show_vertical {
            let vertical = ScrollBar::vertical((id.clone(), "VerticalScrollBar"), &handle)
                .indicator_mode(indicator)
                .disabled(scrollable.height <= 0.0)
                .small_change(line(viewport.height))
                .on_input(bar_input(0, &state));
            root = root.child(
                div()
                    .absolute()
                    .top_0()
                    .right_0()
                    .w(px(column))
                    .when(show_horizontal, |el| el.bottom(px(row)))
                    .when(!show_horizontal, |el| el.bottom_0())
                    .pl(px(margin.left))
                    .pt(px(margin.top))
                    .pr(px(margin.right))
                    .pb(px(margin.bottom))
                    .flex()
                    .justify_end()
                    .child(vertical),
            );
        }
        if show_horizontal {
            let horizontal = ScrollBar::horizontal((id.clone(), "HorizontalScrollBar"), &handle)
                .indicator_mode(indicator)
                .disabled(scrollable.width <= 0.0)
                .small_change(line(viewport.width))
                .on_input(bar_input(1, &state));
            root = root.child(
                div()
                    .absolute()
                    .left_0()
                    .bottom_0()
                    .h(px(row))
                    .when(show_vertical, |el| el.right(px(column)))
                    .when(!show_vertical, |el| el.right_0())
                    .pl(px(margin.left))
                    .pt(px(margin.top))
                    .pr(px(margin.right))
                    .pb(px(margin.bottom))
                    .child(horizontal),
            );
        }
        if show_vertical && show_horizontal && indicator == ScrollingIndicatorMode::MouseIndicator {
            // ScrollBarSeparator in the corner cell.
            let separator = theme.color(config.separator);
            root = root.child(
                div()
                    .absolute()
                    .right_0()
                    .bottom_0()
                    .w(px(column))
                    .h(px(row))
                    .bg(gpui_winui_core::paint::hsla(separator)),
            );
        }

        // Focus visual, wheel zoom, and bounds.
        let focused = config.tab_stop && keyboard_focused(&focus, window);
        let zoom_handle = handle.clone();
        let zoom_enabled = config.zoom_mode == ZoomMode::Enabled;
        let radius = config.corner_radius;
        let overlay_theme: Theme = theme.clone();
        let bounds_state = state.clone();
        root = root.child(
            canvas(
                move |bounds, _, cx| {
                    bounds_state.update(cx, |state, _| state.bounds = bounds);
                    bounds
                },
                move |bounds, _, window, _| {
                    if focused {
                        paint_focus_visual(
                            bounds,
                            radius,
                            Thickness::default(),
                            &overlay_theme,
                            window,
                        );
                    }
                    if zoom_enabled {
                        let handle = zoom_handle.clone();
                        window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
                            if phase.capture()
                                && event.modifiers.control
                                && bounds.contains(&event.position)
                            {
                                let lines = match event.delta {
                                    ScrollDelta::Lines(delta) => delta.y,
                                    ScrollDelta::Pixels(delta) => f32::from(delta.y) / 120.0 * 3.0,
                                };
                                let factor = handle.zoom_factor() * WHEEL_ZOOM_STEP.powf(lines);
                                let center = point(
                                    f32::from(event.position.x - bounds.origin.x),
                                    f32::from(event.position.y - bounds.origin.y),
                                );
                                handle.zoom_to(factor, Some(center), window);
                                cx.stop_propagation();
                            }
                        });
                    }
                },
            )
            .absolute()
            .inset_0()
            .size_full(),
        );

        // Pointer activity shows the indicators.
        let move_state = state.clone();
        root = root.on_mouse_move(move |_, window, cx| {
            show_indicators(&move_state, delay, window, cx);
        });

        // Keyboard: ScrollViewer::ScrollInDirection / ScrollView::DoScrollForKey.
        let key_handle = handle.clone();
        let key_focus = focus.clone();
        let line_step = config.line_step;
        let animate = config.animate_keys;
        root = root.on_key_down(move |event: &KeyDownEvent, window, cx| {
            if !key_focus.contains_focused(window, cx) {
                return;
            }
            let viewport = key_handle.viewport_size();
            let scrollable = key_handle.scrollable_size();
            let offset = key_handle.offset();
            let line_x = match line_step {
                LineStep::Pixels(step) => step,
                LineStep::Proportion(p) => viewport.width * p,
            };
            let line_y = match line_step {
                LineStep::Pixels(step) => step,
                LineStep::Proportion(p) => viewport.height * p,
            };
            let target = match event.keystroke.key.as_str() {
                "up" if scroll_y => point(offset.x, offset.y - line_y),
                "down" if scroll_y => point(offset.x, offset.y + line_y),
                "left" if scroll_x => point(offset.x - line_x, offset.y),
                "right" if scroll_x => point(offset.x + line_x, offset.y),
                "pageup" if scroll_y => point(offset.x, offset.y - viewport.height),
                "pagedown" if scroll_y => point(offset.x, offset.y + viewport.height),
                "home" if scroll_y => point(offset.x, 0.0),
                "end" if scroll_y => point(offset.x, scrollable.height),
                _ => return,
            };
            let mode = if animate {
                super::handle::ScrollingAnimationMode::Auto
            } else {
                super::handle::ScrollingAnimationMode::Disabled
            };
            key_handle.scroll_to(target.x, target.y, mode, window, cx);
            cx.stop_propagation();
        });

        if config.tab_stop {
            root = root.track_focus(&focus.tab_stop(true));
        } else {
            root = root.track_focus(&focus);
        }
        root
    }
}

/// A WinUI `ScrollViewer`: content that scrolls inside a viewport, with WinUI scroll bars.
///
/// The viewer keeps its scroll position under its id. Pass a [`ScrollViewHandle`] to
/// [`track_scroll`](Self::track_scroll) to read or change the position.
///
/// ```
/// use gpui::{div, prelude::*};
/// use gpui_winui_controls::scrolling::{ScrollViewHandle, ScrollViewer};
///
/// // Keep the handle in the view that renders the viewer.
/// let handle = ScrollViewHandle::new();
/// let page = ScrollViewer::new("page")
///     .track_scroll(&handle)
///     .size_full()
///     .child(div().child("Content"));
/// ```
#[derive(IntoElement)]
pub struct ScrollViewer {
    host: Host,
}

impl ScrollViewer {
    /// A vertically scrolling viewer, as `DefaultScrollViewerStyle` sets up:
    /// `VerticalScrollBarVisibility="Visible"`, horizontal scrolling disabled.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            host: Host {
                id: id.into(),
                handle: None,
                config: HostConfig {
                    horizontal_visibility: ScrollBarVisibility::Disabled,
                    vertical_visibility: ScrollBarVisibility::Visible,
                    horizontal_mode: ScrollMode::Auto,
                    vertical_mode: ScrollMode::Auto,
                    zoom_mode: ZoomMode::Disabled,
                    tab_stop: false,
                    line_step: LineStep::Pixels(SCROLL_VIEWER_LINE_DELTA),
                    bar_step: LineStep::Pixels(SCROLL_VIEWER_LINE_DELTA),
                    animate_keys: false,
                    bar_margin: keys::SCROLL_VIEWER_SCROLL_BAR_MARGIN,
                    separator: keys::SCROLL_VIEWER_SCROLL_BAR_SEPARATOR_BACKGROUND,
                    corner_radius: CornerRadius::default(),
                    background: None,
                    padding: Thickness::default(),
                },
                style: StyleRefinement::default(),
                children: Vec::new(),
                accessibility_label: None,
            },
        }
    }

    /// Uses `handle` for the offsets and zoom factor, so the application can read and
    /// change them (`ChangeView`). Without it the viewer retains its own position.
    pub fn track_scroll(mut self, handle: &ScrollViewHandle) -> Self {
        self.host.handle = Some(handle.clone());
        self
    }

    /// Sets `HorizontalScrollBarVisibility`.
    pub fn horizontal_scroll_bar_visibility(mut self, visibility: ScrollBarVisibility) -> Self {
        self.host.config.horizontal_visibility = visibility;
        self
    }

    /// Sets `VerticalScrollBarVisibility`.
    pub fn vertical_scroll_bar_visibility(mut self, visibility: ScrollBarVisibility) -> Self {
        self.host.config.vertical_visibility = visibility;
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

    /// Sets `IsTabStop`: the viewer takes focus and scrolls with the keyboard.
    pub fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.host.config.tab_stop = tab_stop;
        self
    }

    /// Sets `Padding` around the content.
    pub fn padding(mut self, padding: Thickness) -> Self {
        self.host.config.padding = padding;
        self
    }

    /// Sets `Background`.
    pub fn background(mut self, background: Brush) -> Self {
        self.host.config.background = Some(background);
        self
    }

    /// Sets the accessible name (`AutomationProperties.Name`).
    pub fn accessibility_label(mut self, label: impl Into<gpui::SharedString>) -> Self {
        self.host.accessibility_label = Some(label.into());
        self
    }
}

impl ParentElement for ScrollViewer {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.host.children.extend(elements);
    }
}

impl Styled for ScrollViewer {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.host.style
    }
}

impl RenderOnce for ScrollViewer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.host.render(window, cx)
    }
}
