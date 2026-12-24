//! `AnnotatedScrollBar`.
//!
//! Port of the `AnnotatedScrollBar` style in
//! `controls/dev/AnnotatedScrollBar/AnnotatedScrollBar.xaml` and
//! `AnnotatedScrollBar_themeresources.xaml` (microsoft-ui-xaml
//! `winui3/release/2.5.4-experimental`) and `AnnotatedScrollBar.cpp`. The template is a
//! column: an up `RepeatButton` (`ScrollButtonStyle`), the vertical grid with the labels,
//! a one-pixel tooltip rail, the thumb ghost and the thumb (`ThumbWidth` × `ThumbHeight`,
//! right-aligned), and a down `RepeatButton`.
//!
//! Labels sit at `ScrollOffset × factor`, where the factor maps the scrollable height to
//! the labels grid minus the thumb (`UpdateScrollOffsetToLabelOffsetFactor`); labels that
//! collide or overflow collapse (`CollapseCollidingAndOutOfBoundsLabels`). Hovering the
//! grid shows the thumb ghost and the detail-label tooltip at the pointer; pressing or
//! dragging scrolls there.

use std::rc::Rc;

use gpui::{
    App, Bounds, ElementId, InteractiveElement, IntoElement, MouseButton, MouseMoveEvent,
    MouseUpEvent, ParentElement, Pixels, RenderOnce, SharedString, StatefulInteractiveElement,
    Styled, Window, canvas, deferred, div, point, px,
};
use gpui_winui_core::{
    icons::glyphs,
    paint::{BackgroundSizing, Chrome, hsla},
    text::{TextSpec, TypeRamp},
    theme,
};
use gpui_winui_theme::{Theme, Thickness, keys, styles};

use super::{
    glyph_button::{GlyphButton, GlyphButtonStyle},
    handle::{ScrollViewHandle, ScrollingAnimationMode},
};
use crate::common::style::{StateKeys, StyleExt};

/// `AnnotatedScrollBar::s_defaultViewportToSmallChangeRatio`.
const VIEWPORT_TO_SMALL_CHANGE_RATIO: f32 = 8.0;
/// The label `TextBlock`'s `Margin="0,-5,0,-2"`.
const LABEL_MARGIN_TOP: f32 = -5.0;
const LABEL_MARGIN_BOTTOM: f32 = -2.0;
/// The detail label `TextBlock`'s `Margin="0,0,0,2"`.
const DETAIL_MARGIN_BOTTOM: f32 = 2.0;
/// `ShowToolTipAtOffset`: "+2 extra pixels to offset the tooltip border".
const TOOLTIP_BORDER_OFFSET: f32 = 2.0;

/// An `AnnotatedScrollBarLabel`: text shown beside the rail at a scroll offset.
#[derive(Clone, Debug, PartialEq)]
pub struct AnnotatedScrollBarLabel {
    /// `Content`.
    pub content: SharedString,
    /// `ScrollOffset`.
    pub scroll_offset: f32,
}

impl AnnotatedScrollBarLabel {
    /// A label for `scroll_offset`.
    pub fn new(content: impl Into<SharedString>, scroll_offset: f32) -> Self {
        Self {
            content: content.into(),
            scroll_offset,
        }
    }
}

type DetailHandler = Rc<dyn Fn(f32, &mut Window, &mut App) -> Option<SharedString>>;

/// A WinUI `AnnotatedScrollBar` controlling the vertical offset of a
/// [`ScrollViewHandle`] (`ScrollPresenter.VerticalScrollController`), with labels beside
/// its rail.
///
/// ```
/// use gpui::{ParentElement, div};
/// use gpui_winui_controls::scrolling::{
///     AnnotatedScrollBar, AnnotatedScrollBarLabel, ScrollView, ScrollViewHandle,
/// };
///
/// let handle = ScrollViewHandle::new();
/// let view = ScrollView::new("photos").child(div()).track_scroll(&handle);
/// let bar = AnnotatedScrollBar::new("years", &handle).labels([
///     AnnotatedScrollBarLabel::new("2025", 0.0),
///     AnnotatedScrollBarLabel::new("2024", 1200.0),
/// ]);
/// ```
#[derive(IntoElement)]
pub struct AnnotatedScrollBar {
    id: ElementId,
    handle: ScrollViewHandle,
    labels: Vec<AnnotatedScrollBarLabel>,
    small_change: Option<f32>,
    on_detail: Option<DetailHandler>,
}

