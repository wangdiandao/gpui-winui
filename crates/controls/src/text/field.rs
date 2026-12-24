//! The template shared by the text input controls.
//!
//! `TextBox`, `PasswordBox`, `RichEditBox`, `NumberBox`'s `InputBox`, and
//! `AutoSuggestBox`'s `TextBox` all use the same template structure (for example
//! `DefaultTextBoxStyle` in `controls/dev/CommonStyles/TextBox_themeresources.xaml`,
//! microsoft-ui-xaml `winui3/release/2.5.4-experimental`): a
//! `HeaderContentPresenter` row, a `BorderElement` behind a `ContentElement` and a
//! `PlaceholderTextContentPresenter`, inner helper buttons in extra columns, and a
//! `DescriptionPresenter` row. `CommonStates` are `Normal`, `PointerOver`,
//! `Focused`, and `Disabled`, all with discrete (`KeyTime="0"`) setters.
//!
//! Text editing, the caret, selection, and IME go through `gpui-base`'s
//! `InputState`/`TextareaState`.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    AccessibleAction, AnyElement, App, AppContext, Context, ElementId, Entity, FocusHandle,
    Focusable, InteractiveElement, IntoElement, MouseButton, ParentElement, Pixels, RenderOnce,
    SharedString, StatefulInteractiveElement, Styled, Subscription, TextRun, Window, canvas, div,
    prelude::FluentBuilder as _, px,
};
use gpui_base::{
    A11yDisabledExt as _, RoleOverride, TestSupportExt as _,
    input::{InputBase, InputBaseState, InputEditorStyle, InputEvent, InputModeKind},
};
use gpui_winui_core::{
    focus::report_keyboard_focus_bounds,
    paint::{BackgroundSizing, Chrome, hsla},
    text::TextSpec,
    visual_state::CommonState,
};
use gpui_winui_theme::{Color, CornerRadius, ResourceKey, Style, Theme, Thickness, keys};

use crate::common::{
    pointer::{PointerState, pointer_state, track_pointer},
    style::{StateKeys, StyleExt},
};

/// A text handler.
pub(crate) type TextHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
/// A handler without arguments.
pub(crate) type Callback = Rc<dyn Fn(&mut Window, &mut App)>;
/// A focus change handler (`true` when focus arrives).
pub(crate) type FocusHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// Handlers an editor reports to; replaced on every render.
#[derive(Default, Clone)]
pub(crate) struct EditorHandlers {
    /// The user changed the text.
    pub changed: Option<TextHandler>,
    /// Enter was pressed.
    pub enter: Option<Callback>,
    /// Focus arrived or left.
    pub focus: Option<FocusHandler>,
}

/// A `gpui-base` editor retained for one control, with its event subscription.
pub(crate) struct EditorHost<M: InputModeKind> {
    /// The editing state.
    pub state: Entity<InputBaseState<M>>,
    handlers: Rc<RefCell<EditorHandlers>>,
    _subscription: Subscription,
}

impl<M: InputModeKind> EditorHost<M> {
    /// The editor retained under `id`, created by `create` on first use.
    pub fn get(
        id: impl Into<ElementId>,
        window: &mut Window,
        cx: &mut App,
        create: impl FnOnce(&mut Window, &mut Context<InputBaseState<M>>) -> InputBaseState<M>,
    ) -> Entity<Self> {
        window.use_keyed_state(id, cx, |window, cx| {
            let state = cx.new(|cx| create(window, cx));
            let handlers = Rc::new(RefCell::new(EditorHandlers::default()));
            let subscription = cx.subscribe_in(
                &state,
                window,
                |host: &mut Self, state, event: &InputEvent, window, cx| {
                    let handlers = host.handlers.borrow().clone();
                    match event {
                        InputEvent::Change => {
                            if let Some(changed) = handlers.changed {
                                let value = state.read(cx).value();
                                changed(&value, window, cx);
                            }
                        }
                        InputEvent::PressEnter { .. } => {
                            if let Some(enter) = handlers.enter {
                                enter(window, cx);
                            }
                        }
                        InputEvent::Focus => {
                            if let Some(focus) = handlers.focus {
                                focus(true, window, cx);
                            }
                        }
                        InputEvent::Blur => {
                            if let Some(focus) = handlers.focus {
                                focus(false, window, cx);
                            }
                        }
                    }
                },
            );
            Self {
                state,
                handlers,
                _subscription: subscription,
            }
        })
    }

