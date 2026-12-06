use std::time::Duration;

use gpui::{
    AnyElement, App, Bounds, ElementId, FocusHandle, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, Pixels, RenderOnce, SharedString, StatefulInteractiveElement, Styled, Task,
    Window, canvas, deferred, div, px,
};
use gpui_base::{TestSupportExt as _, TooltipPositioner};
use gpui_winui_foundation::{
    ColorRole, CornerRadiusRole, ElevationLevel, MaterialSurface, PopupThemeTransition, ThemeScope,
    TooltipPlacement, current_winui_theme, elevation_shadows, resolve_color_role,
    with_popup_transition,
};

use crate::display::TextBlock;

const TOOLTIP_PRIORITY: usize = 200;

#[derive(Default)]
struct ToolTipState {
    hovered: bool,
    visible: bool,
    dismissed_by_escape: bool,
    trigger_bounds: Option<Bounds<Pixels>>,
    delay_task: Option<Task<()>>,
}

enum ToolTipBody {
    Text(SharedString),
    Rich(AnyElement),
}

/// Elevated WinUI 3 [`ToolTip`] (`ElevationLevel::Tooltip` 16, `ControlCornerRadius` 4 epx,
/// `SurfaceStrokeFlyout`) shown on pointer hover or keyboard focus with text or rich content.
#[derive(IntoElement)]
pub struct ToolTip {
    id: ElementId,
    trigger: AnyElement,
    body: Option<ToolTipBody>,
    placement: TooltipPlacement,
    show_delay: Duration,
    open: Option<bool>,
    focus_handle: Option<FocusHandle>,
    accessibility_id: Option<SharedString>,
}

impl ToolTip {
    /// Wraps `trigger` with a WinUI 3 [`ToolTip`] identified by `id`.
    pub fn new(id: impl Into<ElementId>, trigger: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            trigger: trigger.into_any_element(),
            body: None,
            placement: TooltipPlacement::Top,
            show_delay: Duration::from_millis(400),
            open: None,
            focus_handle: None,
            accessibility_id: None,
        }
    }

    /// Sets plain text tooltip copy (styled with `Caption`).
    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.body = Some(ToolTipBody::Text(text.into()));
        self
    }

    /// Sets rich custom element content inside the tooltip surface.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.body = Some(ToolTipBody::Rich(content.into_any_element()));
        self
    }

    /// Sets the logical [`TooltipPlacement`] (`Top`, `Bottom`, `Start`, `End`; mirrors in RTL).
    pub fn placement(mut self, placement: TooltipPlacement) -> Self {
        self.placement = placement;
        self
    }

    /// Sets the hover delay before showing (defaults to `400 ms`; use `Duration::ZERO` for instant).
    pub fn show_delay(mut self, delay: Duration) -> Self {
        self.show_delay = delay;
        self
    }

    /// Explicitly overrides whether the tooltip is shown (useful for controlled states or tests).
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Observes keyboard focus on `handle` to display the tooltip when focused via keyboard.
    pub fn track_focus(mut self, handle: &FocusHandle) -> Self {
        self.focus_handle = Some(handle.clone());
        self
    }

    /// Sets the Windows UIA `AutomationId` on the tooltip popup surface.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }
}

impl RenderOnce for ToolTip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let state = window.use_keyed_state((self.id.clone(), "winui-tooltip-state"), cx, |_, _| {
            ToolTipState::default()
        });

        let keyboard_focused = self
            .focus_handle
            .as_ref()
            .is_some_and(|h| h.is_focused(window) && window.last_input_was_keyboard());

        let is_open = match self.open {
            Some(forced) => forced,
            None => {
                let st = state.read(cx);
                !st.dismissed_by_escape && (st.visible || keyboard_focused)
            }
        };

        let trigger_bounds = state.read(cx).trigger_bounds;
        let show_delay = self.show_delay;
        let state_hover = state.clone();
        let state_measure = state.clone();
        let state_key = state.clone();

        let mut host = div()
            .id(self.id.clone())
            .relative()
            .flex()
            .child(self.trigger)
            .on_hover(move |&hovered, window, cx| {
                let state_timer = state_hover.clone();
                state_hover.update(cx, |st, cx| {
                    st.hovered = hovered;
                    st.delay_task = None;
                    if hovered {
                        st.dismissed_by_escape = false;
                        if show_delay.is_zero() {
                            st.visible = true;
                            cx.notify();
                        } else {
                            st.delay_task = Some(window.spawn(cx, async move |cx| {
                                cx.background_executor().timer(show_delay).await;
                                let _ = cx.update(|_, cx| {
                                    state_timer.update(cx, |st, cx| {
                                        if st.hovered && !st.dismissed_by_escape {
                                            st.visible = true;
                                            cx.notify();
                                        }
                                    });
                                });
                            }));
                        }
                    } else {
                        st.visible = false;
                        st.dismissed_by_escape = false;
                        cx.notify();
                    }
                });
            })
            .on_key_down(move |event: &KeyDownEvent, _, cx| {
                if event.keystroke.key == "escape" {
                    state_key.update(cx, |st, cx| {
                        st.visible = false;
                        st.dismissed_by_escape = true;
                        st.delay_task = None;
                        cx.notify();
                    });
                }
            })
            .child(
                canvas(
                    move |bounds, _, cx| {
                        let changed = state_measure.read(cx).trigger_bounds != Some(bounds);
                        if changed {
                            state_measure.update(cx, |st, _| {
                                st.trigger_bounds = Some(bounds);
                            });
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            );

        if is_open && let (Some(bounds), Some(body)) = (trigger_bounds, self.body) {
            let fg = resolve_color_role(ColorRole::TextFillPrimary, &theme);
            let placement = self.placement.resolve(theme.layout.direction);
            let corner_radius = MaterialSurface::corner_radius_pixels(CornerRadiusRole::Control);

            let (label_text, inner) = match body {
                ToolTipBody::Text(text) => (
                    Some(text.clone()),
                    TextBlock::caption(text)
                        .color(ColorRole::TextFillPrimary)
                        .wrap(true)
                        .into_any_element(),
                ),
                ToolTipBody::Rich(el) => (None, el),
            };

            let mut popup = MaterialSurface::in_app_acrylic(
                div()
                    .id((self.id.clone(), "popup"))
                    .test_support()
                    .role(gpui::Role::Tooltip),
                &theme,
                window,
            )
            .max_w(px(320.0))
            .px(px(9.0))
            .pt(px(6.0))
            .pb(px(8.0))
            .rounded(corner_radius)
            .text_color(fg)
            .shadow(elevation_shadows(ElevationLevel::Tooltip, theme.mode()))
            .child(inner);

            if let Some(label) = label_text {
                popup = popup.aria_label(label);
            }
            if let Some(a11y_id) = self.accessibility_id {
                popup = popup.accessibility_id(a11y_id);
            }

            let animated = with_popup_transition(
                (self.id, "popup-transition"),
                PopupThemeTransition::from_placement(self.placement),
                popup,
            );

            let positioned = TooltipPositioner::new(bounds)
                .placement(placement)
                .offset(px(6.0))
                .child(ThemeScope::inherit(animated, window, cx));
            host = host.child(deferred(positioned).with_priority(TOOLTIP_PRIORITY));
        }

        host
    }
}
