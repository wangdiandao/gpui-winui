//! `ToggleSwitch`.
//!
//! Port of `DefaultToggleSwitchStyle` in
//! `controls/dev/CommonStyles/ToggleSwitch_themeresources.xaml`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`). The template stacks an
//! optional header over a grid of `ToggleSwitchPreContentMargin`, a 20px switch row,
//! and `ToggleSwitchPostContentMargin`; its columns are the 40px switch, a 12px gap,
//! and the `OnContent`/`OffContent` presenters. `CommonStates` set the brushes and
//! animate the knob size; `ToggleStates` fade `SwitchKnobBounds` and `SwitchKnobOn`
//! in and move the knob 20px.

use gpui::{
    App, ElementId, IntoElement, ParentElement, RenderOnce, SharedString, StyleRefinement, Styled,
    Window, div, px,
};
use gpui_base::StyledExt as _;
use gpui_winui_core::{
    paint::{BackgroundSizing, Chrome, hsla},
    text::TextSpec,
    theme,
    visual_state::{CommonState, KeySpline, duration, transition_value},
};
use gpui_winui_theme::{Brush, CornerRadius, Thickness, keys};

use super::accessible_name;
use crate::common::{
    pointer::{keyboard_focused, pointer_state, retained_focus, track_pointer},
    presenter::{Content, chrome_layer_with_focus},
    style::{StateKeys, StyleExt, faded},
};

/// `OuterBorder`/`SwitchKnobBounds` Width in the template.
const TRACK_WIDTH: f32 = 40.0;
/// `OuterBorder`/`SwitchKnobBounds` Height and `SwitchKnob` size in the template.
const TRACK_HEIGHT: f32 = 20.0;
/// The content column gap (`ColumnDefinition Width="12"`).
const CONTENT_GAP: f32 = 12.0;
/// `SwitchAreaGrid` Margin="0,5".
const SWITCH_AREA_MARGIN: f32 = 5.0;
/// `KnobTranslateTransform.X` in the `On` state.
const KNOB_ON_OFFSET: f32 = 20.0;
/// `SwitchKnobOn` CornerRadius="7" and `SwitchKnobOff` RadiusX/RadiusY="7".
const KNOB_RADIUS: f32 = 7.0;

/// `SwitchKnobOn`/`SwitchKnobOff` (width, height) per `CommonStates` state, from the
/// template's `SplineDoubleKeyFrame` values.
fn knob_size(state: CommonState) -> (f32, f32) {
    match state {
        CommonState::Normal | CommonState::Disabled => (12.0, 12.0),
        CommonState::PointerOver => (14.0, 14.0),
        CommonState::Pressed => (17.0, 14.0),
    }
}

type ChangeHandler = Box<dyn Fn(bool, &mut Window, &mut App) + 'static>;

/// A WinUI `ToggleSwitch`: turns one thing on or off.
///
/// The switch is controlled: pass the current state to [`is_on`](Self::is_on) and store
/// the state that [`on_change`](Self::on_change) receives.
///
/// ```
/// # use gpui::{App, IntoElement, Window};
/// use gpui_winui_controls::basic_input::ToggleSwitch;
///
/// # fn view(wifi: bool, set: impl Fn(bool, &mut Window, &mut App) + 'static) -> impl IntoElement {
/// ToggleSwitch::new("wifi").header("Wi-Fi").is_on(wifi).on_change(set)
/// # }
/// ```
#[derive(IntoElement)]
pub struct ToggleSwitch {
    id: ElementId,
    is_on: bool,
    header: Option<Content>,
    on_content: Content,
    off_content: Content,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    on_change: Option<ChangeHandler>,
    style: StyleRefinement,
}

impl ToggleSwitch {
    /// Creates a toggle switch with the default "On"/"Off" content.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            is_on: false,
            header: None,
            on_content: "On".into(),
            off_content: "Off".into(),
            disabled: false,
            accessibility_label: None,
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets `IsOn`.
    pub fn is_on(mut self, is_on: bool) -> Self {
        self.is_on = is_on;
        self
    }

    /// Sets `Header`.
    pub fn header(mut self, header: impl Into<Content>) -> Self {
        self.header = Some(header.into());
        self
    }

    /// Sets `OnContent`.
    pub fn on_content(mut self, content: impl Into<Content>) -> Self {
        self.on_content = content.into();
        self
    }

    /// Sets `OffContent`.
    pub fn off_content(mut self, content: impl Into<Content>) -> Self {
        self.off_content = content.into();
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

    /// Handles `Toggled`: receives the requested `IsOn`.
    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }
}

