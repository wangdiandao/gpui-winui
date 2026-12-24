//! `ToolTip` and `ToolTipService.ToolTip`.
//!
//! Port of `DefaultToolTipStyle` in
//! `controls/dev/CommonStyles/ToolTip_themeresources.xaml`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`): a `ContentPresenter`
//! with the acrylic `ToolTipBackgroundBrush`, `ToolTipBorderBrush`, `ToolTipBorderPadding`,
//! `ToolTipMaxWidth`, and wrapping text at `ToolTipContentThemeFontSize`.
//! [`ToolTipService`] attaches one to an element: it opens after the pointer rests on
//! the element or the element gets keyboard focus, and closes when the pointer leaves or
//! focus moves on. The show delay is
//! `gpui_base::TooltipDefaults` (GPUI cannot read the system mouse hover time that
//! XAML uses).

use std::time::Duration;

use gpui::{
    Anchor, AnyElement, App, Bounds, Context, Element, ElementId, Entity, FocusHandle,
    GlobalElementId, InspectorElementId, InteractiveElement, IntoElement, LayoutId, MouseMoveEvent,
    ParentElement, Pixels, Point, RenderOnce, SharedString, StatefulInteractiveElement, Styled,
    Subscription, Task, Window, anchored, canvas, deferred, div, point, px,
};
use gpui_base::TestSupportExt as _;
use gpui_winui_core::{
    paint::{Chrome, hsla},
    text::TextSpec,
    theme,
};
use gpui_winui_theme::keys;

use crate::common::{presenter::chrome_layer_with_focus, style::StyleExt};

/// The draw priority of tooltip popups (above `gpui_base::POPUP_PRIORITY`).
const TOOLTIP_PRIORITY: usize = 200;

/// `DEFAULT_KEYBOARD_OFFSET`: the gap between the owner and a tooltip that keyboard focus
/// opens.
const KEYBOARD_OFFSET: f32 = 12.0;

/// `ToolTip.Placement`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToolTipPlacement {
    /// `Top` (the default): above the pointer.
    #[default]
    Top,
    /// `Bottom`.
    Bottom,
    /// `Left`.
    Left,
    /// `Right`.
    Right,
}

/// A WinUI `ToolTip`: the popup content.
#[derive(Clone, Debug)]
pub struct ToolTip {
    content: SharedString,
    placement: ToolTipPlacement,
    vertical_offset: f32,
    horizontal_offset: f32,
    placement_rect: Option<Bounds<Pixels>>,
}

impl ToolTip {
    /// A tooltip with text content.
    pub fn new(content: impl Into<SharedString>) -> Self {
        Self {
            content: content.into(),
            placement: ToolTipPlacement::Top,
            vertical_offset: 0.0,
            horizontal_offset: 0.0,
            placement_rect: None,
        }
    }

    /// Sets `Placement`.
    pub fn placement(mut self, placement: ToolTipPlacement) -> Self {
        self.placement = placement;
        self
    }

    /// Sets `VerticalOffset`: moves the tooltip down by `offset` (negative moves up).
    pub fn vertical_offset(mut self, offset: f32) -> Self {
        self.vertical_offset = offset;
        self
    }

    /// Sets `HorizontalOffset`.
    pub fn horizontal_offset(mut self, offset: f32) -> Self {
        self.horizontal_offset = offset;
        self
    }

    /// Sets `PlacementRect`, relative to the owner. The tooltip is placed next to
    /// this rectangle instead of the pointer, so it does not occlude it.
    pub fn placement_rect(mut self, rect: Bounds<Pixels>) -> Self {
        self.placement_rect = Some(rect);
        self
    }

    /// The popup element, positioned at `anchor` with `corner`.
    fn popup(&self, window: &Window, cx: &App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let style = theme.control_style("ToolTip", None);
        let text = TextSpec::control(&theme)
            .with_size(theme.double(keys::TOOL_TIP_CONTENT_THEME_FONT_SIZE) as f32);
        let padding = style.thickness("Padding").unwrap_or_default();
        let border = style.thickness("BorderThickness").unwrap_or_default();
        div()
            .id("tooltip")
            .role(gpui::Role::Tooltip)
            .test_support()
            .relative()
            .max_w(px(style.number("MaxWidth").unwrap_or_default() as f32))
            .pl(px(padding.left + border.left))
            .pt(px(padding.top + border.top))
            .pr(px(padding.right + border.right))
            .pb(px(padding.bottom + border.bottom))
            .font(text.font())
            .text_size(text.size)
            .line_height(text.line_height(window))
            .text_color(hsla(theme.color(keys::TOOL_TIP_FOREGROUND_BRUSH)))
            .child(chrome_layer_with_focus(
                Chrome {
                    background: theme.brush(keys::TOOL_TIP_BACKGROUND_BRUSH),
                    background_sizing: style.background_sizing(),
                    border_brush: theme.brush(keys::TOOL_TIP_BORDER_BRUSH),
                    border_thickness: border,
                    corner_radius: style.corner_radius("CornerRadius").unwrap_or_default(),
                },
                None,
                &theme,
            ))
            .child(self.content.clone())
    }
}

