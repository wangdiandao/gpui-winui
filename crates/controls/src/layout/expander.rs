//! `Expander`.
//!
//! Port of `DefaultExpanderStyle`, `ExpanderHeaderDownStyle`, and
//! `ExpanderHeaderUpStyle` in `controls/dev/Expander/Expander.xaml` and
//! `Expander_themeresources.xaml`, with the behavior of `Expander.cpp`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`).
//!
//! The template is a two-row grid: the `ExpanderHeader` toggle button (header content
//! and an `AnimatedIcon` chevron in a 32×32 border) and `ExpanderContentClip`, a
//! clipped border whose `ExpanderContent` slides in and out with the `ExpandStates`
//! storyboards. `ExpandDirection="Up"` swaps the rows.

use std::{
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    AnyElement, App, ElementId, InteractiveElement, IntoElement, ParentElement, Refineable as _,
    RenderOnce, SharedString, StatefulInteractiveElement as _, StyleRefinement, Styled, Window,
    canvas, div, px,
};
use gpui_winui_core::{
    paint::{Chrome, hsla},
    text::TextSpec,
    theme,
    visual_state::CommonState,
};
use gpui_winui_theme::{CornerRadius, Thickness, keys};

use super::alignment::HorizontalAlignment;
use crate::common::{
    animated_visual::{AnimatedVisual, play},
    animated_visuals::CHEVRON_UP_DOWN_SMALL,
    pointer::{keyboard_focused, pointer_state, retained_focus, track_pointer},
    presenter::{Content, Presenter, chrome_layer},
    slide::SlideClip,
    style::{StateKeys, StyleExt},
};

/// `ExpandDown`/`ExpandUp`: `SplineDoubleKeyFrame KeyTime="0:0:0.333"`.
const EXPAND_DURATION: Duration = Duration::from_millis(333);
/// `ExpandDown`/`ExpandUp`: `KeySpline="0.0, 0.0, 0.0, 1.0"`.
const EXPAND_SPLINE: (f32, f32, f32, f32) = (0.0, 0.0, 0.0, 1.0);
/// `CollapseUp`/`CollapseDown`: `SplineDoubleKeyFrame KeyTime="0:0:0.167"`.
const COLLAPSE_DURATION: Duration = Duration::from_millis(167);
/// `CollapseUp`/`CollapseDown`: `KeySpline="1.0, 1.0, 0.0, 1.0"`.
const COLLAPSE_SPLINE: (f32, f32, f32, f32) = (1.0, 1.0, 0.0, 1.0);
/// `CollapseDown`: `Visibility` becomes `Collapsed` at `KeyTime="0:0:0.2"`.
const COLLAPSE_DOWN_HIDE: Duration = Duration::from_millis(200);
/// `CollapseUp`: `Visibility` becomes `Collapsed` at `KeyTime="0:0:0.167"`.
const COLLAPSE_UP_HIDE: Duration = Duration::from_millis(167);

/// `ExpandDirection`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ExpandDirection {
    /// The content opens below the header.
    #[default]
    Down,
    /// The content opens above the header.
    Up,
}

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;
type ChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// A WinUI `Expander`: a header that shows or hides its content.
///
/// The expander is uncontrolled unless [`Expander::expanded`] is set; then
/// [`Expander::on_expanded_change`] reports the requested state.
#[derive(IntoElement)]
pub struct Expander {
    id: ElementId,
    style: StyleRefinement,
    header: Option<Content>,
    content: Option<Content>,
    expanded: Option<bool>,
    direction: ExpandDirection,
    content_alignment: HorizontalAlignment,
    padding: Option<Thickness>,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    on_expanding: Option<Handler>,
    on_collapsed: Option<Handler>,
    on_expanded_change: Option<ChangeHandler>,
}