    /// Replaces the handlers.
    pub fn set_handlers(&self, handlers: EditorHandlers) {
        *self.handlers.borrow_mut() = handlers;
    }
}

/// Makes the editor show `text` unless it already does or IME composition is active.
pub(crate) fn sync_text<M: InputModeKind>(
    state: &Entity<InputBaseState<M>>,
    text: &SharedString,
    window: &mut Window,
    cx: &mut App,
) {
    let current = state.read(cx);
    if current.value() != *text && !current.is_composing() {
        let text = text.clone();
        state.update(cx, |state, cx| state.set_value(text, window, cx));
    }
}

/// Applies `disabled` and `read_only` to the editor when they change.
pub(crate) fn sync_flags<M: InputModeKind>(
    state: &Entity<InputBaseState<M>>,
    disabled: bool,
    read_only: bool,
    cx: &mut App,
) {
    let presentation = state.read(cx).presentation();
    if presentation.is_disabled() != disabled {
        state.update(cx, |state, cx| state.set_disabled(disabled, cx));
    }
    if presentation.is_readonly() != read_only {
        state.update(cx, |state, cx| state.set_readonly(read_only, cx));
    }
}

/// The `CommonStates` of a text control. `Focused` replaces `Pressed`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum FieldState {
    Normal,
    PointerOver,
    Focused,
    Disabled,
}

impl FieldState {
    /// The state for the given flags, in the precedence `TextBox` uses.
    pub fn new(disabled: bool, focused: bool, hovered: bool) -> Self {
        if disabled {
            Self::Disabled
        } else if focused {
            Self::Focused
        } else if hovered {
            Self::PointerOver
        } else {
            Self::Normal
        }
    }

    fn pick(self, keys: [ResourceKey; 4]) -> ResourceKey {
        match self {
            Self::Normal => keys[0],
            Self::PointerOver => keys[1],
            Self::Focused => keys[2],
            Self::Disabled => keys[3],
        }
    }

    /// `BorderElement.Background`.
    pub fn background(self) -> ResourceKey {
        self.pick([
            keys::TEXT_CONTROL_BACKGROUND,
            keys::TEXT_CONTROL_BACKGROUND_POINTER_OVER,
            keys::TEXT_CONTROL_BACKGROUND_FOCUSED,
            keys::TEXT_CONTROL_BACKGROUND_DISABLED,
        ])
    }

    /// `BorderElement.BorderBrush`.
    pub fn border(self) -> ResourceKey {
        self.pick([
            keys::TEXT_CONTROL_BORDER_BRUSH,
            keys::TEXT_CONTROL_BORDER_BRUSH_POINTER_OVER,
            keys::TEXT_CONTROL_BORDER_BRUSH_FOCUSED,
            keys::TEXT_CONTROL_BORDER_BRUSH_DISABLED,
        ])
    }

    /// `ContentElement.Foreground`.
    pub fn foreground(self) -> ResourceKey {
        self.pick([
            keys::TEXT_CONTROL_FOREGROUND,
            keys::TEXT_CONTROL_FOREGROUND_POINTER_OVER,
            keys::TEXT_CONTROL_FOREGROUND_FOCUSED,
            keys::TEXT_CONTROL_FOREGROUND_DISABLED,
        ])
    }

    /// `PlaceholderTextContentPresenter.Foreground`.
    pub fn placeholder(self) -> ResourceKey {
        self.pick([
            keys::TEXT_CONTROL_PLACEHOLDER_FOREGROUND,
            keys::TEXT_CONTROL_PLACEHOLDER_FOREGROUND_POINTER_OVER,
            keys::TEXT_CONTROL_PLACEHOLDER_FOREGROUND_FOCUSED,
            keys::TEXT_CONTROL_PLACEHOLDER_FOREGROUND_DISABLED,
        ])
    }

    /// `HeaderContentPresenter.Foreground`.
    pub fn header(self) -> ResourceKey {
        if self == Self::Disabled {
            keys::TEXT_CONTROL_HEADER_FOREGROUND_DISABLED
        } else {
            keys::TEXT_CONTROL_HEADER_FOREGROUND
        }
    }
}

/// Template values read from a text control's style.
#[derive(Clone, Debug)]
pub(crate) struct FieldStyle {
    pub padding: Thickness,
    pub border_thickness: Thickness,
    pub corner_radius: CornerRadius,
    pub min_height: f32,
    pub min_width: f32,
}

