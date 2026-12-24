//! `CheckBox`.
//!
//! Port of `DefaultCheckBoxStyle` in
//! `controls/dev/CommonStyles/CheckBox_themeresources.xaml`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`). The template is a
//! `RootGrid` with two columns: a `CheckBoxSize` square (`NormalRectangle` plus the
//! `CheckGlyph`), vertically centered, and the `ContentPresenter` placed by
//! `Padding`. One `CombinedStates` group (`UncheckedNormal` … `IndeterminateDisabled`)
//! sets every brush; the resources follow the pattern
//! `CheckBox<Part><CheckState><PointerState>`. The glyph is an `AnimatedIcon` of
//! `AnimatedAcceptVisualSource`, which draws and erases the check mark.

use gpui::{
    App, Div, ElementId, IntoElement, ParentElement, RenderOnce, SharedString,
    StatefulInteractiveElement, StyleRefinement, Styled, Window, div, px,
};
use gpui_base::{CheckboxState, StyledExt as _};
use gpui_winui_core::{
    paint::{BackgroundSizing, Chrome, hsla},
    text::TextSpec,
    theme,
    visual_state::CommonState,
};
use gpui_winui_theme::{Brush, CornerRadius, Theme, Thickness, keys};

use crate::{
    basic_input::ToggleState,
    common::{
        animated_visual::{icon, state_name},
        animated_visuals::ACCEPT,
        pointer::{keyboard_focused, pointer_state, retained_focus, track_pointer},
        presenter::{Content, chrome_layer_with_focus},
        style::{StateKeys, StyleExt},
    },
};

type ChangeHandler = Box<dyn Fn(ToggleState, &mut Window, &mut App) + 'static>;

/// The brushes of one `CombinedStates` state.
struct StateBrushes {
    foreground: Brush,
    background: Brush,
    border: Brush,
    check_stroke: Brush,
    check_fill: Brush,
    glyph: Brush,
}

fn brushes(theme: &Theme, check: ToggleState, state: CommonState) -> StateBrushes {
    let part = |part: &str| {
        StateKeys::named(&format!("CheckBox{part}{}", check.name())).brush(theme, state)
    };
    StateBrushes {
        foreground: part("Foreground"),
        background: part("Background"),
        border: part("BorderBrush"),
        check_stroke: part("CheckBackgroundStroke"),
        check_fill: part("CheckBackgroundFill"),
        glyph: part("CheckGlyphForeground"),
    }
}

/// A WinUI `CheckBox`, optionally three-state.
///
/// The check box is controlled: pass the current state to [`checked`](Self::checked) and
/// store the state that [`on_change`](Self::on_change) receives.
///
/// ```
/// # use gpui::{App, IntoElement, Window};
/// use gpui_winui_controls::basic_input::{CheckBox, ToggleState};
///
/// # fn view(agreed: bool, set: impl Fn(ToggleState, &mut Window, &mut App) + 'static) -> impl IntoElement {
/// CheckBox::new("agree").content("I agree").checked(agreed).on_change(set)
/// # }
/// ```
#[derive(IntoElement)]
pub struct CheckBox {
    id: ElementId,
    content: Option<Content>,
    state: ToggleState,
    three_state: bool,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_description: Option<SharedString>,
    on_change: Option<ChangeHandler>,
    style: StyleRefinement,
}

impl CheckBox {
    /// Creates a check box.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            content: None,
            state: ToggleState::Unchecked,
            three_state: false,
            disabled: false,
            accessibility_label: None,
            accessibility_description: None,
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets the content: a string or any element.
    pub fn content(mut self, content: impl Into<Content>) -> Self {
        self.content = Some(content.into());
        self
    }

    /// Sets `IsChecked`: a `bool`, an `Option<bool>` (`None` is indeterminate), or a
    /// [`ToggleState`].
    pub fn checked(mut self, checked: impl Into<ToggleState>) -> Self {
        self.state = checked.into();
        self
    }