impl Expander {
    /// Creates a collapsed expander.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            header: None,
            content: None,
            expanded: None,
            direction: ExpandDirection::Down,
            content_alignment: HorizontalAlignment::default(),
            padding: None,
            disabled: false,
            accessibility_label: None,
            on_expanding: None,
            on_collapsed: None,
            on_expanded_change: None,
        }
    }

    /// Sets `Header`: a string or any element.
    pub fn header(mut self, header: impl Into<Content>) -> Self {
        self.header = Some(header.into());
        self
    }

    /// Sets `Content`: a string or any element.
    pub fn content(mut self, content: impl Into<Content>) -> Self {
        self.content = Some(content.into());
        self
    }

    /// Sets `IsExpanded` and makes the expander controlled.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    /// Sets `ExpandDirection`.
    pub fn expand_direction(mut self, direction: ExpandDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Sets `HorizontalContentAlignment` (the content's alignment; `Center` by default,
    /// as for every `Control`).
    pub fn horizontal_content_alignment(mut self, alignment: HorizontalAlignment) -> Self {
        self.content_alignment = alignment;
        self
    }

    /// Overrides `Padding` of the content area.
    pub fn padding(mut self, padding: Thickness) -> Self {
        self.padding = Some(padding);
        self
    }

    /// Sets `IsEnabled` to the opposite of `disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the accessible name (`AutomationProperties.Name`); defaults to a text header.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Handles `Expanding`, raised when the expander starts to open.
    pub fn on_expanding(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_expanding = Some(Rc::new(handler));
        self
    }

    /// Handles `Collapsed`, raised when the expander closes.
    pub fn on_collapsed(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_collapsed = Some(Rc::new(handler));
        self
    }

    /// Reports the requested `IsExpanded` when the header is toggled.
    pub fn on_expanded_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_expanded_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for Expander {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The `ExpandStates` storyboard currently running.
struct ExpandAnimation {
    expanded: bool,
    changed: Option<Instant>,
}

/// `TopCornerRadiusFilterConverter`.
fn top(radius: CornerRadius) -> CornerRadius {
    CornerRadius::new(radius.top_left, radius.top_right, 0.0, 0.0)
}

/// `BottomCornerRadiusFilterConverter`.
fn bottom(radius: CornerRadius) -> CornerRadius {
    CornerRadius::new(0.0, 0.0, radius.bottom_right, radius.bottom_left)
}

fn spline(curve: (f32, f32, f32, f32), t: f32) -> f32 {
    gpui_base::motion::Easing::CubicBezier {
        x1: curve.0,
        y1: curve.1,
        x2: curve.2,
        y2: curve.3,
    }
    .sample(t)
}

impl RenderOnce for Expander {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let style = theme.control_style("Expander", None);
        let header_style = theme.control_style(
            "ToggleButton",
            Some(match self.direction {
                ExpandDirection::Down => gpui_winui_theme::styles::EXPANDER_HEADER_DOWN_STYLE,
                ExpandDirection::Up => gpui_winui_theme::styles::EXPANDER_HEADER_UP_STYLE,
            }),
        );
        let up = self.direction == ExpandDirection::Up;

        let internal = window.use_keyed_state((self.id.clone(), "expanded"), cx, |_, _| false);
        let expanded = self.expanded.unwrap_or(*internal.read(cx));

        // `UpdateExpandState(useTransitions)`: no transition on the first frame.
        let animation = window.use_keyed_state((self.id.clone(), "expand-states"), cx, |_, _| {
            ExpandAnimation {
                expanded,
                changed: None,
            }
        });
        let now = Instant::now();
        let reduce_motion = cx.reduce_motion();
        let changed = animation.update(cx, |animation, _| {
            if animation.expanded != expanded {
                animation.expanded = expanded;
                animation.changed = (!reduce_motion).then_some(now);
            }
            animation.changed
        });
        let elapsed = changed.map(|at| now.saturating_duration_since(at));
        // `TranslateY` as a fraction of `TemplateSettings.ContentHeight`, and visibility.
        let sign = if up { 1.0 } else { -1.0 };
        let (content_visible, translate, animating) = if expanded {
            match elapsed {
                Some(elapsed) if elapsed < EXPAND_DURATION => {
                    let t = elapsed.as_secs_f32() / EXPAND_DURATION.as_secs_f32();
                    (true, sign * (1.0 - spline(EXPAND_SPLINE, t)), true)
                }
                _ => (true, 0.0, false),
            }
        } else {
            let hide = if up {
                COLLAPSE_DOWN_HIDE
            } else {
                COLLAPSE_UP_HIDE
            };
            match elapsed {
                Some(elapsed) if elapsed < hide => {
                    let t = (elapsed.as_secs_f32() / COLLAPSE_DURATION.as_secs_f32()).min(1.0);
                    (true, sign * spline(COLLAPSE_SPLINE, t), true)
                }
                _ => (false, 0.0, false),
            }
        };
        if animating {
            window.request_animation_frame();
        }

        let pointer = pointer_state((self.id.clone(), "pointer"), window, cx);
        let focus = retained_focus((self.id.clone(), "focus"), window, cx);
        let common = pointer.read(cx).common_state(self.disabled);

        // `CommonStates` of the header template (checked and unchecked set the same brushes).
        let header_foreground = StateKeys {
            normal: keys::EXPANDER_HEADER_FOREGROUND,
            pointer_over: keys::EXPANDER_HEADER_FOREGROUND_POINTER_OVER,
            pressed: keys::EXPANDER_HEADER_FOREGROUND_PRESSED,
            disabled: keys::EXPANDER_HEADER_DISABLED_FOREGROUND,
        };
        let header_border = StateKeys {
            normal: keys::EXPANDER_HEADER_BORDER_BRUSH,
            pointer_over: keys::EXPANDER_HEADER_BORDER_POINTER_OVER_BRUSH,
            pressed: keys::EXPANDER_HEADER_BORDER_PRESSED_BRUSH,
            disabled: keys::EXPANDER_HEADER_DISABLED_BORDER_BRUSH,
        };
        let chevron_foreground = StateKeys {
            normal: keys::EXPANDER_CHEVRON_FOREGROUND,
            pointer_over: keys::EXPANDER_CHEVRON_POINTER_OVER_FOREGROUND,
            pressed: keys::EXPANDER_CHEVRON_PRESSED_FOREGROUND,
            disabled: keys::EXPANDER_HEADER_DISABLED_FOREGROUND,
        };
        let chevron_border = StateKeys {
            normal: keys::EXPANDER_CHEVRON_BORDER_BRUSH,
            pointer_over: keys::EXPANDER_CHEVRON_BORDER_POINTER_OVER_BRUSH,
            pressed: keys::EXPANDER_CHEVRON_BORDER_PRESSED_BRUSH,
            disabled: keys::EXPANDER_HEADER_DISABLED_BORDER_BRUSH,
        };
        let chevron_background = StateKeys {
            normal: keys::EXPANDER_CHEVRON_BACKGROUND,
            pointer_over: keys::EXPANDER_CHEVRON_POINTER_OVER_BACKGROUND,
            pressed: keys::EXPANDER_CHEVRON_PRESSED_BACKGROUND,
            disabled: keys::EXPANDER_CHEVRON_BACKGROUND,
        };

        // `AnimatedIcon.State` set by each `CommonStates` state: "On" while checked
        // (Down) or unchecked (Up), "Off" otherwise.
        let on = expanded != up;
        let icon_state = format!(
            "{}{}",
            match common {
                CommonState::PointerOver => "PointerOver",
                CommonState::Pressed => "Pressed",
                CommonState::Normal | CommonState::Disabled => "Normal",
            },
            if on { "On" } else { "Off" }
        );
        let visual: &'static AnimatedVisual = &CHEVRON_UP_DOWN_SMALL;
        let progress = play(
            (self.id.clone(), "chevron"),
            visual,
            &icon_state,
            window,
            cx,
        );

        let radius = style.corner_radius("CornerRadius").unwrap_or_default();
        // `ExpandDown`/`ExpandUp` filter the header corners; collapsed states keep them all.
        let header_radius = match (expanded, up) {
            (false, _) => radius,
            (true, false) => top(radius),
            (true, true) => bottom(radius),
        };
        let min_height = style.number("MinHeight").unwrap_or_default() as f32;
        let min_width = style.number("MinWidth").unwrap_or_default() as f32;

        let presenter = Presenter {
            chrome: Chrome {
                background: theme.brush(keys::EXPANDER_HEADER_BACKGROUND),
                background_sizing: style.background_sizing(),
                border_brush: header_border.brush(&theme, common),
                border_thickness: theme.thickness(keys::EXPANDER_HEADER_BORDER_THICKNESS),
                corner_radius: header_radius,
            },
            padding: header_style
                .thickness("Padding")
                .unwrap_or_else(|| theme.thickness(keys::EXPANDER_HEADER_PADDING)),
            foreground: header_foreground.color(&theme, common),
            text: TextSpec::control(&theme),
            focus_visual: keyboard_focused(&focus, window).then_some(Thickness::default()),
        };

        let chevron_size = theme.double(keys::EXPANDER_CHEVRON_BUTTON_SIZE) as f32;
        let glyph_size = theme.double(keys::EXPANDER_CHEVRON_GLYPH_SIZE) as f32;
        let chevron_margin = theme.thickness(keys::EXPANDER_CHEVRON_MARGIN);
        let chevron_color = hsla(chevron_foreground.color(&theme, common));
        let chevron = div()
            .relative()
            .flex_none()
            .size(px(chevron_size))
            .ml(px(chevron_margin.left))
            .mt(px(chevron_margin.top))
            .mr(px(chevron_margin.right))
            .mb(px(chevron_margin.bottom))
            .flex()
            .items_center()
            .justify_center()
            .child(chrome_layer(Chrome {
                background: chevron_background.brush(&theme, common),
                background_sizing: Default::default(),
                border_brush: chevron_border.brush(&theme, common),
                border_thickness: theme.thickness(keys::EXPANDER_CHEVRON_BORDER_THICKNESS),
                corner_radius: theme.corner_radius(keys::CONTROL_CORNER_RADIUS),
            }))
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        visual.paint(progress, bounds, chevron_color, window)
                    },
                )
                .size(px(glyph_size)),
            );

        let label = self.accessibility_label.clone().or(match &self.header {
            Some(Content::Text(text)) => Some(text.clone()),
            _ => None,
        });
        let next = !expanded;
        let on_click = {
            let internal = internal.clone();
            let controlled = self.expanded.is_some();
            let on_expanding = self.on_expanding.clone();
            let on_collapsed = self.on_collapsed.clone();
            let on_change = self.on_expanded_change.clone();
            move |_: &gpui::ClickEvent, window: &mut Window, cx: &mut App| {
                if !controlled {
                    internal.update(cx, |value, cx| {
                        *value = next;
                        cx.notify();
                    });
                }
                if let Some(on_change) = &on_change {
                    on_change(next, window, cx);
                }
                let event = if next { &on_expanding } else { &on_collapsed };
                if let Some(handler) = event {
                    handler(window, cx);
                }
            }
        };
        let mut button = gpui_base::Button::new((self.id.clone(), "header"))
            .track_focus(&focus)
            .disabled(self.disabled)
            .on_click(on_click);
        if let Some(label) = label {
            button = button.accessibility_label(label);
        }
        let button = track_pointer(button, &pointer)
            .aria_expanded(expanded)
            .min_h(px(min_height));
        let header = presenter
            .apply(button, &theme, window)
            .w_full()
            .justify_start()
            .child(
                // `HorizontalContentAlignment="Stretch"`, `VerticalContentAlignment="Center"`.
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .children(self.header.map(Content::into_any)),
            )
            .child(chevron);

        let content = content_visible.then(|| {
            let padding = self
                .padding
                .or_else(|| style.thickness("Padding"))
                .unwrap_or_default();
            let border = theme.thickness(if up {
                keys::EXPANDER_CONTENT_UP_BORDER_THICKNESS
            } else {
                keys::EXPANDER_CONTENT_DOWN_BORDER_THICKNESS
            });
            let text = TextSpec::control(&theme);
            let presenter = self.content_alignment.apply(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .justify_center()
                    .min_h(px(min_height))
                    .pl(px(border.left + padding.left))
                    .pt(px(border.top + padding.top))
                    .pr(px(border.right + padding.right))
                    .pb(px(border.bottom + padding.bottom))
                    .font(text.font())
                    .text_size(text.size)
                    .line_height(text.line_height(window))
                    .child(chrome_layer(Chrome {
                        background: style
                            .brush("Background")
                            .unwrap_or_else(|| theme.brush(keys::EXPANDER_CONTENT_BACKGROUND)),
                        background_sizing: style.background_sizing(),
                        border_brush: style
                            .brush("BorderBrush")
                            .unwrap_or_else(|| theme.brush(keys::EXPANDER_CONTENT_BORDER_BRUSH)),
                        border_thickness: border,
                        corner_radius: if up { top(radius) } else { bottom(radius) },
                    }))
                    .children(self.content.map(Content::into_any)),
            );
            SlideClip::new(presenter, [0.0, translate])
        });

        let mut root = div()
            .id(self.id.clone())
            .flex()
            .flex_col()
            .min_w(px(min_width));
        root.style().refine(&self.style);
        let content: Option<AnyElement> = content.map(IntoElement::into_any_element);
        let header = header.into_any_element();
        if up {
            root.children(content).child(header)
        } else {
            root.child(header).children(content)
        }
    }
}
