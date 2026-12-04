use std::rc::Rc;

use gpui::{
    AccessibleAction, App, Bounds, Corners, CursorStyle, ElementId, FocusHandle,
    InteractiveElement as _, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, ParentElement as _, Pixels, RenderOnce, Role, ScrollHandle,
    SharedString, StatefulInteractiveElement as _, StyleRefinement, Styled, Window, canvas, div,
    point, px, relative,
};
use gpui_base::{StyledExt as _, TestSupportExt as _};
use gpui_winui_foundation::{
    ColorRole, CornerRadiusRole, Direction, DragCapture, ElevationLevel, FocusVisual, TypeRole,
    current_winui_theme, elevation_shadows, resolve_color_role, text_style,
};

type ScrollRequestedHandler = Rc<dyn Fn(f32, &mut Window, &mut App)>;
type DetailLabelFormatter = Rc<dyn Fn(f32, Option<&AnnotatedScrollBarLabel>) -> SharedString>;

/// A single section annotation displayed on a WinUI 3 [`AnnotatedScrollBar`].
#[derive(Clone, Debug, PartialEq)]
pub struct AnnotatedScrollBarLabel {
    /// Display text rendered on the rail and used as the default detail callout label.
    pub content: SharedString,
    /// Non-negative scroll offset (in logical pixels) corresponding to this section.
    pub scroll_offset: f32,
}

impl AnnotatedScrollBarLabel {
    /// Creates an [`AnnotatedScrollBarLabel`] at `scroll_offset` (clamped to `>= 0.0`).
    pub fn new(content: impl Into<SharedString>, scroll_offset: f32) -> Self {
        let offset = if scroll_offset.is_finite() && scroll_offset > 0.0 {
            scroll_offset
        } else {
            0.0
        };
        Self {
            content: content.into(),
            scroll_offset: offset,
        }
    }
}

/// Resolves the active [`AnnotatedScrollBarLabel`] at `offset` (the last label whose
/// `scroll_offset <= offset`, falling back to the first label when `offset` precedes all labels).
#[must_use]
pub fn active_annotated_label(
    labels: &[AnnotatedScrollBarLabel],
    offset: f32,
) -> Option<&AnnotatedScrollBarLabel> {
    if labels.is_empty() {
        return None;
    }
    let offset = if offset.is_finite() {
        offset.max(0.0)
    } else {
        0.0
    };
    let mut best: Option<&AnnotatedScrollBarLabel> = None;
    for label in labels {
        if label.scroll_offset <= offset + 0.5 {
            match best {
                Some(prev) if prev.scroll_offset > label.scroll_offset => {}
                _ => best = Some(label),
            }
        }
    }
    best.or_else(|| {
        labels
            .iter()
            .min_by(|a, b| a.scroll_offset.total_cmp(&b.scroll_offset))
    })
}

#[derive(Default)]
struct AnnotatedRailState {
    hovered: bool,
    dragging: bool,
    hover_ratio: f32,
    rail_bounds: Option<Bounds<Pixels>>,
    capture: Option<DragCapture>,
}

/// WinUI 3 [`AnnotatedScrollBar`] (`Microsoft.UI.Xaml.Controls.AnnotatedScrollBar`).
///
/// Renders a vertical section-label rail alongside scrollable content, with:
/// - Clickable [`AnnotatedScrollBarLabel`] section markers (`content` + `scroll_offset`)
/// - Interactive hover and pointer-drag `DetailLabel` callout pill (mirrored cleanly in RTL)
/// - Click-to-jump and drag scrubbing invoking [`Self::on_scroll_requested`] (and updating an
///   optional bound [`ScrollHandle`])
/// - Keyboard navigation (`Up`/`Down`/`PageUp`/`PageDown`/`Home`/`End`) with WinUI 3's two-layer
///   [`FocusVisual`] and `Role::ScrollBar` accessibility semantics.
#[derive(IntoElement)]
pub struct AnnotatedScrollBar {
    id: ElementId,
    labels: Vec<AnnotatedScrollBarLabel>,
    scroll_handle: Option<ScrollHandle>,
    current_offset: Option<f32>,
    scrollable_height: Option<f32>,
    small_change: f32,
    width: Pixels,
    style: StyleRefinement,
    detail_label_formatter: Option<DetailLabelFormatter>,
    on_scroll_requested: Option<ScrollRequestedHandler>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    focus_handle: Option<FocusHandle>,
}