impl FieldStyle {
    /// Reads `style`, falling back to the theme resources the templates bind.
    pub fn new(style: &Style, theme: &Theme) -> Self {
        Self {
            padding: style
                .thickness("Padding")
                .unwrap_or_else(|| theme.thickness(keys::TEXT_CONTROL_THEME_PADDING)),
            border_thickness: style
                .thickness("BorderThickness")
                .unwrap_or_else(|| theme.thickness(keys::TEXT_CONTROL_BORDER_THEME_THICKNESS)),
            corner_radius: style
                .corner_radius("CornerRadius")
                .unwrap_or_else(|| theme.corner_radius(keys::CONTROL_CORNER_RADIUS)),
            min_height: style
                .number("MinHeight")
                .unwrap_or_else(|| theme.double(keys::TEXT_CONTROL_THEME_MIN_HEIGHT))
                as f32,
            min_width: style
                .number("MinWidth")
                .unwrap_or_else(|| theme.double(keys::TEXT_CONTROL_THEME_MIN_WIDTH))
                as f32,
        }
    }
}

/// The font of a text control: family, size, weight, and style.
#[derive(Clone, Debug)]
pub(crate) struct FieldFont {
    pub spec: TextSpec,
    pub italic: bool,
}

impl FieldFont {
    /// `ContentControlThemeFontFamily` at `ControlContentThemeFontSize`, with overrides.
    pub fn new(
        theme: &Theme,
        family: Option<&SharedString>,
        size: Option<f32>,
        italic: bool,
    ) -> Self {
        let mut spec = TextSpec::control(theme);
        if let Some(family) = family {
            spec = TextSpec::new(family, f32::from(spec.size), spec.weight.0);
        }
        if let Some(size) = size {
            spec = spec.with_size(size);
        }
        Self { spec, italic }
    }

    fn font(&self) -> gpui::Font {
        let mut font = self.spec.font();
        if self.italic {
            font.style = gpui::FontStyle::Italic;
        }
        font
    }