impl Styled for ToggleSwitch {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

fn rounded(fill: Brush, stroke: Brush, thickness: f32, radius: f32) -> Chrome {
    Chrome {
        background: fill,
        background_sizing: BackgroundSizing::OuterBorderEdge,
        border_brush: stroke,
        border_thickness: Thickness::uniform(thickness),
        corner_radius: CornerRadius::uniform(radius),
    }
}

impl RenderOnce for ToggleSwitch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let style = theme.control_style("ToggleSwitch", None);
        let pointer = pointer_state((self.id.clone(), "pointer"), window, cx);
        let focus = retained_focus((self.id.clone(), "focus"), window, cx);
        let state = pointer.read(cx).common_state(self.disabled);
        let named = |name: &str| StateKeys::named(name).brush(&theme, state);

        let spline = KeySpline::resource(&theme, keys::CONTROL_FAST_OUT_SLOW_IN_KEY_SPLINE);
        let faster = duration(&theme, keys::CONTROL_FASTER_ANIMATION_DURATION);
        let normal = duration(&theme, keys::CONTROL_NORMAL_ANIMATION_DURATION);
        // `ToggleStates`: SwitchKnobBounds/SwitchKnobOn fade in over
        // ControlFasterAnimationDuration with linear key frames.
        let on = transition_value(
            (self.id.clone(), "on"),
            if self.is_on { 1.0 } else { 0.0 },
            faster,
            KeySpline::LINEAR,
            window,
            cx,
        );
        // RepositionThemeAnimation of `SwitchKnob`; ControlNormalAnimationDuration with
        // ControlFastOutSlowInKeySpline is the closest theme timing.
        let knob_x = transition_value(
            (self.id.clone(), "knob-x"),
            if self.is_on { KNOB_ON_OFFSET } else { 0.0 },
            normal,
            spline,
            window,
            cx,
        );
        let size_duration = if state == CommonState::Disabled {
            normal
        } else {
            faster
        };
        let (target_w, target_h) = knob_size(state);
        let knob_w = transition_value(
            (self.id.clone(), "knob-w"),
            target_w,
            size_duration,
            spline,
            window,
            cx,
        );
        let knob_h = transition_value(
            (self.id.clone(), "knob-h"),
            target_h,
            size_duration,
            spline,
            window,
            cx,
        );
        let pressed = state == CommonState::Pressed;

        let outer_stroke = theme.double(keys::TOGGLE_SWITCH_OUTER_BORDER_STROKE_THICKNESS) as f32;
        let on_stroke = theme.double(keys::TOGGLE_SWITCH_ON_STROKE_THICKNESS) as f32;
        let radius = TRACK_HEIGHT / 2.0;
        let track = div()
            .absolute()
            .left_0()
            .top(px(
                theme.double(keys::TOGGLE_SWITCH_PRE_CONTENT_MARGIN) as f32
            ))
            .w(px(TRACK_WIDTH))
            .h(px(TRACK_HEIGHT))
            // OuterBorder
            .child(chrome_layer_with_focus(
                rounded(
                    faded(named("ToggleSwitchFillOff"), 1.0 - on),
                    faded(named("ToggleSwitchStrokeOff"), 1.0 - on),
                    outer_stroke,
                    radius,
                ),
                None,
                &theme,
            ))
            // SwitchKnobBounds
            .child(chrome_layer_with_focus(
                rounded(
                    faded(named("ToggleSwitchFillOn"), on),
                    faded(named("ToggleSwitchStrokeOn"), on),
                    on_stroke,
                    radius,
                ),
                None,
                &theme,
            ))
            .child({
                // SwitchKnob: a 20px cell; SwitchKnobOff Margin="-1,0,0,0" ("3,0,0,0"
                // pressed) and SwitchKnobOn Margin="0,0,1,0" ("0,0,3,0" pressed),
                // both centered horizontally.
                let off_x = if pressed {
                    3.0 + (TRACK_HEIGHT - 3.0 - knob_w) / 2.0
                } else {
                    -1.0 + (TRACK_HEIGHT + 1.0 - knob_w) / 2.0
                };
                let on_x = if pressed {
                    (TRACK_HEIGHT - 3.0 - knob_w) / 2.0
                } else {
                    (TRACK_HEIGHT - 1.0 - knob_w) / 2.0
                };
                let y = (TRACK_HEIGHT - knob_h) / 2.0;
                let knob = |x: f32, chrome: Chrome| {
                    div()
                        .absolute()
                        .left(px(knob_x + x))
                        .top(px(y))
                        .w(px(knob_w))
                        .h(px(knob_h))
                        .child(chrome_layer_with_focus(chrome, None, &theme))
                };
                div()
                    .absolute()
                    .inset_0()
                    .child(knob(
                        off_x,
                        rounded(
                            faded(named("ToggleSwitchKnobFillOff"), 1.0 - on),
                            Brush::Solid(Default::default()),
                            0.0,
                            KNOB_RADIUS.min(knob_h / 2.0),
                        ),
                    ))
                    .child(knob(
                        on_x,
                        rounded(
                            faded(named("ToggleSwitchKnobFillOn"), on),
                            faded(theme.brush(keys::TOGGLE_SWITCH_KNOB_STROKE_ON), on),
                            0.0,
                            KNOB_RADIUS.min(knob_h / 2.0),
                        ),
                    ))
            });