impl AnnotatedScrollBar {
    /// Creates an [`AnnotatedScrollBar`] with a stable [`ElementId`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            labels: Vec::new(),
            scroll_handle: None,
            current_offset: None,
            scrollable_height: None,
            small_change: 48.0,
            width: px(56.0),
            style: StyleRefinement::default(),
            detail_label_formatter: None,
            on_scroll_requested: None,
            accessibility_label: None,
            accessibility_id: None,
            focus_handle: None,
        }
    }

    /// Replaces the section labels rendered on the vertical rail.
    pub fn labels(mut self, labels: impl IntoIterator<Item = AnnotatedScrollBarLabel>) -> Self {
        self.labels = labels.into_iter().collect();
        self
    }

    /// Appends a single [`AnnotatedScrollBarLabel`] to the rail.
    pub fn label(mut self, content: impl Into<SharedString>, scroll_offset: f32) -> Self {
        self.labels
            .push(AnnotatedScrollBarLabel::new(content, scroll_offset));
        self
    }

    /// Links a GPUI [`ScrollHandle`] for automatic position tracking and direct offset jumps.
    pub fn scroll_handle(mut self, handle: &ScrollHandle) -> Self {
        self.scroll_handle = Some(handle.clone());
        self
    }

    /// Sets the controlled current scroll offset in logical pixels (overrides `scroll_handle` reading).
    pub fn current_offset(mut self, offset: f32) -> Self {
        if offset.is_finite() {
            self.current_offset = Some(offset.max(0.0));
        }
        self
    }

    /// Sets the total scrollable height in logical pixels (defaults to `scroll_handle.max_offset().height`
    /// or the maximum label `scroll_offset`).
    pub fn scrollable_height(mut self, height: f32) -> Self {
        if height.is_finite() && height >= 0.0 {
            self.scrollable_height = Some(height);
        }
        self
    }

    /// Sets the keyboard `Up`/`Down` step delta in logical pixels (defaults to `48 epx`).
    pub fn small_change(mut self, step: f32) -> Self {
        if step.is_finite() && step > 0.0 {
            self.small_change = step;
        }
        self
    }

    /// Overrides the vertical label rail width (defaults to `56 epx`).
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = width.into().max(px(32.0));
        self
    }

    /// Customizes the floating `DetailLabel` callout text (`DetailLabelRequested` equivalent).
    pub fn detail_label_formatter(
        mut self,
        formatter: impl Fn(f32, Option<&AnnotatedScrollBarLabel>) -> SharedString + 'static,
    ) -> Self {
        self.detail_label_formatter = Some(Rc::new(formatter));
        self
    }

    /// Registers a callback invoked whenever the user clicks a label, drags the rail, or navigates
    /// via keyboard, passing the requested scroll offset in logical pixels.
    pub fn on_scroll_requested(
        mut self,
        handler: impl Fn(f32, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_scroll_requested = Some(Rc::new(handler));
        self
    }

    /// Sets the accessible name exposed to Windows UIA (`Role::ScrollBar`).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` exposed via AccessKit `author_id`.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Binds a caller-owned [`FocusHandle`] for keyboard traversal.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus_handle = Some(focus.clone());
        self
    }
}

impl Styled for AnnotatedScrollBar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

fn dispatch_scroll_request(
    target_offset: f32,
    max_offset: f32,
    handle: Option<&ScrollHandle>,
    handler: Option<&ScrollRequestedHandler>,
    window: &mut Window,
    cx: &mut App,
) {
    let clamped = if target_offset.is_finite() {
        target_offset.clamp(0.0, max_offset.max(0.0))
    } else {
        0.0
    };
    if let Some(handle) = handle {
        let current = handle.offset();
        handle.set_offset(point(current.x, px(-clamped)));
    }
    if let Some(handler) = handler {
        handler(clamped, window, cx);
    }
    window.refresh();
}

