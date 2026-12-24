//! `RadioButton`.
//!
//! Port of `DefaultRadioButtonStyle` in
//! `controls/dev/CommonStyles/RadioButton_themeresources.xaml`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`). The template is a
//! `RootGrid` with a 20px column holding three ellipses (`OuterEllipse`,
//! `CheckOuterEllipse`, `CheckGlyph`) and the `PressedCheckGlyph`, top-aligned in a
//! 32px row, and the `ContentPresenter` placed by `Padding`. `CommonStates` set the
//! brushes and animate the glyph size; `CheckStates` swap the outer ellipse and
//! show the glyph.

use gpui::{
    App, ElementId, IntoElement, ParentElement, RenderOnce, SharedString,
    StatefulInteractiveElement, StyleRefinement, Styled, Window, div, px,
};
use gpui_base::StyledExt as _;
use gpui_winui_core::{
    paint::{BackgroundSizing, Chrome, hsla},
    text::TextSpec,
    theme,
    visual_state::{CommonState, KeySpline, duration, transition_value},
};
use gpui_winui_theme::{CornerRadius, Thickness, keys};

use super::accessible_name;
use crate::common::{
    pointer::{keyboard_focused, pointer_state, retained_focus, track_pointer},
    presenter::{Content, chrome_layer_with_focus},
    style::{StateKeys, StyleExt},
};

/// `OuterEllipse`/`CheckOuterEllipse` Width and Height in the template.
const ELLIPSE_SIZE: f32 = 20.0;
/// The ellipse grid's `Height` in the template.
const ELLIPSE_ROW_HEIGHT: f32 = 32.0;
/// `CheckGlyph` size in the `Disabled` state (a literal in the template).
const DISABLED_GLYPH_SIZE: f32 = 14.0;
/// `PressedCheckGlyph` Width and Height before it animates.
const PRESSED_GLYPH_START: f32 = 4.0;

type ChangeHandler = Box<dyn Fn(bool, &mut Window, &mut App) + 'static>;

/// A WinUI `RadioButton`. Radio buttons are mutually exclusive within a
/// [`crate::basic_input::RadioButtons`] group, or by the caller's state.
#[derive(IntoElement)]
pub struct RadioButton {
    id: ElementId,
    content: Option<Content>,
    checked: bool,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_description: Option<SharedString>,
    on_change: Option<ChangeHandler>,
    position: Option<(usize, usize)>,
    style: StyleRefinement,
}

impl RadioButton {
    /// Creates a radio button.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            content: None,
            checked: false,
            disabled: false,
            accessibility_label: None,
            accessibility_description: None,
            on_change: None,
            position: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets the content: a string or any element.
    pub fn content(mut self, content: impl Into<Content>) -> Self {
        self.content = Some(content.into());
        self
    }

    /// Sets `IsChecked`.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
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

    /// Sets the accessible description (`AutomationProperties.FullDescription`).
    pub fn accessibility_description(mut self, description: impl Into<SharedString>) -> Self {
        self.accessibility_description = Some(description.into());
        self
    }

    /// Handles a click on an unchecked radio button: receives `true`.
    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }

    /// Sets the 1-based position and the size of the set, for accessibility.
    pub fn position_in_set(mut self, position: usize, size: usize) -> Self {
        self.position = Some((position, size));
        self
    }
}

