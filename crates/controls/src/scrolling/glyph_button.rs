//! A template `Button` whose content is one symbol glyph, as the pagers' navigation
//! buttons, pips, and the annotated scroll bar's arrows are. The caller passes the
//! resources each `CommonStates` state sets.

use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, FocusHandle, IntoElement, ParentElement, RenderOnce, SharedString,
    Styled, Window, div, px,
};
use gpui_winui_core::{
    paint::{BackgroundSizing, Chrome},
    text::TextSpec,
    theme,
    visual_state::CommonState,
};
use gpui_winui_theme::{CornerRadius, Thickness};

use crate::common::{
    pointer::{keyboard_focused, pointer_state, retained_focus, track_pointer},
    presenter::Presenter,
    style::StateKeys,
};

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// The resources and metrics of one glyph button.
#[derive(Clone)]
pub(crate) struct GlyphButtonStyle {
    pub background: StateKeys,
    pub border: StateKeys,
    pub foreground: StateKeys,
    pub border_thickness: Thickness,
    pub corner_radius: CornerRadius,
    pub width: f32,
    pub height: f32,
    /// Font size per state (`Normal`, `PointerOver`, `Pressed`); the template may change it.
    pub font_size: [f32; 3],
    /// `ScaleTransform` applied to the glyph while pressed.
    pub pressed_scale: f32,
    /// `FocusVisualMargin`.
    pub focus_margin: Thickness,
}

#[derive(IntoElement)]
pub(crate) struct GlyphButton {
    id: ElementId,
    glyph: char,
    style: GlyphButtonStyle,
    disabled: bool,
    hidden: bool,
    label: Option<SharedString>,
    selected: Option<bool>,
    focus: Option<FocusHandle>,
    tab_stop: bool,
    on_click: Option<ClickHandler>,
}

impl GlyphButton {
    pub fn new(id: impl Into<ElementId>, glyph: char, style: GlyphButtonStyle) -> Self {
        Self {
            id: id.into(),
            glyph,
            style,
            disabled: false,
            hidden: false,
            label: None,
            selected: None,
            focus: None,
            tab_stop: true,
            on_click: None,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// `Opacity="0"`: keeps the layout slot but draws nothing.
    pub fn hidden(mut self, hidden: bool) -> Self {
        self.hidden = hidden;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    pub fn focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    pub fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.tab_stop = tab_stop;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for GlyphButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let pointer = pointer_state((self.id.clone(), "pointer"), window, cx);
        let focus = self
            .focus
            .clone()
            .unwrap_or_else(|| retained_focus((self.id.clone(), "focus"), window, cx));
        let state = pointer.read(cx).common_state(self.disabled);
        let style = &self.style;
        let font_size = match state {
            CommonState::PointerOver => style.font_size[1],
            CommonState::Pressed => style.font_size[2] * style.pressed_scale,
            _ => style.font_size[0],
        };
        let symbol = TextSpec::symbol(&theme, font_size);
        let presenter = Presenter {
            chrome: Chrome {
                background: style.background.brush(&theme, state),
                background_sizing: BackgroundSizing::InnerBorderEdge,
                border_brush: style.border.brush(&theme, state),
                border_thickness: style.border_thickness,
                corner_radius: style.corner_radius,
            },
            padding: Thickness::default(),
            foreground: style.foreground.color(&theme, state),
            text: symbol.clone(),
            focus_visual: (!self.hidden && keyboard_focused(&focus, window))
                .then_some(style.focus_margin),
        };
        let mut button = gpui_base::Button::new(self.id.clone())
            .track_focus(&focus.tab_stop(self.tab_stop && !self.hidden))
            .disabled(self.disabled || self.hidden);
        if let Some(label) = self.label {
            button = button.accessibility_label(label);
        }
        if let Some(selected) = self.selected {
            button = button.selected(selected);
        }
        if let Some(on_click) = self.on_click {
            button = button.on_click(move |event, window, cx| on_click(event, window, cx));
        }
        let button = track_pointer(button, &pointer);
        let element = presenter
            .apply(button, &theme, window)
            .flex_none()
            .w(px(style.width))
            .h(px(style.height))
            .line_height(symbol.size)
            .child(div().child(self.glyph.to_string()));
        if self.hidden {
            element.opacity(0.0)
        } else {
            element
        }
    }
}