impl AnnotatedScrollBar {
    /// A bar scrolling `handle`.
    pub fn new(id: impl Into<ElementId>, handle: &ScrollViewHandle) -> Self {
        Self {
            id: id.into(),
            handle: handle.clone(),
            labels: Vec::new(),
            small_change: None,
            on_detail: None,
        }
    }

    /// Sets `Labels`.
    pub fn labels(mut self, labels: impl IntoIterator<Item = AnnotatedScrollBarLabel>) -> Self {
        self.labels = labels.into_iter().collect();
        self
    }

    /// Sets `SmallChange`; defaults to an eighth of the viewport.
    pub fn small_change(mut self, change: f32) -> Self {
        self.small_change = Some(change);
        self
    }

    /// Handles `DetailLabelRequested`: returns the tooltip text for a scroll offset.
    pub fn on_detail_label_requested(
        mut self,
        handler: impl Fn(f32, &mut Window, &mut App) -> Option<SharedString> + 'static,
    ) -> Self {
        self.on_detail = Some(Rc::new(handler));
        self
    }
}

/// `UpdateScrollOffsetToLabelOffsetFactor`.
pub(crate) fn offset_factor(
    grid_height: f32,
    thumb_height: f32,
    scrollable: f32,
    viewport: f32,
) -> f32 {
    let scrollable = if scrollable == 0.0 { 1.0 } else { scrollable };
    (grid_height - thumb_height) / scrollable * (1.0 - viewport / (viewport + scrollable))
}

/// `CollapseCollidingAndOutOfBoundsLabels`: which labels stay visible, given their tops
/// and heights in the labels grid.
pub(crate) fn visible_labels(tops: &[f32], heights: &[f32], grid_height: f32) -> Vec<bool> {
    let count = tops.len();
    let mut visible = vec![true; count];
    let mut previous_top = -1.0;
    let mut previous_index = count;
    for current in (0..count).rev() {
        let top = tops[current];
        let bottom = top + heights[current];
        let out_of_bounds = top < 0.0 || bottom > grid_height;
        let colliding = previous_top >= 0.0 && previous_top <= bottom;
        if out_of_bounds {
            visible[current] = false;
        } else if colliding {
            // The bottom label stays; the first label stays unless it collides with the last.
            let collapse = if current == 0 && previous_index + 1 < count {
                previous_index
            } else {
                current
            };
            visible[collapse] = false;
        } else {
            visible[current] = true;
            previous_top = top;
            previous_index = current;
        }
    }
    visible
}

#[derive(Default)]
struct BarState {
    grid: Bounds<Pixels>,
    hover: Option<f32>,
    pressed: bool,
}