impl Styled for RadioButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for RadioButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let style = theme.control_style("RadioButton", None);
        let pointer = pointer_state((self.id.clone(), "pointer"), window, cx);
        let focus = retained_focus((self.id.clone(), "focus"), window, cx);
        let state = pointer.read(cx).common_state(self.disabled);
        let named = |name: &str| StateKeys::named(name).brush(&theme, state);

        let stroke = theme.double(keys::RADIO_BUTTON_BORDER_THEME_THICKNESS) as f32;
        let (outer_stroke, outer_fill) = if self.checked {
            (
                named("RadioButtonOuterEllipseCheckedStroke"),
                named("RadioButtonOuterEllipseCheckedFill"),
            )
        } else {
            (
                named("RadioButtonOuterEllipseStroke"),
                named("RadioButtonOuterEllipseFill"),
            )
        };
        let ellipse = |size: f32, fill, stroke_brush, thickness: f32| {
            div()
                .absolute()
                .size(px(size))
                .left(px((ELLIPSE_SIZE - size) / 2.0))
                .top(px((ELLIPSE_ROW_HEIGHT - size) / 2.0))
                .child(chrome_layer_with_focus(
                    Chrome {
                        background: fill,
                        background_sizing: BackgroundSizing::OuterBorderEdge,
                        border_brush: stroke_brush,
                        border_thickness: Thickness::uniform(thickness),
                        corner_radius: CornerRadius::uniform(size / 2.0),
                    },
                    None,
                    &theme,
                ))
        };

        // `CheckGlyph` Width/Height storyboards in `CommonStates`.
        let spline = KeySpline::resource(&theme, keys::CONTROL_FAST_OUT_SLOW_IN_KEY_SPLINE);
        let normal = duration(&theme, keys::CONTROL_NORMAL_ANIMATION_DURATION);
        let fast = duration(&theme, keys::CONTROL_FAST_ANIMATION_DURATION);
        let (glyph_target, glyph_duration) = match state {
            CommonState::Normal => (theme.double(keys::RADIO_BUTTON_CHECK_GLYPH_SIZE), normal),
            CommonState::PointerOver => (
                theme.double(keys::RADIO_BUTTON_CHECK_GLYPH_POINTER_OVER_SIZE),
                normal,
            ),
            CommonState::Pressed => (
                theme.double(keys::RADIO_BUTTON_CHECK_GLYPH_PRESSED_OVER_SIZE),
                normal,
            ),
            CommonState::Disabled => (f64::from(DISABLED_GLYPH_SIZE), fast),
        };
        let glyph_size = transition_value(
            (self.id.clone(), "glyph"),
            glyph_target as f32,
            glyph_duration,
            spline,
            window,
            cx,
        );
        // `PressedCheckGlyph` grows from 4 to 10 while an unchecked radio is pressed.
        let pressed = state == CommonState::Pressed && !self.checked;
        let pressed_target = if pressed {
            theme.double(keys::RADIO_BUTTON_CHECK_GLYPH_PRESSED_OVER_SIZE) as f32
        } else {
            PRESSED_GLYPH_START
        };
        let pressed_size = transition_value(
            (self.id.clone(), "pressed-glyph"),
            pressed_target,
            if pressed {
                fast
            } else {
                std::time::Duration::ZERO
            },
            spline,
            window,
            cx,
        );

        let mut ellipses = div()
            .relative()
            .flex_none()
            .w(px(ELLIPSE_SIZE))
            .h(px(ELLIPSE_ROW_HEIGHT))
            .child(ellipse(ELLIPSE_SIZE, outer_fill, outer_stroke, stroke));
        if self.checked {
            ellipses = ellipses.child(ellipse(
                glyph_size,
                named("RadioButtonCheckGlyphFill"),
                named("RadioButtonCheckGlyphStrokeChecked"),
                stroke,
            ));
        } else if pressed {
            ellipses = ellipses.child(ellipse(
                pressed_size,
                theme.brush(keys::RADIO_BUTTON_CHECK_GLYPH_FILL),
                theme.brush(keys::RADIO_BUTTON_CHECK_GLYPH_STROKE),
                0.0,
            ));
        }

        let mut root = gpui_base::Radio::new(self.id.clone())
            .checked(self.checked)
            .track_focus(&focus)
            .disabled(self.disabled);
        if let Some(label) = accessible_name(self.accessibility_label, self.content.as_ref()) {
            root = root.accessibility_label(label);
        }
        if let Some(description) = self.accessibility_description {
            root = root.aria_description(description);
        }
        if let Some((position, size)) = self.position {
            root = root.set_position(position, size);
        }
        if let Some(on_change) = self.on_change {
            root = root.on_change(move |checked, _, window, cx| on_change(checked, window, cx));
        }
        let root = track_pointer(root, &pointer);

        let text = TextSpec::control(&theme);
        let padding = style.thickness("Padding").unwrap_or_default();
        let focus_visual = keyboard_focused(&focus, window).then(|| {
            style
                .thickness("FocusVisualMargin")
                .unwrap_or(Thickness::uniform(-3.0))
        });
        root.relative()
            .flex()
            .flex_row()
            .items_start()
            .flex_none()
            .min_w(px(style.number("MinWidth").unwrap_or_default() as f32))
            .font(text.font())
            .text_size(text.size)
            .line_height(text.line_height(window))
            .text_color(hsla(named("RadioButtonForeground").representative_color()))
            .child(chrome_layer_with_focus(
                Chrome {
                    background: named("RadioButtonBackground"),
                    background_sizing: BackgroundSizing::InnerBorderEdge,
                    border_brush: named("RadioButtonBorderBrush"),
                    border_thickness: style.thickness("BorderThickness").unwrap_or_default(),
                    corner_radius: style.corner_radius("CornerRadius").unwrap_or_default(),
                },
                focus_visual,
                &theme,
            ))
            .child(ellipses)
            .child(
                div()
                    .min_w_0()
                    .pl(px(padding.left))
                    .pt(px(padding.top))
                    .pr(px(padding.right))
                    .pb(px(padding.bottom))
                    .children(self.content.map(Content::into_any)),
            )
            .refine_style(&self.style)
    }
}