    /// The width of `text` on one line.
    pub fn measure(&self, text: &str, window: &Window) -> Pixels {
        if text.is_empty() {
            return px(0.0);
        }
        let line = text.lines().next().unwrap_or_default();
        let run = TextRun {
            len: line.len(),
            font: self.font(),
            color: gpui::black(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        window
            .text_system()
            .shape_line(
                SharedString::from(line.to_owned()),
                self.spec.size,
                &[run],
                None,
            )
            .width
    }

    /// Applies the font to an element.
    pub fn apply<E: Styled>(&self, element: E, window: &Window) -> E {
        let element = element
            .font(self.spec.font())
            .text_size(self.spec.size)
            .line_height(self.spec.line_height(window));
        if self.italic {
            element.italic()
        } else {
            element
        }
    }
}

/// Everything the shared template needs for one frame.
pub(crate) struct Field {
    pub id: ElementId,
    pub style: FieldStyle,
    pub font: FieldFont,
    pub header: Option<SharedString>,
    pub header_margin: ResourceKey,
    pub description: Option<SharedString>,
    pub placeholder: Option<SharedString>,
    pub show_placeholder: bool,
    pub disabled: bool,
    pub focused: bool,
    pub pointer: Entity<PointerState>,
    pub foreground: Option<Color>,
    pub selection_highlight: Option<Color>,
    pub width: Option<f32>,
    pub min_width: Option<f32>,
    pub height: Option<f32>,
    /// The desired width of the text (`max(text, placeholder)`) for auto-sized controls.
    pub content_width: Pixels,
    /// Corner radius override (an open `AutoSuggestBox` squares its interior corners).
    pub corner_radius: Option<CornerRadius>,
    /// Extra right padding reserved inside the content (`NumberBox` inline spin buttons).
    pub reserve_right: f32,
    /// Helper buttons, in column order after the content.
    pub trailing: Vec<AnyElement>,
    /// Elements laid over the border (spin buttons, popups).
    pub overlays: Vec<AnyElement>,
}

impl Field {
    /// The visual state for this frame.
    pub fn state(&self, cx: &App) -> FieldState {
        FieldState::new(self.disabled, self.focused, self.pointer.read(cx).hovered)
    }

    /// The editor style projected into `gpui-base` for this state.
    pub fn editor_style(&self, theme: &Theme, cx: &App) -> InputEditorStyle {
        let state = self.state(cx);
        let foreground = match (state, self.foreground) {
            (FieldState::Disabled, _) | (_, None) => theme.color(state.foreground()),
            (_, Some(color)) => color,
        };
        let selection = self
            .selection_highlight
            .unwrap_or_else(|| theme.color(keys::TEXT_CONTROL_SELECTION_HIGHLIGHT_COLOR));
        InputEditorStyle {
            foreground: hsla(foreground),
            muted_foreground: hsla(theme.color(state.placeholder())),
            selection: hsla(selection),
            caret: hsla(foreground),
            ..InputEditorStyle::default()
        }
    }

    /// Renders the template around `editor`. `frame` customizes the `BorderElement`
    /// frame (key handlers, actions).
    #[allow(clippy::too_many_arguments)]
    pub fn render(
        self,
        editor: AnyElement,
        editor_entity: gpui::EntityId,
        focus: FocusHandle,
        theme: &Theme,
        window: &mut Window,
        cx: &mut App,
        frame: impl FnOnce(InputBase) -> InputBase,
    ) -> gpui::Div {
        let state = self.state(cx);
        let style = &self.style;
        let border = style.border_thickness;
        let focused = state == FieldState::Focused;
        let border_thickness = if focused {
            theme.thickness(keys::TEXT_CONTROL_BORDER_THEME_THICKNESS_FOCUSED)
        } else {
            border
        };
        let chrome = Chrome {
            background: theme.brush(state.background()),
            background_sizing: BackgroundSizing::InnerBorderEdge,
            border_brush: theme.brush(state.border()),
            border_thickness,
            corner_radius: self.corner_radius.unwrap_or(style.corner_radius),
        };
        let padding = style.padding;
        let line_height = self.font.spec.line_height(window);

        let placeholder = self
            .placeholder
            .clone()
            .filter(|_| self.show_placeholder)
            .map(|text| {
                div()
                    .absolute()
                    .inset_0()
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .text_color(hsla(theme.color(state.placeholder())))
                    .child(text)
            });
        let content_min = self.content_width
            + px(padding.left + padding.right + border.left + border.right + self.reserve_right);
        let content = div()
            .relative()
            // As wide as its text, up to the width the control gets: longer text scrolls
            // or wraps.
            .flex_grow(1.0)
            .flex_shrink(1.0)
            .flex_basis(content_min)
            .min_w_0()
            // ContentElement: Margin = BorderThickness, Padding = Padding.
            .pl(px(border.left + padding.left))
            .pr(px(border.right + padding.right + self.reserve_right))
            .pt(px(border.top + padding.top))
            .pb(px(border.bottom + padding.bottom))
            .flex()
            .flex_col()
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h(line_height)
                    .child(editor)
                    .children(placeholder),
            );

        let focus_on_press = focus.clone();
        let frame_element = frame(
            InputBase::new(self.id.clone())
                .role(RoleOverride::Presentational)
                .semantic_owner(editor_entity)
                .disabled(self.disabled)
                .focused(self.focused),
        );
        let frame_element = track_pointer(frame_element, &self.pointer)
            .relative()
            .flex()
            .flex_row()
            .min_h(px(style.min_height))
            .cursor_text()
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                // Clicking the border or padding focuses the editor, as XAML's
                // TextBox handles pointer input over its whole template.
                if !focus_on_press.is_focused(window) {
                    focus_on_press.focus(window, cx);
                }
            })
            .child(
                canvas(
                    |bounds, _, _| bounds,
                    move |bounds, _, window, _| {
                        chrome.paint(bounds, window);
                        // `UseSystemFocusVisuals="False"`: nothing else reports it.
                        if focused {
                            report_keyboard_focus_bounds(bounds);
                        }
                    },
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
            .child(content)
            .children(self.trailing)
            .children(self.overlays);

        let header = self.header.clone().map(|header| {
            let margin = theme.thickness(self.header_margin);
            div()
                .ml(px(margin.left))
                .mt(px(margin.top))
                .mr(px(margin.right))
                .mb(px(margin.bottom))
                .text_color(hsla(theme.color(state.header())))
                .child(header)
        });
        let description = self.description.clone().map(|description| {
            div()
                .text_color(hsla(
                    theme.color(keys::SYSTEM_CONTROL_DESCRIPTION_TEXT_FOREGROUND_BRUSH),
                ))
                .child(description)
        });

        // Header and description use the control's font; the content uses the
        // editor's (possibly overridden) font.
        let control = TextSpec::control(theme);
        let mut root = div()
            .flex()
            .flex_col()
            .flex_none()
            .max_w_full()
            .min_w(px(self.min_width.unwrap_or(style.min_width)))
            .font(control.font())
            .text_size(control.size)
            .line_height(control.line_height(window))
            .children(header);
        if let Some(width) = self.width {
            root = root.w(px(width));
        }
        let frame_element = self.font.apply(frame_element, window).text_color(hsla(
            self.foreground
                .filter(|_| state != FieldState::Disabled)
                .unwrap_or_else(|| theme.color(state.foreground())),
        ));
        root = match self.height {
            Some(height) => root.h(px(height)).child(frame_element.flex_1()),
            None => root.child(frame_element),
        };
        let _ = cx;
        root.children(description)
    }
}

/// The colors of a helper button's `CommonStates`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct HelperColors {
    pub background: StateKeys,
    pub border: StateKeys,
    pub foreground: StateKeys,
}

