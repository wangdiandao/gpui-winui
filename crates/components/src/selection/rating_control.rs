//! WinUI 3 [`RatingControl`] 1–N star rating input.

use std::rc::Rc;

use gpui::{
    AccessibleAction, App, Corners, ElementId, Entity, FocusHandle, InteractiveElement as _,
    IntoElement, KeyDownEvent, MouseButton, ParentElement as _, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled, Window, accesskit::ActionData, div, px,
};
use gpui_base::TestSupportExt as _;
use gpui_winui_foundation::{
    A11yDisabledExt as _, ColorRole, Direction, FocusVisual, InteractionSource, MotionSpec,
    TypeRole, animate, current_winui_strings, current_winui_theme, resolve_color_role, text_style,
};
use gpui_winui_icons::IconName;

use crate::{
    chrome::{
        control_corners, control_radius, faster_motion_spec, interaction_state,
        is_keyboard_focus_visible, lerp_hsla, paint_control_chrome, record_interaction,
        resolve_focus_handle,
    },
    display::Icon,
};

type RatingChangeHandler = Rc<dyn Fn(Option<f32>, &mut Window, &mut App)>;

#[derive(Default)]
struct RatingHoverState {
    hovered_rating: Option<f32>,
    hovered: bool,
}

/// WinUI 3 star rating control supporting 1–N stars, integer or half-star increments,
/// clearable values, placeholder ratings, captions, hover preview, and keyboard stepping.
#[derive(IntoElement)]
pub struct RatingControl {
    id: ElementId,
    max_rating: usize,
    value: Option<f32>,
    placeholder_value: Option<f32>,
    allow_half: bool,
    clearable: bool,
    readonly: bool,
    disabled: bool,
    caption: Option<SharedString>,
    on_change: Option<RatingChangeHandler>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    focus_handle: Option<FocusHandle>,
    interaction_source: Option<Entity<InteractionSource>>,
}