fn scroll_button_style(theme: &Theme, window: &Window) -> GlyphButtonStyle {
    let style = theme.control_style("RepeatButton", Some(styles::SCROLL_BUTTON_STYLE));
    let font = theme.double(keys::SCROLL_BUTTON_FONT_SIZE) as f32;
    let padding = style.thickness("Padding").unwrap_or_default();
    let border = style.thickness("BorderThickness").unwrap_or_default();
    let glyph = f32::from(TextSpec::symbol(theme, font).line_height(window));
    let min_w = style.number("MinWidth").unwrap_or_default() as f32;
    let min_h = style.number("MinHeight").unwrap_or_default() as f32;
    GlyphButtonStyle {
        background: StateKeys {
            normal: keys::SCROLL_BUTTON_BACKGROUND,
            pointer_over: keys::SCROLL_BUTTON_BACKGROUND,
            pressed: keys::SCROLL_BUTTON_BACKGROUND,
            disabled: keys::SCROLL_BUTTON_BACKGROUND,
        },
        border: StateKeys {
            normal: keys::SCROLL_BUTTON_BORDER_BRUSH,
            pointer_over: keys::SCROLL_BUTTON_BORDER_BRUSH,
            pressed: keys::SCROLL_BUTTON_BORDER_BRUSH,
            disabled: keys::SCROLL_BUTTON_BORDER_BRUSH,
        },
        foreground: StateKeys {
            normal: keys::SCROLL_BUTTON_FOREGROUND,
            pointer_over: keys::SCROLL_BUTTON_FOREGROUND_POINTER_OVER,
            pressed: keys::SCROLL_BUTTON_FOREGROUND_PRESSED,
            disabled: keys::SCROLL_BUTTON_FOREGROUND_DISABLED,
        },
        border_thickness: border,
        corner_radius: style.corner_radius("CornerRadius").unwrap_or_default(),
        width: min_w.max(glyph + padding.left + padding.right + border.left + border.right),
        height: min_h.max(glyph + padding.top + padding.bottom + border.top + border.bottom),
        font_size: [font; 3],
        pressed_scale: 1.0,
        focus_margin: Thickness::default(),
    }
}

