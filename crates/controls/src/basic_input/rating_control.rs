//! `RatingControl`.
//!
//! Port of the `RatingControl` style in `controls/dev/RatingControl/RatingControl.xaml`
//! and `RatingControl.cpp` (microsoft-ui-xaml `winui3/release/2.5.4-experimental`).
//! Two stacks of `MaxRating` glyphs are drawn over each other: the background
//! stack with the unset glyph in `RatingControlUnselectedForeground`, and the
//! foreground stack with the set glyph, clipped to the displayed value and colored
//! by the `CommonStates` state (`Set`, `Placeholder`, `PointerOverSet`, …). Glyphs
//! are laid out at `RatingControlFontSizeForRendering` and scaled by half, so each
//! item takes 24px and draws a 16px glyph; the caption follows 12px after the
//! last glyph.

use std::rc::Rc;

use gpui::{
    AccessibleAction, App, ElementId, Entity, InteractiveElement, IntoElement, KeyDownEvent,
    MouseButton, MouseMoveEvent, MouseUpEvent, ParentElement, RenderOnce, SharedString,
    StatefulInteractiveElement, StyleRefinement, Styled, Window, accesskit::ActionData, canvas,
    div, px,
};
use gpui_base::{A11yDisabledExt as _, StyledExt as _, TestSupportExt as _};
use gpui_winui_core::{
    focus::paint_focus_visual,
    paint::hsla,
    text::{TextSpec, TypeRamp},
    theme,
};
use gpui_winui_theme::{CornerRadius, ResourceKey, keys};

use crate::common::{
    pointer::{keyboard_focused, retained_focus},
    style::StyleExt,
};

/// `MUX_RatingControlDefaultFontInfo` Glyph.
const SET_GLYPH: &str = "\u{E735}";
/// `MUX_RatingControlDefaultFontInfo` UnsetGlyph.
const UNSET_GLYPH: &str = "\u{E734}";
/// The rendering scale: glyphs render at the font size and are scaled to half.
const RENDER_SCALE: f32 = 0.5;
/// `c_captionSpacing`.
const CAPTION_SPACING: f32 = 12.0;
/// `RatingControl.InitialSetValue` default.
const INITIAL_SET_VALUE: f64 = 1.0;

#[derive(Default)]
struct PointerOver {
    over: bool,
    /// The left button went down on the items and has not been released.
    captured: bool,
    /// Pointer x relative to the first item.
    x: f32,
}

type ChangeHandler = Rc<dyn Fn(Option<f64>, &mut Window, &mut App) + 'static>;

/// A WinUI `RatingControl`: shows and sets a star rating.
///
/// The control is controlled: pass the current [`value`](Self::value) and store the value
/// that [`on_change`](Self::on_change) receives.
///
/// ```
/// # use gpui::{App, IntoElement, Window};
/// use gpui_winui_controls::basic_input::RatingControl;
///
/// # fn view(rating: Option<f64>, set: impl Fn(Option<f64>, &mut Window, &mut App) + 'static) -> impl IntoElement {
/// RatingControl::new("rating")
///     .accessibility_label("Rate this album")
///     .value(rating)
///     .on_change(set)
/// # }
/// ```
#[derive(IntoElement)]
pub struct RatingControl {
    id: ElementId,
    value: Option<f64>,
    placeholder: Option<f64>,
    max_rating: u32,
    caption: SharedString,
    clear_enabled: bool,
    read_only: bool,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    on_change: Option<ChangeHandler>,
    style: StyleRefinement,
}

impl RatingControl {
    /// Creates an unset five-star control.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: None,
            placeholder: None,
            max_rating: 5,
            caption: SharedString::default(),
            clear_enabled: true,
            read_only: false,
            disabled: false,
            accessibility_label: None,
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets `Value` (`None` is `-1`, unset).
    pub fn value(mut self, value: Option<f64>) -> Self {
        self.value = value;
        self
    }

    /// Sets `PlaceholderValue` (`None` is `-1`).
    pub fn placeholder_value(mut self, value: Option<f64>) -> Self {
        self.placeholder = value;
        self
    }