impl RatingControl {
    /// Creates a 5-star [`RatingControl`] with no initial rating.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            max_rating: 5,
            value: None,
            placeholder_value: None,
            allow_half: false,
            clearable: true,
            readonly: false,
            disabled: false,
            caption: None,
            on_change: None,
            accessibility_label: None,
            accessibility_id: None,
            focus_handle: None,
            interaction_source: None,
        }
    }

    /// Sets the number of stars (`1..=10`, default `5`).
    pub fn max_rating(mut self, max_rating: usize) -> Self {
        self.max_rating = max_rating.clamp(1, 10);
        self
    }

    /// Sets the controlled rating value (`None` means unset).
    pub fn value(mut self, value: Option<f32>) -> Self {
        self.value = value.filter(|v| v.is_finite());
        self
    }

    /// Sets an optional placeholder rating shown in muted ink when [`Self::value`] is `None`.
    pub fn placeholder_value(mut self, placeholder: Option<f32>) -> Self {
        self.placeholder_value = placeholder.filter(|v| v.is_finite());
        self
    }

    /// Enables half-star (`0.5`) stepping and display.
    pub fn allow_half(mut self, allow_half: bool) -> Self {
        self.allow_half = allow_half;
        self
    }

    /// Allows clicking the currently selected star value (or pressing Delete/Backspace) to clear.
    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    /// Displays the rating without allowing edits while remaining enabled visually.
    pub fn readonly(mut self, readonly: bool) -> Self {
        self.readonly = readonly;
        self
    }

    /// Disables the rating control.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets an optional caption displayed beside the stars.
    pub fn caption(mut self, caption: impl Into<SharedString>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    /// Registers a callback invoked with the requested next rating (`None` when cleared).
    pub fn on_change(
        mut self,
        handler: impl Fn(Option<f32>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Sets the accessible name exposed to Windows UIA.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` (`author_id`).
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Uses a caller-owned [`FocusHandle`].
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus_handle = Some(focus.clone());
        self
    }

    /// Connects a passive [`InteractionSource`] observer.
    pub fn interaction_source(mut self, source: &Entity<InteractionSource>) -> Self {
        self.interaction_source = Some(source.clone());
        self
    }
}

impl RenderOnce for RatingControl {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let strings = current_winui_strings(window, cx);
        let metrics = theme.layout.metrics();
        let is_rtl = theme.layout.direction == Direction::Rtl;
        let interactive = !self.disabled && !self.readonly;
        let hover_state =
            window.use_keyed_state((self.id.clone(), "winui-rating-hover"), cx, |_, _| {
                RatingHoverState::default()
            });
        if !interactive
            && (hover_state.read(cx).hovered || hover_state.read(cx).hovered_rating.is_some())
        {
            hover_state.update(cx, |s, _| {
                s.hovered = false;
                s.hovered_rating = None;
            });
        }
        let hover_preview = hover_state.read(cx).hovered_rating;
        let is_hovered = hover_state.read(cx).hovered;
        let focus_handle = resolve_focus_handle(&self.id, self.focus_handle.as_ref(), window, cx);
        let focus_visible = is_keyboard_focus_visible(&focus_handle, self.disabled, window);

        record_interaction(
            self.interaction_source.as_ref(),
            &self.id,
            interaction_state(is_hovered, false, focus_visible, self.disabled, false),
            window,
            cx,
        );

        let max_f = self.max_rating as f32;
        let step = if self.allow_half { 0.5_f32 } else { 1.0_f32 };
        let is_placeholder = hover_preview.is_none() && self.value.is_none();
        let display_value = hover_preview
            .or(self.value)
            .or(self.placeholder_value)
            .unwrap_or(0.0)
            .clamp(0.0, max_f);

        let motion_spec = if self.disabled {
            MotionSpec::Instant
        } else {
            faster_motion_spec(&theme)
        };
        let animated_display = animate(
            ElementId::NamedChild(self.id.clone().into(), "rating-preview".into()),
            display_value,
            motion_spec,
            window,
            cx,
        );
        let hover_t = animate(
            ElementId::NamedChild(self.id.clone().into(), "rating-hover-mix".into()),
            if interactive && hover_preview.is_some() {
                1.0
            } else {
                0.0
            },
            motion_spec,
            window,
            cx,
        );

        let active_star_color = if self.disabled {
            resolve_color_role(ColorRole::TextFillDisabled, &theme)
        } else {
            let resting = resolve_color_role(
                if is_placeholder {
                    ColorRole::TextFillTertiary
                } else {
                    ColorRole::AccentFillDefault
                },
                &theme,
            );
            let preview_ink = resolve_color_role(ColorRole::AccentFillSecondary, &theme);
            lerp_hsla(resting, preview_ink, hover_t)
        };
        let empty_star_color = resolve_color_role(
            if self.disabled {
                ColorRole::TextFillDisabled
            } else {
                ColorRole::TextFillSecondary
            },
            &theme,
        );
        let caption_color = resolve_color_role(
            if self.disabled {
                ColorRole::TextFillDisabled
            } else {
                ColorRole::TextFillSecondary
            },
            &theme,
        );

        let star_size_f = metrics.checkbox_size;
        let cell_size_f = star_size_f + 4.0;
        let star_gap = px((metrics.item_spacing * 0.5).max(2.0));
        let radius = control_radius();

        let mut stars_row = div().flex().items_center().gap(star_gap);
        if is_rtl {
            stars_row = stars_row.flex_row_reverse();
        } else {
            stars_row = stars_row.flex_row();
        }

        for index in 0..self.max_rating {
            let star_val = (index + 1) as f32;
            let fill_ratio = (animated_display - index as f32).clamp(0.0, 1.0);
            let star_size = px(star_size_f);

            let star_visual: gpui::AnyElement = if fill_ratio >= 0.99 {
                Icon::new(IconName::Star)
                    .filled(true)
                    .size(star_size)
                    .color(active_star_color)
                    .into_any_element()
            } else if fill_ratio > 0.01 {
                // Smoothly clipped partial star overlay (used for half-stars & hover sweep).
                let clip_w = px(star_size_f * fill_ratio);
                let mut half_clip = div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .w(clip_w)
                    .overflow_hidden();
                if is_rtl {
                    half_clip = half_clip.right_0().child(
                        div().absolute().top_0().right_0().child(
                            Icon::new(IconName::Star)
                                .filled(true)
                                .size(star_size)
                                .color(active_star_color),
                        ),
                    );
                } else {
                    half_clip = half_clip.left_0().child(
                        Icon::new(IconName::Star)
                            .filled(true)
                            .size(star_size)
                            .color(active_star_color),
                    );
                }
                div()
                    .relative()
                    .size(star_size)
                    .child(
                        Icon::new(IconName::Star)
                            .size(star_size)
                            .color(empty_star_color),
                    )
                    .child(half_clip)
                    .into_any_element()
            } else {
                Icon::new(IconName::Star)
                    .size(star_size)
                    .color(empty_star_color)
                    .into_any_element()
            };

            let star_id =
                ElementId::NamedChild(self.id.clone().into(), format!("star-{index}").into());
            let mut star_cell = div()
                .id(star_id)
                .test_support()
                .flex()
                .items_center()
                .justify_center()
                .size(px(cell_size_f))
                .rounded(radius)
                .child(star_visual);

            if interactive {
                let hover_cell = hover_state.clone();
                let click_on_change = self.on_change.clone();
                let click_focus = focus_handle.clone();
                let current_value = self.value;
                let clearable = self.clearable;
                let allow_half = self.allow_half;

                star_cell = star_cell
                    .cursor(gpui::CursorStyle::PointingHand)
                    .on_hover(move |entered, window, cx| {
                        let changed = hover_cell.update(cx, |s, _| {
                            let next = entered.then_some(star_val);
                            let changed = s.hovered_rating != next || s.hovered != *entered;
                            s.hovered_rating = next;
                            if *entered {
                                s.hovered = true;
                            }
                            changed
                        });
                        if changed {
                            window.refresh();
                        }
                    })
                    .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                        cx.stop_propagation();
                        click_focus.focus(window, cx);
                        let chosen = if allow_half && event.modifiers.shift {
                            (star_val - 0.5).max(0.5)
                        } else {
                            star_val
                        };
                        let next = if clearable
                            && current_value.is_some_and(|v| (v - chosen).abs() < 0.01)
                        {
                            None
                        } else {
                            Some(chosen)
                        };
                        if let Some(on_change) = &click_on_change {
                            on_change(next, window, cx);
                        }
                    });
            }

            stars_row = stars_row.child(star_cell);
        }

        let current_numeric = self.value.unwrap_or(0.0);
        let a11y_value = match self.value {
            Some(v) if (v - v.round()).abs() < 0.01 => {
                SharedString::from(format!("{} of {}", v.round() as usize, self.max_rating))
            }
            Some(v) => SharedString::from(format!("{v:.1} of {}", self.max_rating)),
            None => SharedString::from(format!("0 of {}", self.max_rating)),
        };
        let a11y_label = self
            .accessibility_label
            .unwrap_or_else(|| SharedString::from(strings.rating.as_ref().to_owned()));
        let focus_visual = focus_visible.then(|| FocusVisual::from_theme(&theme));

        let mut host = div()
            .id(self.id)
            .test_support()
            .role(Role::Slider)
            .aria_label(a11y_label)
            .aria_value(a11y_value)
            .aria_numeric_value(f64::from(current_numeric))
            .aria_min_numeric_value(0.0)
            .aria_max_numeric_value(f64::from(max_f))
            .aria_numeric_value_step(f64::from(step))
            .relative()
            .flex()
            .items_center()
            .gap(px(metrics.item_spacing))
            .p(px(2.0))
            .rounded(radius);

        if is_rtl {
            host = host.flex_row_reverse();
        } else {
            host = host.flex_row();
        }
        if let Some(a11y_id) = self.accessibility_id {
            host = host.accessibility_id(a11y_id);
        }
        if !self.disabled || focus_handle.is_focused(window) {
            host = host.track_focus(&focus_handle.clone().tab_stop(!self.disabled));
        }

        if interactive {
            let clear_hover = hover_state;
            host = host.on_hover(move |hovered, window, cx| {
                let changed = clear_hover.update(cx, |s, _| {
                    let changed =
                        s.hovered != *hovered || (!*hovered && s.hovered_rating.is_some());
                    s.hovered = *hovered;
                    if !*hovered {
                        s.hovered_rating = None;
                    }
                    changed
                });
                if changed {
                    window.refresh();
                }
            });

            if let Some(on_change) = self.on_change {
                let key_change = on_change.clone();
                let inc_change = on_change.clone();
                let dec_change = on_change.clone();
                let set_change = on_change.clone();
                let click_change = on_change;
                let current_val = self.value;
                let clearable = self.clearable;

                host = host
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        if event.keystroke.modifiers.modified() {
                            return;
                        }
                        let right_delta = if is_rtl { -step } else { step };
                        let next = match event.keystroke.key.as_str() {
                            "right" => Some(Some(
                                (current_val.unwrap_or(0.0) + right_delta).clamp(0.0, max_f),
                            )),
                            "left" => Some(Some(
                                (current_val.unwrap_or(0.0) - right_delta).clamp(0.0, max_f),
                            )),
                            "up" => {
                                Some(Some((current_val.unwrap_or(0.0) + step).clamp(0.0, max_f)))
                            }
                            "down" => {
                                Some(Some((current_val.unwrap_or(0.0) - step).clamp(0.0, max_f)))
                            }
                            "home" => Some(if clearable { None } else { Some(step) }),
                            "end" => Some(Some(max_f)),
                            "delete" | "backspace" if clearable => Some(None),
                            _ => None,
                        };
                        if let Some(mut next_val) = next {
                            if next_val == Some(0.0) {
                                next_val = if clearable { None } else { Some(step) };
                            }
                            key_change(next_val, window, cx);
                            cx.stop_propagation();
                        }
                    })
                    .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                        let cur = current_val.unwrap_or(0.0);
                        let next = if cur + step > max_f + 1e-4 {
                            if clearable { None } else { Some(step) }
                        } else {
                            Some((cur + step).clamp(step, max_f))
                        };
                        click_change(next, window, cx);
                        window.refresh();
                    })
                    .on_a11y_action(AccessibleAction::Increment, move |_, window, cx| {
                        let next = (current_val.unwrap_or(0.0) + step).clamp(step, max_f);
                        inc_change(Some(next), window, cx);
                        window.refresh();
                    })
                    .on_a11y_action(AccessibleAction::Decrement, move |_, window, cx| {
                        let raw = (current_val.unwrap_or(0.0) - step).max(0.0);
                        let next = if raw <= 0.0 && clearable {
                            None
                        } else {
                            Some(raw.max(step))
                        };
                        dec_change(next, window, cx);
                        window.refresh();
                    })
                    .on_a11y_action(AccessibleAction::SetValue, move |data, window, cx| {
                        let parsed = match data {
                            Some(ActionData::NumericValue(v)) if v.is_finite() => Some(*v),
                            Some(ActionData::Value(raw)) => raw
                                .split_whitespace()
                                .next()
                                .and_then(|tok| tok.parse::<f64>().ok())
                                .filter(|v| v.is_finite()),
                            _ => None,
                        };
                        if let Some(v) = parsed {
                            let clamped = (v as f32).clamp(0.0, max_f);
                            let snapped = (clamped / step).round() * step;
                            let next = if snapped <= 0.0 && clearable {
                                None
                            } else {
                                Some(snapped.clamp(step, max_f))
                            };
                            set_change(next, window, cx);
                            window.refresh();
                        }
                    });
            }
        }

        host = host.child(stars_row);
        if let Some(caption) = self.caption {
            host = host.child(
                text_style(div(), TypeRole::Caption, window, cx)
                    .text_color(caption_color)
                    .child(caption),
            );
        }
        let corners: Corners<gpui::Pixels> = control_corners();
        host.child(paint_control_chrome(None, corners, focus_visual))
            .a11y_disabled(self.disabled)
    }
}