impl HelperColors {
    /// The `TextControlButton*` resources of `DeleteButtonStyle`, `RevealButtonStyle`,
    /// and `QueryButtonStyle`. Their `Disabled` state hides the button (`Opacity` 0).
    pub fn text_control() -> Self {
        Self {
            background: StateKeys {
                normal: keys::TEXT_CONTROL_BUTTON_BACKGROUND,
                pointer_over: keys::TEXT_CONTROL_BUTTON_BACKGROUND_POINTER_OVER,
                pressed: keys::TEXT_CONTROL_BUTTON_BACKGROUND_PRESSED,
                disabled: keys::TEXT_CONTROL_BUTTON_BACKGROUND,
            },
            border: StateKeys {
                normal: keys::TEXT_CONTROL_BUTTON_BORDER_BRUSH,
                pointer_over: keys::TEXT_CONTROL_BUTTON_BORDER_BRUSH_POINTER_OVER,
                pressed: keys::TEXT_CONTROL_BUTTON_BORDER_BRUSH_PRESSED,
                disabled: keys::TEXT_CONTROL_BUTTON_BORDER_BRUSH,
            },
            foreground: StateKeys {
                normal: keys::TEXT_CONTROL_BUTTON_FOREGROUND,
                pointer_over: keys::TEXT_CONTROL_BUTTON_FOREGROUND_POINTER_OVER,
                pressed: keys::TEXT_CONTROL_BUTTON_FOREGROUND_PRESSED,
                disabled: keys::TEXT_CONTROL_BUTTON_FOREGROUND,
            },
        }
    }

    /// `NumberBoxSpinButtonStyle` (`DefaultRepeatButtonStyle` with the `RepeatButton*`
    /// resources mapped to `TextControlButton*` by `NumberBox`'s `Grid.Resources`).
    pub fn spin_button() -> Self {
        let mut colors = Self::text_control();
        colors.background.disabled = keys::REPEAT_BUTTON_BACKGROUND_DISABLED;
        colors.foreground.disabled = keys::REPEAT_BUTTON_FOREGROUND_DISABLED;
        colors
    }
}

pub(crate) type PressHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// A helper button inside a text control: `DeleteButton`, `RevealButton`,
/// `QueryButton`, and the `NumberBox` spin buttons. Helper buttons are not tab
/// stops and do not take focus from the editor.
#[derive(IntoElement)]
pub(crate) struct HelperButton {
    pub id: ElementId,
    pub glyph: char,
    pub glyph_size: f32,
    pub colors: HelperColors,
    /// The button template's own margin (`TextBoxInnerButtonMargin`, …).
    pub margin: Thickness,
    pub width: Option<f32>,
    pub min_width: Option<f32>,
    pub height: Option<f32>,
    pub border_thickness: Thickness,
    pub corner_radius: CornerRadius,
    pub disabled: bool,
    /// `Disabled` hides the button (`Opacity` 0) instead of dimming it.
    pub hide_when_disabled: bool,
    /// Draws the `Pressed` state regardless of the pointer (a held `RevealButton`).
    pub force_pressed: bool,
    pub on_press: Option<PressHandler>,
    pub on_release: Option<PressHandler>,
    pub on_click: Option<PressHandler>,
    /// The accessible name and what an accessible click does. Without it the button is
    /// not exposed (`AccessibilityView="Raw"`).
    pub accessible: Option<(SharedString, PressHandler)>,
}