impl RenderOnce for AnnotatedScrollBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let is_rtl = theme.layout.direction == Direction::Rtl;

        let rail_state =
            window.use_keyed_state((self.id.clone(), "winui-annotated-rail"), cx, |_, _| {
                AnnotatedRailState::default()
            });
        let focus_handle = self.focus_handle.unwrap_or_else(|| {
            window
                .use_keyed_state((self.id.clone(), "winui-annotated-focus"), cx, |_, cx| {
                    cx.focus_handle()
                })
                .read(cx)
                .clone()
        });
        let focus_visible = focus_handle.is_focused(window) && window.last_input_was_keyboard();

        let max_label_offset = self
            .labels
            .iter()
            .map(|l| l.scroll_offset)
            .fold(0.0_f32, f32::max);
        let max_offset = self
            .scrollable_height
            .or_else(|| {
                self.scroll_handle
                    .as_ref()
                    .map(|h| f32::from(h.max_offset().y).max(0.0))
                    .filter(|&v| v > 0.0)
            })
            .unwrap_or(max_label_offset)
            .max(max_label_offset);

        let current_offset = self
            .current_offset
            .or_else(|| {
                self.scroll_handle
                    .as_ref()
                    .map(|h| (-f32::from(h.offset().y)).max(0.0))
            })
            .unwrap_or(0.0)
            .clamp(0.0, max_offset.max(0.0));

        let active_label = active_annotated_label(&self.labels, current_offset).cloned();
        let current_ratio = if max_offset > f32::EPSILON {
            (current_offset / max_offset).clamp(0.0, 1.0)
        } else {
            0.0
        };

        let (hovered, dragging, hover_ratio) = {
            let s = rail_state.read(cx);
            (s.hovered, s.dragging, s.hover_ratio.clamp(0.0, 1.0))
        };

        let rail_bg = resolve_color_role(
            if hovered || dragging {
                ColorRole::SubtleFillSecondary
            } else {
                ColorRole::SubtleFillTransparent
            },
            &theme,
        );
        let label_fg = resolve_color_role(ColorRole::TextFillSecondary, &theme);
        let active_fg = resolve_color_role(ColorRole::AccentTextFillPrimary, &theme);
        let thumb_color = resolve_color_role(
            if dragging {
                ColorRole::AccentFillDefault
            } else if hovered {
                ColorRole::TextFillSecondary
            } else {
                ColorRole::ControlStrongFillDefault
            },
            &theme,
        );
        let pill_bg = resolve_color_role(ColorRole::SolidBackgroundFillTertiary, &theme);
        let pill_border = resolve_color_role(ColorRole::SurfaceStrokeFlyout, &theme);
        let pill_fg = resolve_color_role(ColorRole::TextFillPrimary, &theme);
        let overlay_radius = px(CornerRadiusRole::Overlay.radius().unwrap_or(8.0));
        let control_radius = px(CornerRadiusRole::Control.radius().unwrap_or(4.0));

        let labels_rc: Rc<[AnnotatedScrollBarLabel]> = self.labels.into();
        let on_scroll = self.on_scroll_requested;
        let scroll_handle = self.scroll_handle;

        let mut label_column = div()
            .flex()
            .flex_col()
            .justify_between()
            .size_full()
            .py(px(6.0))
            .px(px(6.0))
            .gap(px(2.0));

        for (idx, item) in labels_rc.iter().enumerate() {
            let is_active = active_label.as_ref().is_some_and(|a| {
                a.content == item.content && (a.scroll_offset - item.scroll_offset).abs() < 0.5
            });
            let target_offset = item.scroll_offset;
            let item_label = item.content.clone();
            let click_handle = scroll_handle.clone();
            let click_cb = on_scroll.clone();
            let a11y_handle = scroll_handle.clone();
            let a11y_cb = on_scroll.clone();
            let key_handle = scroll_handle.clone();
            let key_cb = on_scroll.clone();
            let hover_state = rail_state.clone();
            let btn_focus = window
                .use_keyed_state(
                    (
                        self.id.clone(),
                        format!("winui-annotated-label-focus-{idx}"),
                    ),
                    cx,
                    |_, cx| cx.focus_handle(),
                )
                .read(cx)
                .clone();
            let btn_focus_visible =
                btn_focus.is_focused(window) && window.last_input_was_keyboard();
            let btn_focus_visual = btn_focus_visible.then(|| FocusVisual::from_theme(&theme));
            let btn_a11y_id = match self.accessibility_id.as_ref() {
                Some(base) => SharedString::from(format!("{base}.label-{idx}")),
                None => SharedString::from(format!("{}.label-{idx}", self.id)),
            };
            let btn_focus_a11y = btn_focus.clone();
            let btn_focus_click = btn_focus.clone();
            let label_ratio = if max_offset > f32::EPSILON {
                (target_offset / max_offset).clamp(0.0, 1.0)
            } else if labels_rc.len() > 1 {
                idx as f32 / (labels_rc.len() - 1) as f32
            } else {
                0.0
            };

            let mut label_btn = div()
                .id((self.id.clone(), format!("label-{idx}")))
                .test_support()
                .relative()
                .role(Role::Button)
                .aria_label(item_label.clone())
                .accessibility_id(btn_a11y_id)
                .track_focus(&btn_focus.tab_stop(true))
                .cursor(CursorStyle::PointingHand)
                .rounded(control_radius)
                .px(px(4.0))
                .py(px(2.0))
                .flex()
                .items_center()
                .justify_center()
                .on_hover(move |is_hovered, window, cx| {
                    if *is_hovered {
                        hover_state.update(cx, |s, _| {
                            s.hovered = true;
                            s.hover_ratio = label_ratio;
                        });
                        window.refresh();
                    }
                })
                .on_mouse_down(MouseButton::Left, |_, _, cx| {
                    cx.stop_propagation();
                })
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    btn_focus_click.focus(window, cx);
                    dispatch_scroll_request(
                        target_offset,
                        max_offset,
                        click_handle.as_ref(),
                        click_cb.as_ref(),
                        window,
                        cx,
                    );
                })
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                        cx.stop_propagation();
                        dispatch_scroll_request(
                            target_offset,
                            max_offset,
                            key_handle.as_ref(),
                            key_cb.as_ref(),
                            window,
                            cx,
                        );
                    }
                })
                .on_a11y_action(AccessibleAction::Focus, move |_, window, cx| {
                    btn_focus_a11y.focus(window, cx);
                    window.refresh();
                })
                .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    dispatch_scroll_request(
                        target_offset,
                        max_offset,
                        a11y_handle.as_ref(),
                        a11y_cb.as_ref(),
                        window,
                        cx,
                    );
                })
                .child(
                    text_style(div(), TypeRole::Caption, window, cx)
                        .text_color(if is_active { active_fg } else { label_fg })
                        .child(item_label),
                );
            if let Some(visual) = btn_focus_visual {
                label_btn = label_btn.child(
                    canvas(
                        |bounds, _, _| bounds,
                        move |bounds, _, window, _| {
                            visual.paint(bounds, Corners::all(control_radius), window);
                        },
                    )
                    .absolute()
                    .inset_0(),
                );
            }
            label_column = label_column.child(label_btn);
        }

        // Thin WinUI position indicator along the logical end edge (right in LTR, left in RTL).
        let thumb_width = if hovered || dragging {
            px(4.0)
        } else {
            px(2.0)
        };
        let mut indicator_track = div().absolute().top(px(6.0)).bottom(px(6.0)).w(px(6.0));
        indicator_track = if is_rtl {
            indicator_track.left(px(1.0))
        } else {
            indicator_track.right(px(1.0))
        };
        let thumb_top_ratio = (current_ratio * 0.84).clamp(0.0, 0.84);
        let indicator_track = indicator_track.child(
            div()
                .absolute()
                .top(relative(thumb_top_ratio))
                .left(px(1.0))
                .w(thumb_width)
                .h(px(24.0))
                .rounded_full()
                .bg(thumb_color),
        );

        // Bounds capture + FocusVisual overlay.
        let bounds_state = rail_state.clone();
        let focus_visual = focus_visible.then(|| FocusVisual::from_theme(&theme));
        let bounds_and_focus = canvas(
            move |bounds, _, cx| {
                bounds_state.update(cx, |s, _| s.rail_bounds = Some(bounds));
                bounds
            },
            move |bounds, _, window, _| {
                if let Some(visual) = focus_visual {
                    visual.paint(bounds, Corners::all(control_radius), window);
                }
            },
        )
        .absolute()
        .inset_0();

        // Interactive hover/drag DetailLabel callout pill positioned opposite the rail edge.
        let callout_pill = (hovered || dragging).then(|| {
            let preview_offset = (hover_ratio * max_offset).clamp(0.0, max_offset.max(0.0));
            let preview_label = active_annotated_label(&labels_rc, preview_offset);
            let detail_text = if let Some(fmt) = self.detail_label_formatter.as_ref() {
                fmt(preview_offset, preview_label)
            } else if let Some(lbl) = preview_label {
                lbl.content.clone()
            } else {
                SharedString::from(format!("{}", preview_offset.round() as i64))
            };

            let mut pill = div()
                .id((self.id.clone(), "detail-label"))
                .test_support()
                .role(Role::Tooltip)
                .aria_label(detail_text.clone())
                .absolute()
                .top(relative((hover_ratio * 0.82).clamp(0.0, 0.82)))
                .px(px(10.0))
                .py(px(4.0))
                .rounded(overlay_radius)
                .bg(pill_bg)
                .border_1()
                .border_color(pill_border)
                .shadow(elevation_shadows(ElevationLevel::Flyout, theme.mode()))
                .whitespace_nowrap()
                .child(
                    text_style(div(), TypeRole::BodyStrong, window, cx)
                        .text_color(pill_fg)
                        .child(detail_text),
                );
            pill = if is_rtl {
                pill.left(self.width + px(8.0))
            } else {
                pill.right(self.width + px(8.0))
            };
            pill
        });

        // Pointer drag & hover tracking across the rail.
        let ratio_from_y = |y: Pixels, bounds: Option<Bounds<Pixels>>| -> f32 {
            let Some(b) = bounds else {
                return 0.0;
            };
            if b.size.height <= px(0.0) {
                return 0.0;
            }
            ((f32::from(y - b.origin.y)) / f32::from(b.size.height)).clamp(0.0, 1.0)
        };

        let hover_rail = rail_state.clone();
        let down_rail = rail_state.clone();
        let down_focus = focus_handle.clone();
        let down_handle = scroll_handle.clone();
        let down_cb = on_scroll.clone();

        let move_rail = rail_state.clone();
        let move_handle = scroll_handle.clone();
        let move_cb = on_scroll.clone();

        let up_rail = rail_state.clone();
        let up_out_rail = rail_state;

        let key_handle = scroll_handle;
        let key_cb = on_scroll;
        let key_labels = labels_rc;
        let small_change = self.small_change;

        let mut host = div()
            .id(self.id.clone())
            .test_support()
            .relative()
            .w(self.width)
            .h_full()
            .rounded(control_radius)
            .bg(rail_bg)
            .cursor(CursorStyle::PointingHand)
            .role(Role::ScrollBar)
            .aria_numeric_value(f64::from(current_offset))
            .aria_min_numeric_value(0.0)
            .aria_max_numeric_value(f64::from(max_offset))
            .track_focus(&focus_handle.tab_stop(true))
            .refine_style(&self.style)
            .on_hover(move |is_hovered, window, cx| {
                hover_rail.update(cx, |s, _| {
                    s.hovered = *is_hovered;
                    if !*is_hovered && !s.dragging {
                        s.capture = None;
                    }
                });
                window.refresh();
            })
            .on_mouse_down(
                MouseButton::Left,
                move |event: &MouseDownEvent, window, cx| {
                    down_focus.focus(window, cx);
                    let ratio = down_rail.update(cx, |s, _| {
                        let r = ratio_from_y(event.position.y, s.rail_bounds);
                        s.dragging = true;
                        s.hovered = true;
                        s.hover_ratio = r;
                        r
                    });
                    let lost_rail = down_rail.clone();
                    let capture = DragCapture::watch_pointer(window, cx, move |window, cx| {
                        lost_rail.update(cx, |s, _| {
                            s.dragging = false;
                            s.capture = None;
                        });
                        window.refresh();
                    });
                    down_rail.update(cx, |s, _| {
                        s.capture = Some(capture);
                    });
                    dispatch_scroll_request(
                        ratio * max_offset,
                        max_offset,
                        down_handle.as_ref(),
                        down_cb.as_ref(),
                        window,
                        cx,
                    );
                },
            )
            .on_mouse_move(move |event: &MouseMoveEvent, window, cx| {
                let (was_dragging, ratio) = move_rail.update(cx, |s, _| {
                    let r = ratio_from_y(event.position.y, s.rail_bounds);
                    s.hover_ratio = r;
                    (s.dragging, r)
                });
                if was_dragging {
                    dispatch_scroll_request(
                        ratio * max_offset,
                        max_offset,
                        move_handle.as_ref(),
                        move_cb.as_ref(),
                        window,
                        cx,
                    );
                } else {
                    window.refresh();
                }
            })
            .on_mouse_up(MouseButton::Left, move |_: &MouseUpEvent, window, cx| {
                up_rail.update(cx, |s, _| {
                    s.dragging = false;
                    s.capture = None;
                });
                window.refresh();
            })
            .on_mouse_up_out(MouseButton::Left, move |_: &MouseUpEvent, window, cx| {
                up_out_rail.update(cx, |s, _| {
                    s.dragging = false;
                    s.capture = None;
                });
                window.refresh();
            })
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let next_offset = match event.keystroke.key.as_str() {
                    "up" => Some((current_offset - small_change).max(0.0)),
                    "down" => Some((current_offset + small_change).min(max_offset)),
                    "pageup" => {
                        let prev = key_labels
                            .iter()
                            .filter(|l| l.scroll_offset + 0.5 < current_offset)
                            .map(|l| l.scroll_offset)
                            .fold(None, |acc: Option<f32>, v| {
                                Some(acc.map_or(v, |prev| prev.max(v)))
                            });
                        Some(prev.unwrap_or(0.0))
                    }
                    "pagedown" => {
                        let next = key_labels
                            .iter()
                            .filter(|l| l.scroll_offset > current_offset + 0.5)
                            .map(|l| l.scroll_offset)
                            .fold(None, |acc: Option<f32>, v| {
                                Some(acc.map_or(v, |prev| prev.min(v)))
                            });
                        Some(next.unwrap_or(max_offset))
                    }
                    "home" => Some(0.0),
                    "end" => Some(max_offset),
                    _ => None,
                };
                if let Some(target) = next_offset {
                    cx.stop_propagation();
                    dispatch_scroll_request(
                        target,
                        max_offset,
                        key_handle.as_ref(),
                        key_cb.as_ref(),
                        window,
                        cx,
                    );
                }
            })
            .child(bounds_and_focus)
            .child(label_column)
            .child(indicator_track);

        if let Some(pill) = callout_pill {
            host = host.child(pill);
        }
        if let Some(label) = self.accessibility_label {
            host = host.aria_label(label);
        }
        if let Some(a11y_id) = self.accessibility_id {
            host = host.accessibility_id(a11y_id);
        }
        host
    }
}