struct ServiceState {
    open: bool,
    pointer: Point<Pixels>,
    bounds: Option<Bounds<Pixels>>,
    pending: Option<Task<()>>,
    /// Contains the owner; nothing focuses the handle itself.
    scope: FocusHandle,
    /// The element whose keyboard focus opens the tooltip, unless the pointer does.
    focused: Option<FocusHandle>,
    _focus: [Subscription; 2],
}

impl ServiceState {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let scope = cx.focus_handle();
        let (entered, left) = (cx.weak_entity(), cx.weak_entity());
        Self {
            open: false,
            pointer: Point::default(),
            bounds: None,
            pending: None,
            _focus: [
                // `ToolTipService::OnOwnerGotFocus`: only keyboard focus opens it.
                window.on_focus_in(&scope, cx, move |window, cx| {
                    if let Some(state) = entered.upgrade()
                        && window.last_input_was_keyboard()
                        && !state.read(cx).open
                    {
                        let focused = window.focused(cx);
                        show_after_delay(&state, focused, window, cx);
                    }
                }),
                // `ToolTipService::OnOwnerLostFocus`.
                window.on_focus_out(&scope, cx, move |_, _, cx| {
                    if let Some(state) = left.upgrade() {
                        cancel(&state, cx);
                    }
                }),
            ],
            scope,
            focused: None,
        }
    }
}

/// `ToolTipService::CancelAutomaticToolTip`.
fn cancel(state: &Entity<ServiceState>, cx: &mut App) {
    state.update(cx, |state, cx| {
        state.pending = None;
        state.open = false;
        cx.notify();
    });
}

/// Lays out as `child`, which is in the focus scope of `focus`. Unlike an element that
/// tracks the handle, it does not take focus when it is clicked.
struct FocusScope {
    focus: FocusHandle,
    child: AnyElement,
}

impl Element for FocusScope {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        window.set_focus_handle(&self.focus, cx);
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

/// `ToolTipService.ToolTip`: shows a [`ToolTip`] for an element.
#[derive(IntoElement)]
pub struct ToolTipService {
    id: ElementId,
    tooltip: ToolTip,
    child: AnyElement,
}

impl ToolTipService {
    /// Attaches `tooltip` to `child`.
    pub fn new(id: impl Into<ElementId>, tooltip: ToolTip, child: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            tooltip,
            child: child.into_any_element(),
        }
    }
}

fn show_after_delay(
    state: &Entity<ServiceState>,
    focused: Option<FocusHandle>,
    window: &mut Window,
    cx: &mut App,
) {
    let delay: Duration = gpui_base::TooltipDefaults::global(cx).show_delay();
    let handle = state.clone();
    let task = window.spawn(cx, async move |cx| {
        cx.background_executor().timer(delay).await;
        let _ = cx.update(|_, cx| {
            handle.update(cx, |state, cx| {
                state.open = true;
                cx.notify();
            })
        });
    });
    state.update(cx, |state, _| {
        state.pending = Some(task);
        state.focused = focused;
    });
}