impl HelperButton {
    /// A helper button with the `TextControlButton*` colors.
    pub fn new(id: impl Into<ElementId>, glyph: char, glyph_size: f32) -> Self {
        Self {
            id: id.into(),
            glyph,
            glyph_size,
            colors: HelperColors::text_control(),
            margin: Thickness::default(),
            width: None,
            min_width: None,
            height: None,
            border_thickness: Thickness::default(),
            corner_radius: CornerRadius::default(),
            disabled: false,
            hide_when_disabled: true,
            force_pressed: false,
            on_press: None,
            on_release: None,
            on_click: None,
            accessible: None,
        }
    }
}

impl RenderOnce for HelperButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = gpui_winui_core::theme(cx).clone();
        let pointer = pointer_state((self.id.clone(), "pointer"), window, cx);
        let mut state = pointer.read(cx).common_state(self.disabled);
        if self.force_pressed && !self.disabled {
            state = CommonState::Pressed;
        }
        let hidden = self.disabled && self.hide_when_disabled;
        let chrome = Chrome {
            background: self.colors.background.brush(&theme, state),
            background_sizing: BackgroundSizing::InnerBorderEdge,
            border_brush: self.colors.border.brush(&theme, state),
            border_thickness: self.border_thickness,
            corner_radius: self.corner_radius,
        };
        let symbol = TextSpec::symbol(&theme, self.glyph_size);
        let mut inner = div()
            .relative()
            .flex_1()
            .flex()
            .items_center()
            .justify_center()
            .font(symbol.font())
            .text_size(symbol.size)
            .line_height(px(self.glyph_size))
            .text_color(hsla(self.colors.foreground.color(&theme, state)))
            .child(
                canvas(
                    |bounds, _, _| bounds,
                    move |bounds, _, window, _| chrome.paint(bounds, window),
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
            .child(self.glyph.to_string());
        if hidden {
            inner = inner.opacity(0.0);
        }
        let mut button = div()
            .id(self.id.clone())
            .flex_none()
            .flex()
            .cursor_default()
            .pl(px(self.margin.left))
            .pt(px(self.margin.top))
            .pr(px(self.margin.right))
            .pb(px(self.margin.bottom));
        if let Some(width) = self.width {
            button = button.w(px(width));
        }
        if let Some(width) = self.min_width {
            button = button.min_w(px(width));
        }
        if let Some(height) = self.height {
            button = button.h(px(height));
        }
        let button = track_pointer(button, &pointer);
        let disabled = self.disabled;
        let on_press = self.on_press;
        let on_release = self.on_release;
        let on_click = self.on_click;
        let release_out = on_release.clone();
        button
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                // Keep focus in the editor (`IsTabStop="False"`).
                window.prevent_default();
                cx.stop_propagation();
                if !disabled && let Some(on_press) = &on_press {
                    on_press(window, cx);
                }
            })
            // A button disabled while pressed is still released.
            .on_mouse_up(MouseButton::Left, move |_, window, cx| {
                if let Some(on_release) = &on_release {
                    on_release(window, cx);
                }
            })
            .on_mouse_up_out(MouseButton::Left, move |_, window, cx| {
                if let Some(on_release) = &release_out {
                    on_release(window, cx);
                }
            })
            .on_click(move |_, window, cx| {
                if !disabled && let Some(on_click) = &on_click {
                    on_click(window, cx);
                }
            })
            .when_some(self.accessible, |button, (label, invoke)| {
                let button = button.role(gpui::Role::Button).aria_label(label);
                if disabled {
                    return button;
                }
                button.on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    invoke(window, cx)
                })
            })
            .child(inner)
            .test_support()
            .a11y_disabled(disabled)
    }
}

/// Measures the content of an auto-sized text control: the wider of the text
/// and the placeholder.
pub(crate) fn content_width(
    font: &FieldFont,
    text: &str,
    placeholder: Option<&SharedString>,
    window: &Window,
) -> Pixels {
    let text = font.measure(text, window);
    let placeholder = placeholder.map_or(px(0.0), |p| font.measure(p, window));
    text.max(placeholder)
}

/// The focus handle of an editor.
pub(crate) fn editor_focus<M: InputModeKind>(
    state: &Entity<InputBaseState<M>>,
    cx: &App,
) -> FocusHandle {
    state.read(cx).focus_handle(cx)
}