    /// Sets `MaxRating`, at least 1.
    pub fn max_rating(mut self, max: u32) -> Self {
        self.max_rating = max.max(1);
        self
    }

    /// Sets `Caption`.
    pub fn caption(mut self, caption: impl Into<SharedString>) -> Self {
        self.caption = caption.into();
        self
    }

    /// Sets `IsClearEnabled`.
    pub fn clear_enabled(mut self, enabled: bool) -> Self {
        self.clear_enabled = enabled;
        self
    }

    /// Sets `IsReadOnly`.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// Sets `IsEnabled` to the opposite of `disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the accessible name (`AutomationProperties.Name`).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Handles `ValueChanged`: receives the requested value (`None` clears it).
    pub fn on_change(
        mut self,
        handler: impl Fn(Option<f64>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for RatingControl {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// `RatingControl::SetRatingTo`: the value a request for `rating` results in, or
/// `None` in the outer option when nothing changes.
fn set_rating_to(
    rating: f64,
    old: Option<f64>,
    max: u32,
    clear_enabled: bool,
    from_pointer: bool,
) -> Option<Option<f64>> {
    let rating = rating.clamp(0.0, f64::from(max));
    if old.is_none() && rating == 0.0 {
        return None;
    }
    Some(if !clear_enabled && rating <= 0.0 {
        Some(1.0)
    } else if Some(rating) == old && clear_enabled && (rating != f64::from(max) || from_pointer) {
        None
    } else if rating > 0.0 {
        Some(rating)
    } else {
        None
    })
}

/// `RatingControlAutomationPeer::get_IValueProvider::Value`: what a screen reader reads.
fn value_text(value: Option<f64>, placeholder: Option<f64>, max: u32) -> String {
    match (value, placeholder) {
        (Some(value), _) => format!("Rating, {value} of {max}"),
        (None, Some(value)) => format!("Community Rating, {value} of {max}"),
        (None, None) => "Rating Unset".into(),
    }
}

/// `RatingControl::ChangeRatingBy`.
fn change_rating_by(change: f64, old: Option<f64>) -> f64 {
    match old {
        None => INITIAL_SET_VALUE,
        Some(value) if value.trunc() != value => {
            if change == -1.0 {
                value.trunc()
            } else {
                value.trunc() + change
            }
        }
        Some(value) => value + change,
    }
}

impl RenderOnce for RatingControl {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let style = theme.control_style("RatingControl", None);
        let pointer: Entity<PointerOver> =
            window.use_keyed_state((self.id.clone(), "pointer"), cx, |_, _| {
                PointerOver::default()
            });
        let focus = retained_focus((self.id.clone(), "focus"), window, cx);
        let font_size = theme.double(keys::RATING_CONTROL_FONT_SIZE_FOR_RENDERING) as f32;
        let item_spacing = theme.double(keys::RATING_CONTROL_ITEM_SPACING) as f32;
        let glyph = font_size * RENDER_SCALE;
        // Each item lays out at the rendering size minus its -8 margin.
        let item_pitch = glyph + item_spacing;
        let max = self.max_rating;
        let rating_width = max as f32 * glyph + max.saturating_sub(1) as f32 * item_spacing;
        let interactive = !self.read_only && !self.disabled;
        let (over, pointer_x) = {
            let pointer = pointer.read(cx);
            (pointer.over && interactive, pointer.x)
        };

        // RatingControl::UpdateRatingItemsAppearance.
        let (shown, color_key): (f64, ResourceKey) = if over {
            let value = (f64::from(pointer_x / rating_width) * f64::from(max)).ceil();
            let key = match (self.value, self.placeholder) {
                (Some(_), _) => keys::RATING_CONTROL_SELECTED_FOREGROUND,
                (None, None) => keys::RATING_CONTROL_POINTER_OVER_PLACEHOLDER_FOREGROUND,
                (None, Some(_)) => keys::RATING_CONTROL_POINTER_OVER_UNSELECTED_FOREGROUND,
            };
            (value, key)
        } else if let Some(value) = self.value {
            (value, keys::RATING_CONTROL_SELECTED_FOREGROUND)
        } else if let Some(placeholder) = self.placeholder {
            (placeholder, keys::RATING_CONTROL_PLACEHOLDER_FOREGROUND)
        } else {
            (0.0, keys::RATING_CONTROL_SELECTED_FOREGROUND)
        };
        let color_key = if self.disabled {
            keys::RATING_CONTROL_DISABLED_SELECTED_FOREGROUND
        } else {
            color_key
        };
        let foreground = hsla(theme.color(color_key));
        let unselected = hsla(theme.color(keys::RATING_CONTROL_UNSELECTED_FOREGROUND));
        let symbol = TextSpec::symbol(&theme, glyph);
        let height = style.number("MinHeight").unwrap_or_default() as f32;

        let mut stars = div()
            .id((self.id.clone(), "items"))
            .relative()
            .flex_none()
            .w(px(rating_width))
            .h(px(height));
        for index in 0..max {
            let fill = (shown - f64::from(index)).clamp(0.0, 1.0) as f32;
            let left = index as f32 * item_pitch;
            let cell = |text: &'static str, color| {
                div()
                    .absolute()
                    .left(px(left))
                    .top(px((height - glyph) / 2.0))
                    .size(px(glyph))
                    .flex()
                    .justify_center()
                    .font(symbol.font())
                    .text_size(symbol.size)
                    .line_height(px(glyph))
                    .text_color(color)
                    .child(text)
            };
            stars = stars.child(cell(UNSET_GLYPH, unselected));
            if fill > 0.0 {
                // The foreground item is clipped to the filled part.
                stars = stars.child(
                    div()
                        .absolute()
                        .left(px(left))
                        .top_0()
                        .h(px(height))
                        .w(px(glyph * fill))
                        .overflow_hidden()
                        .child(cell(SET_GLYPH, foreground).left_0()),
                );
            }
        }

        // The handlers are on the items (`RatingBackgroundStackPanel`), not the caption.
        if interactive {
            let hover = pointer.clone();
            let moved = pointer.clone();
            let down = pointer.clone();
            let origin = window.use_keyed_state((self.id.clone(), "origin"), cx, |_, _| px(0.0));
            let measure = origin.clone();
            let released_origin = origin.clone();
            let on_change = self.on_change.clone();
            let (value, clear_enabled) = (self.value, self.clear_enabled);
            // `OnPointerReleasedBackgroundStackPanel`: a drag off the left side clears.
            let release = Rc::new(
                move |event: &MouseUpEvent, window: &mut Window, cx: &mut App| {
                    if !pointer.update(cx, |state, _| std::mem::take(&mut state.captured)) {
                        return;
                    }
                    let x = f32::from(event.position.x - *released_origin.read(cx));
                    let rating = (f64::from(x / rating_width) * f64::from(max)).ceil();
                    if let (Some(next), Some(on_change)) = (
                        set_rating_to(rating, value, max, clear_enabled, true),
                        on_change.as_ref(),
                    ) {
                        on_change(next, window, cx);
                    }
                },
            );
            let release_out = release.clone();
            stars = stars
                .child(
                    canvas(
                        move |bounds, _, cx| {
                            measure.update(cx, |origin, _| *origin = bounds.origin.x);
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .inset_0(),
                )
                .on_hover(move |hovered, _, cx| {
                    hover.update(cx, |state, cx| {
                        state.over = *hovered;
                        cx.notify();
                    })
                })
                .on_mouse_move(move |event: &MouseMoveEvent, _, cx| {
                    let x = f32::from(event.position.x - *origin.read(cx));
                    moved.update(cx, |state, cx| {
                        state.x = x;
                        cx.notify();
                    })
                })
                .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                    down.update(cx, |state, _| state.captured = true)
                })
                .on_mouse_up(MouseButton::Left, move |event, window, cx| {
                    release(event, window, cx)
                })
                .on_mouse_up_out(MouseButton::Left, move |event, window, cx| {
                    release_out(event, window, cx)
                });
        }

        let caption = (!self.caption.is_empty()).then(|| {
            let text = TextSpec::ramp(&theme, TypeRamp::Caption);
            div()
                .ml(px(CAPTION_SPACING))
                .font(text.font())
                .text_size(text.size)
                .line_height(text.line_height(window))
                .text_color(hsla(theme.color(keys::RATING_CONTROL_CAPTION_FOREGROUND)))
                .child(self.caption.clone())
        });

        let focus_visual = keyboard_focused(&focus, window)
            .then(|| style.thickness("FocusVisualMargin"))
            .flatten();
        let focus_theme = theme.clone();
        let mut root = div()
            .id(self.id.clone())
            .role(gpui::Role::Slider)
            .test_support()
            .aria_value(value_text(self.value, self.placeholder, max))
            .aria_numeric_value(self.value.unwrap_or(0.0))
            .aria_min_numeric_value(0.0)
            .aria_max_numeric_value(f64::from(max))
            .aria_numeric_value_step(1.0)
            .track_focus(&focus.tab_stop(!self.disabled))
            .relative()
            .flex()
            .flex_row()
            .items_center()
            .flex_none()
            .h(px(height))
            .child(
                canvas(
                    |bounds, _, _| bounds,
                    move |bounds, _, window, _| {
                        if let Some(margin) = focus_visual {
                            paint_focus_visual(
                                bounds,
                                CornerRadius::default(),
                                margin,
                                &focus_theme,
                                window,
                            );
                        }
                    },
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
            .child(stars)
            .children(caption);
        if let Some(label) = self.accessibility_label {
            root = root.aria_label(label);
        }
        if interactive {
            let on_change = self.on_change.clone();
            let (value, clear_enabled) = (self.value, self.clear_enabled);
            let request = Rc::new(move |rating: f64, window: &mut Window, cx: &mut App| {
                if let (Some(next), Some(on_change)) = (
                    set_rating_to(rating, value, max, clear_enabled, false),
                    on_change.as_ref(),
                ) {
                    on_change(next, window, cx);
                }
            });
            let (up, down, set) = (request.clone(), request.clone(), request.clone());
            root = root
                .on_a11y_action(AccessibleAction::Increment, move |_, window, cx| {
                    up(change_rating_by(1.0, value), window, cx)
                })
                .on_a11y_action(AccessibleAction::Decrement, move |_, window, cx| {
                    down(change_rating_by(-1.0, value), window, cx)
                })
                .on_a11y_action(AccessibleAction::SetValue, move |data, window, cx| {
                    if let Some(ActionData::NumericValue(rating)) = data
                        && rating.is_finite()
                    {
                        set(*rating, window, cx);
                    }
                });
            root = root.on_key_down(move |event: &KeyDownEvent, window, cx| {
                let rating = match event.keystroke.key.as_str() {
                    "left" | "down" => change_rating_by(-1.0, value),
                    "right" | "up" => change_rating_by(1.0, value),
                    "home" => 0.0,
                    "end" => f64::from(max),
                    _ => return,
                };
                cx.stop_propagation();
                request(rating, window, cx);
            });
        }
        root.refine_style(&self.style).a11y_disabled(self.disabled)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_rating_clears_only_when_enabled() {
        assert_eq!(set_rating_to(3.0, Some(3.0), 5, true, true), Some(None));
        assert_eq!(
            set_rating_to(3.0, Some(3.0), 5, false, true),
            Some(Some(3.0))
        );
        assert_eq!(
            set_rating_to(0.0, Some(2.0), 5, false, false),
            Some(Some(1.0))
        );
        assert_eq!(set_rating_to(0.0, None, 5, true, false), None);
        assert_eq!(change_rating_by(1.0, None), 1.0);
        assert_eq!(change_rating_by(-1.0, Some(2.5)), 2.0);
    }

    #[test]
    fn screen_readers_get_the_rating_as_text() {
        assert_eq!(value_text(Some(3.5), None, 5), "Rating, 3.5 of 5");
        assert_eq!(value_text(None, Some(4.0), 5), "Community Rating, 4 of 5");
        assert_eq!(value_text(None, None, 5), "Rating Unset");
    }
}