impl RenderOnce for AnnotatedScrollBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let state = window.use_keyed_state((self.id.clone(), "annotated"), cx, |_, _| {
            BarState::default()
        });
        let handle = self.handle.clone();
        let viewport = handle.viewport_size().height;
        let scrollable = handle.scrollable_height();
        let value = handle.vertical_offset();
        let thumb_width = theme.double(keys::THUMB_WIDTH) as f32;
        let thumb_height = theme.double(keys::THUMB_HEIGHT) as f32;
        let thumb_radius = theme.corner_radius(keys::THUMB_CORNER_RADIUS);
        let min_width = theme.double(keys::LABELS_GRID_MIN_WIDTH) as f32;
        let (grid, hover) = {
            let s = state.read(cx);
            (s.grid, s.hover)
        };
        let grid_height = f32::from(grid.size.height);
        let factor = offset_factor(grid_height, thumb_height, scrollable, viewport);
        let small_change = self
            .small_change
            .unwrap_or(viewport / VIEWPORT_TO_SMALL_CHANGE_RATIO);

        // Labels.
        let body = TextSpec::ramp(&theme, TypeRamp::Body);
        let line = f32::from(body.line_height(window));
        let label_height = line + LABEL_MARGIN_TOP + LABEL_MARGIN_BOTTOM;
        let tops: Vec<f32> = self
            .labels
            .iter()
            .map(|label| label.scroll_offset * factor)
            .collect();
        let visible = visible_labels(&tops, &vec![label_height; tops.len()], grid_height);
        let foreground = hsla(theme.color(keys::TEXT_FILL_COLOR_PRIMARY_BRUSH));
        let mut labels = div()
            .absolute()
            .inset_0()
            .font(body.font())
            .text_size(body.size)
            .line_height(px(line))
            .text_color(foreground);
        if grid_height > 0.0 {
            for ((label, top), show) in self.labels.iter().zip(&tops).zip(&visible) {
                if *show {
                    labels = labels.child(
                        div()
                            .absolute()
                            .right_0()
                            .top(px(top + LABEL_MARGIN_TOP))
                            .whitespace_nowrap()
                            .child(label.content.clone()),
                    );
                }
            }
        }

        // Thumb and ghost.
        let thumb = |top: f32, key| {
            div()
                .absolute()
                .right_0()
                .top(px(top))
                .w(px(thumb_width))
                .h(px(thumb_height))
                .rounded(px(thumb_radius.top_left))
                .bg(hsla(theme.color(key)))
        };
        let thumb_top = (value * factor).max(0.0);

        // Detail-label tooltip.
        let tooltip = hover.and_then(|y| {
            let on_detail = self.on_detail.clone()?;
            let text = on_detail(y / factor.max(f32::EPSILON), window, cx)?;
            let style = theme.control_style("ToolTip", None);
            let strong = TextSpec::ramp(&theme, TypeRamp::BodyStrong);
            let padding = style.thickness("Padding").unwrap_or_default();
            let border = style.thickness("BorderThickness").unwrap_or_default();
            let chrome = Chrome {
                background: style
                    .brush("Background")
                    .unwrap_or_else(|| theme.brush(keys::TOOL_TIP_BACKGROUND)),
                background_sizing: BackgroundSizing::InnerBorderEdge,
                border_brush: style
                    .brush("BorderBrush")
                    .unwrap_or_else(|| theme.brush(keys::TOOL_TIP_BORDER_BRUSH)),
                border_thickness: border,
                corner_radius: style.corner_radius("CornerRadius").unwrap_or_default(),
            };
            let rail_x = grid.origin.x + grid.size.width;
            let bottom = grid.origin.y + px(y);
            let min_height = theme.double(keys::ANNOTATED_SCROLL_BAR_TOOLTIP_MIN_HEIGHT) as f32;
            let max_width = theme.double(keys::ANNOTATED_SCROLL_BAR_TOOLTIP_MAX_WIDTH) as f32;
            let foreground = style
                .brush("Foreground")
                .map(|b| b.representative_color())
                .unwrap_or_else(|| theme.color(keys::TOOL_TIP_FOREGROUND));
            let anchor = point(rail_x + px(TOOLTIP_BORDER_OFFSET), bottom);
            Some(
                deferred(
                    gpui::anchored()
                        .position(anchor)
                        .anchor(gpui::Anchor::BottomRight)
                        .child(
                            div()
                                .relative()
                                .flex()
                                .items_center()
                                .min_h(px(min_height))
                                .max_w(px(max_width))
                                .pl(px(padding.left + border.left))
                                .pr(px(padding.right + border.right))
                                .pt(px(padding.top + border.top))
                                .pb(px(padding.bottom + border.bottom))
                                .child(
                                    canvas(
                                        |_, _, _| {},
                                        move |bounds, _, window, _| chrome.paint(bounds, window),
                                    )
                                    .absolute()
                                    .inset_0()
                                    .size_full(),
                                )
                                .child(
                                    div()
                                        .relative()
                                        .mb(px(DETAIL_MARGIN_BOTTOM))
                                        .font(strong.font())
                                        .text_size(strong.size)
                                        .line_height(strong.line_height(window))
                                        .text_color(hsla(foreground))
                                        .child(text),
                                ),
                        ),
                )
                .with_priority(200),
            )
        });

        let scroll_to = {
            let handle = handle.clone();
            move |offset: f32, window: &mut Window, cx: &mut App| {
                handle.scroll_to(
                    handle.horizontal_offset(),
                    offset,
                    ScrollingAnimationMode::Disabled,
                    window,
                    cx,
                );
            }
        };
        let grid_state = state.clone();
        let hover_state = state.clone();
        let move_state = state.clone();
        let down_state = state.clone();
        let scroll_down = scroll_to.clone();
        let capture_state = state.clone();
        let capture_scroll = scroll_to.clone();
        let mut vertical_grid = div()
            .id((self.id.clone(), "PART_VerticalGrid"))
            .relative()
            .flex_1()
            .min_h_0()
            .w_full()
            .child(
                canvas(
                    move |bounds, _, cx| {
                        grid_state.update(cx, |s, _| s.grid = bounds);
                    },
                    move |_, _, window, cx| {
                        if !capture_state.read(cx).pressed {
                            return;
                        }
                        let move_state = capture_state.clone();
                        let scroll = capture_scroll.clone();
                        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                            if !phase.bubble() {
                                return;
                            }
                            let grid = move_state.read(cx).grid;
                            let y = f32::from(event.position.y - grid.origin.y)
                                .clamp(0.0, f32::from(grid.size.height));
                            move_state.update(cx, |s, cx| {
                                s.hover = Some(y);
                                cx.notify();
                            });
                            if factor > 0.0 {
                                scroll(y / factor, window, cx);
                            }
                        });
                        let up_state = capture_state.clone();
                        window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                            if phase.bubble() && event.button == MouseButton::Left {
                                up_state.update(cx, |s, cx| {
                                    s.pressed = false;
                                    if !s.grid.contains(&event.position) {
                                        s.hover = None;
                                    }
                                    cx.notify();
                                });
                            }
                        });
                    },
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
            .child(labels);
        if let Some(y) = hover {
            vertical_grid = vertical_grid.child(thumb(y, keys::ACCENT_FILL_COLOR_DISABLED_BRUSH));
        }
        vertical_grid = vertical_grid
            .child(thumb(thumb_top, keys::VERTICAL_THUMB_BRUSH))
            .children(tooltip)
            .on_hover(move |hovered, _, cx| {
                hover_state.update(cx, |s, cx| {
                    if !*hovered && !s.pressed {
                        s.hover = None;
                        cx.notify();
                    }
                })
            })
            .on_mouse_move(move |event, _, cx| {
                move_state.update(cx, |s, cx| {
                    let y = f32::from(event.position.y - s.grid.origin.y)
                        .clamp(0.0, f32::from(s.grid.size.height));
                    if s.hover != Some(y) {
                        s.hover = Some(y);
                        cx.notify();
                    }
                })
            })
            .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                let grid = down_state.read(cx).grid;
                let y = f32::from(event.position.y - grid.origin.y);
                down_state.update(cx, |s, cx| {
                    s.pressed = true;
                    cx.notify();
                });
                if factor > 0.0 {
                    scroll_down(y / factor, window, cx);
                }
            });

        let button_style = scroll_button_style(&theme, window);
        let up_scroll = scroll_to.clone();
        let up_handle = handle.clone();
        let down_scroll = scroll_to;
        let down_handle = handle;
        div()
            .id(self.id.clone())
            .flex()
            .flex_col()
            .items_end()
            .min_w(px(min_width))
            .h_full()
            .child(
                GlyphButton::new(
                    (self.id.clone(), "PART_VerticalIncrementRepeatButton"),
                    glyphs::CARET_UP_SOLID8.char(),
                    button_style.clone(),
                )
                .tab_stop(false)
                .on_click(move |_, window, cx| {
                    let value = up_handle.vertical_offset();
                    up_scroll((value - small_change).max(0.0), window, cx);
                }),
            )
            .child(vertical_grid)
            .child(
                GlyphButton::new(
                    (self.id.clone(), "PART_VerticalDecrementRepeatButton"),
                    glyphs::CARET_DOWN_SOLID8.char(),
                    button_style,
                )
                .tab_stop(false)
                .on_click(move |_, window, cx| {
                    let value = down_handle.vertical_offset();
                    let max = down_handle.scrollable_height();
                    down_scroll((value + small_change).min(max), window, cx);
                }),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn factor_maps_scroll_offsets_to_the_grid() {
        // 500 px grid, 3 px thumb, 2000 scrollable with a 500 viewport.
        let factor = offset_factor(500.0, 3.0, 2000.0, 500.0);
        assert!((factor - 497.0 / 2000.0 * 0.8).abs() < 1e-6);
        assert_eq!(
            offset_factor(100.0, 3.0, 0.0, 100.0),
            97.0 * (1.0 - 100.0 / 101.0)
        );
    }

    #[test]
    fn colliding_labels_collapse_from_the_top() {
        // Labels at 0, 10, 100 with 15 px height: the middle one collides with the first.
        let visible = visible_labels(&[0.0, 10.0, 100.0], &[15.0; 3], 200.0);
        assert_eq!(visible, vec![true, false, true]);
        // Out of bounds.
        let visible = visible_labels(&[0.0, 190.0], &[15.0; 2], 200.0);
        assert_eq!(visible, vec![true, false]);
    }
}