    /// Sets `IsThreeState`: clicking cycles through the indeterminate state.
    pub fn three_state(mut self, three_state: bool) -> Self {
        self.three_state = three_state;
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

    /// Sets the accessible description (`AutomationProperties.FullDescription` or
    /// `HelpText`).
    pub fn accessibility_description(mut self, description: impl Into<SharedString>) -> Self {
        self.accessibility_description = Some(description.into());
        self
    }

    /// Handles a click: receives the requested next `IsChecked` value.
    pub fn on_change(
        mut self,
        handler: impl Fn(ToggleState, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }
}

impl Styled for CheckBox {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for CheckBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let style = theme.control_style("CheckBox", None);
        let pointer = pointer_state((self.id.clone(), "pointer"), window, cx);
        let focus = retained_focus((self.id.clone(), "focus"), window, cx);
        let common = pointer.read(cx).common_state(self.disabled);
        let brushes = brushes(&theme, self.state, common);

        let size = theme.double(keys::CHECK_BOX_SIZE) as f32;
        let stroke = theme.double(keys::CHECK_BOX_BORDER_THICKNESS) as f32;
        let radius = style.corner_radius("CornerRadius").unwrap_or_default();
        let padding = style.thickness("Padding").unwrap_or_default();
        let text = TextSpec::control(&theme);

        // `NormalRectangle`: RadiusX/RadiusY bind to the top-left/bottom-right radius.
        let rectangle = Chrome {
            background: brushes.check_fill,
            background_sizing: BackgroundSizing::InnerBorderEdge,
            border_brush: brushes.check_stroke,
            border_thickness: Thickness::uniform(stroke),
            corner_radius: CornerRadius::uniform(radius.top_left),
        };
        // The `AnimatedIcon.State` of each `CombinedStates` state.
        let icon_state = format!(
            "{}{}",
            state_name(common),
            match self.state {
                ToggleState::Unchecked => "Off",
                ToggleState::Checked => "On",
                ToggleState::Indeterminate => "Indeterminate",
            }
        );
        let glyph = icon(
            (self.id.clone(), "glyph"),
            &ACCEPT,
            &icon_state,
            size,
            window,
            cx,
        );
        // `CheckGlyph` Margin="0,1,0,-1"; the indeterminate states reset it to 0.
        let glyph_offset = if self.state == ToggleState::Indeterminate {
            0.0
        } else {
            1.0
        };
        let check_box: Div = div()
            .relative()
            .flex_none()
            .size(px(size))
            .child(chrome_layer_with_focus(rectangle, None, &theme))
            .child(
                glyph
                    .absolute()
                    .left_0()
                    .top(px(glyph_offset))
                    .text_color(hsla(brushes.glyph.representative_color())),
            );

        let next = self.state.toggled(self.three_state);
        let base_state = match self.state {
            ToggleState::Unchecked => CheckboxState::Unchecked,
            ToggleState::Checked => CheckboxState::Checked,
            ToggleState::Indeterminate => CheckboxState::Indeterminate,
        };
        let mut root = gpui_base::Checkbox::new(self.id.clone())
            .state(base_state)
            .track_focus(&focus)
            .disabled(self.disabled);
        if let Some(label) = super::accessible_name(self.accessibility_label, self.content.as_ref())
        {
            root = root.accessibility_label(label);
        }
        if let Some(description) = self.accessibility_description {
            root = root.aria_description(description);
        }
        if let Some(on_change) = self.on_change {
            root = root.on_change(move |_, _, window, cx| on_change(next, window, cx));
        }
        let root = track_pointer(root, &pointer);
        let focus_visual = keyboard_focused(&focus, window).then(|| {
            style
                .thickness("FocusVisualMargin")
                .unwrap_or(Thickness::uniform(-3.0))
        });
        root.relative()
            .flex()
            .flex_row()
            .items_center()
            .flex_none()
            .min_w(px(style.number("MinWidth").unwrap_or_default() as f32))
            .min_h(px(style.number("MinHeight").unwrap_or_default() as f32))
            .font(text.font())
            .text_size(text.size)
            .line_height(text.line_height(window))
            .text_color(hsla(brushes.foreground.representative_color()))
            .child(chrome_layer_with_focus(
                Chrome {
                    background: brushes.background,
                    background_sizing: BackgroundSizing::InnerBorderEdge,
                    border_brush: brushes.border,
                    border_thickness: style.thickness("BorderThickness").unwrap_or_default(),
                    corner_radius: radius,
                },
                focus_visual,
                &theme,
            ))
            .child(check_box)
            .child(
                // `ContentPresenter`: Margin="{TemplateBinding Padding}", VerticalAlignment="Top".
                div()
                    .self_start()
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