impl RenderOnce for ToolTipService {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, ServiceState::new);
        let hover = state.clone();
        let moved = state.clone();
        let measured = state.clone();
        let (open, pointer, bounds, focused, scope) = {
            let state = state.read(cx);
            (
                state.open,
                state.pointer,
                state.bounds,
                state.focused.clone(),
                state.scope.clone(),
            )
        };
        // Focus may move on within the owner, such as into a flyout it opens.
        let moved_on = focused.is_some() && focused != window.focused(cx);
        if open && moved_on {
            state.update(cx, |state, _| state.open = false);
        }
        let open = open && !moved_on;

        let popup = (open && bounds.is_some()).then(|| {
            let bounds = bounds.unwrap_or_default();
            let tooltip = &self.tooltip;
            let (horizontal, vertical) =
                (px(tooltip.horizontal_offset), px(tooltip.vertical_offset));
            let (position, corner) = match tooltip.placement_rect {
                // PlacementRect: next to the rectangle, centered on the other axis.
                Some(rect) => {
                    let rect = Bounds {
                        origin: bounds.origin + rect.origin,
                        size: rect.size,
                    };
                    match tooltip.placement {
                        ToolTipPlacement::Right => (
                            point(rect.right() + horizontal, rect.center().y + vertical),
                            Anchor::TopLeft,
                        ),
                        ToolTipPlacement::Left => (
                            point(rect.left() + horizontal, rect.center().y + vertical),
                            Anchor::TopRight,
                        ),
                        ToolTipPlacement::Bottom => (
                            point(rect.left() + horizontal, rect.bottom() + vertical),
                            Anchor::TopLeft,
                        ),
                        ToolTipPlacement::Top => (
                            point(rect.left() + horizontal, rect.top() + vertical),
                            Anchor::BottomLeft,
                        ),
                    }
                }
                // Opened by keyboard: next to the owner, centered on the other axis.
                None if focused.is_some() => {
                    let gap = px(KEYBOARD_OFFSET);
                    let center = bounds.center();
                    let (x, y, corner) = match tooltip.placement {
                        ToolTipPlacement::Top => {
                            (center.x, bounds.top() - gap, Anchor::BottomCenter)
                        }
                        ToolTipPlacement::Bottom => {
                            (center.x, bounds.bottom() + gap, Anchor::TopCenter)
                        }
                        ToolTipPlacement::Left => {
                            (bounds.left() - gap, center.y, Anchor::RightCenter)
                        }
                        ToolTipPlacement::Right => {
                            (bounds.right() + gap, center.y, Anchor::LeftCenter)
                        }
                    };
                    (point(x + horizontal, y + vertical), corner)
                }
                None => match tooltip.placement {
                    ToolTipPlacement::Top => (
                        point(pointer.x + horizontal, pointer.y + vertical),
                        Anchor::BottomLeft,
                    ),
                    ToolTipPlacement::Bottom => (
                        point(pointer.x + horizontal, pointer.y + vertical),
                        Anchor::TopLeft,
                    ),
                    ToolTipPlacement::Left => (
                        point(pointer.x + horizontal, pointer.y + vertical),
                        Anchor::TopRight,
                    ),
                    ToolTipPlacement::Right => (
                        point(pointer.x + horizontal, pointer.y + vertical),
                        Anchor::TopLeft,
                    ),
                },
            };
            deferred(
                anchored()
                    .position(position)
                    .anchor(corner)
                    .snap_to_window_with_margin(px(4.0))
                    .child(tooltip.popup(window, cx)),
            )
            .with_priority(TOOLTIP_PRIORITY)
        });

        div()
            .id(self.id.clone())
            .relative()
            .flex()
            .flex_none()
            .on_hover(move |hovered, window, cx| {
                if *hovered {
                    // Pointing at an owner whose tooltip is open leaves it there.
                    if !hover.read(cx).open {
                        show_after_delay(&hover, None, window, cx);
                    }
                } else {
                    cancel(&hover, cx);
                }
            })
            .on_mouse_move(move |event: &MouseMoveEvent, _, cx| {
                moved.update(cx, |state, _| {
                    if !state.open {
                        state.pointer = event.position;
                    }
                });
            })
            .child(
                canvas(
                    move |bounds, _, cx| {
                        measured.update(cx, |state, _| state.bounds = Some(bounds));
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
            .child(FocusScope {
                focus: scope,
                child: self.child,
            })
            .children(popup)
    }
}

/// Shorthand for `ToolTipService.ToolTip="text"` on an element.
pub trait ToolTipExt: IntoElement + Sized {
    /// Wraps the element in a [`ToolTipService`] with `tooltip`.
    fn tool_tip(self, id: impl Into<ElementId>, tooltip: ToolTip) -> ToolTipService {
        ToolTipService::new(id, tooltip, self)
    }
}

impl<E: IntoElement> ToolTipExt for E {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builder_sets_placement() {
        let tooltip = ToolTip::new("Hi")
            .placement(ToolTipPlacement::Right)
            .vertical_offset(-80.0);
        assert_eq!(tooltip.placement, ToolTipPlacement::Right);
        assert_eq!(tooltip.vertical_offset, -80.0);
    }
}