        let content_color = theme.color(if self.disabled {
            keys::TOGGLE_SWITCH_CONTENT_FOREGROUND_DISABLED
        } else {
            keys::TOGGLE_SWITCH_CONTENT_FOREGROUND
        });
        let header_color = theme.color(if self.disabled {
            keys::TOGGLE_SWITCH_HEADER_FOREGROUND_DISABLED
        } else {
            keys::TOGGLE_SWITCH_HEADER_FOREGROUND
        });
        let header_margin = theme.thickness(keys::TOGGLE_SWITCH_TOP_HEADER_MARGIN);
        let row_height = theme.double(keys::TOGGLE_SWITCH_PRE_CONTENT_MARGIN) as f32
            + TRACK_HEIGHT
            + theme.double(keys::TOGGLE_SWITCH_POST_CONTENT_MARGIN) as f32;
        let corner = style.corner_radius("CornerRadius").unwrap_or_default();
        let focus_visual = keyboard_focused(&focus, window).then(|| {
            style
                .thickness("FocusVisualMargin")
                .unwrap_or(Thickness::uniform(-3.0))
        });
        let content = if self.is_on {
            self.on_content
        } else {
            self.off_content
        };
        // `ToggleSwitchAutomationPeer::GetNameCore`: the header, then the shown content
        // unless it is the default "On" or "Off", which the toggle state already says.
        let label = self.accessibility_label.or_else(|| {
            let custom = match &content {
                Content::Text(text) if text == "On" || text == "Off" => None,
                content => accessible_name(None, Some(content)),
            };
            match (accessible_name(None, self.header.as_ref()), custom) {
                (Some(header), Some(content)) => Some(format!("{header} {content}").into()),
                (header, content) => header.or(content),
            }
        });

        let mut switch = gpui_base::Switch::new(self.id.clone())
            .checked(self.is_on)
            .track_focus(&focus)
            .disabled(self.disabled);
        if let Some(label) = label {
            switch = switch.accessibility_label(label);
        }
        if let Some(on_change) = self.on_change {
            switch = switch.on_change(move |on, _, window, cx| on_change(on, window, cx));
        }
        let switch = track_pointer(switch, &pointer);
        let switch_area = switch
            .relative()
            .flex()
            .flex_row()
            .items_center()
            .h(px(row_height))
            .pl(px(TRACK_WIDTH + CONTENT_GAP))
            // SwitchAreaGrid: the focus target, inset by Margin="0,5".
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(px(SWITCH_AREA_MARGIN))
                    .bottom(px(SWITCH_AREA_MARGIN))
                    .child(chrome_layer_with_focus(
                        Chrome {
                            background: named("ToggleSwitchContainerBackground"),
                            background_sizing: BackgroundSizing::InnerBorderEdge,
                            border_brush: Brush::Solid(Default::default()),
                            border_thickness: Thickness::default(),
                            corner_radius: corner,
                        },
                        focus_visual,
                        &theme,
                    )),
            )
            .child(track)
            .child(
                div()
                    .text_color(hsla(content_color))
                    .child(content.into_any()),
            );

        let text = TextSpec::control(&theme);
        div()
            .flex()
            .flex_col()
            .items_start()
            .flex_none()
            .min_w(px(style.number("MinWidth").unwrap_or_default() as f32))
            .font(text.font())
            .text_size(text.size)
            .line_height(text.line_height(window))
            .children(self.header.map(|header| {
                div()
                    .mt(px(header_margin.top))
                    .mb(px(header_margin.bottom))
                    .text_color(hsla(header_color))
                    .child(header.into_any())
            }))
            .child(switch_area)
            .refine_style(&self.style)
    }
}
