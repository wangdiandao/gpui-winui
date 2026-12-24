//! `TextBox`.
//!
//! Port of `DefaultTextBoxStyle` in
//! `controls/dev/CommonStyles/TextBox_themeresources.xaml`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`). See [`super::field`] for
//! the shared template. The `DeleteButton` (`&#xE894;`, `TextBoxIconFontSize`,
//! `TextBoxInnerButtonMargin`, `Width="30"`) is shown in the `ButtonVisible` state:
//! focused, editable, single-line, not wrapping, and not empty.
//!
//! A single-line `TextBox` edits through `gpui-base`'s `InputState`; with
//! `AcceptsReturn` it uses `TextareaState`, growing with its content.

use std::rc::Rc;

use gpui::{App, ElementId, Entity, IntoElement, RenderOnce, SharedString, Window};
use gpui_base::input::{
    InputAccessibility, InputBaseState, InputModeKind, InputState, TextareaState,
};
use gpui_winui_core::theme;
use gpui_winui_icons::Glyph;
use gpui_winui_theme::{Color, Thickness, keys, styles};

use super::field::{
    Callback, EditorHandlers, EditorHost, Field, FieldFont, FieldStyle, FocusHandler, HelperButton,
    TextHandler, content_width, editor_focus, sync_flags, sync_text,
};
use super::text_block::TextWrapping;
use crate::common::pointer::pointer_state;

/// The `DeleteButton` glyph in the template (`Text="&#xE894;"`).
pub(crate) const DELETE_GLYPH: Glyph = Glyph::new('\u{E894}');
/// `DeleteButton` `Width="30"` in `DefaultTextBoxStyle`.
const DELETE_BUTTON_WIDTH: f32 = 30.0;

/// A WinUI `TextBox`: edits plain text on one line, or on several with
/// [`accepts_return`](Self::accepts_return).
///
/// ```
/// use gpui_winui_controls::text::TextBox;
///
/// let name = TextBox::new("name")
///     .header("Name")
///     .placeholder("Your name")
///     .on_text_changed(|text, _, _| println!("{text}"));
/// ```
#[derive(IntoElement)]
pub struct TextBox {
    id: ElementId,
    text: Option<SharedString>,
    header: Option<SharedString>,
    placeholder: Option<SharedString>,
    description: Option<SharedString>,
    disabled: bool,
    read_only: bool,
    accepts_return: bool,
    wrapping: TextWrapping,
    width: Option<f32>,
    min_width: Option<f32>,
    height: Option<f32>,
    min_height: Option<f32>,
    padding: Option<Thickness>,
    font_family: Option<SharedString>,
    font_size: Option<f32>,
    italic: bool,
    foreground: Option<Color>,
    selection_highlight: Option<Color>,
    accessibility_label: Option<SharedString>,
    on_text_changed: Option<TextHandler>,
    on_enter: Option<Callback>,
    on_focus_changed: Option<FocusHandler>,
    begin_edit: Option<SharedString>,
}

impl TextBox {
    /// Creates a text box. Its editing state is retained under `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            text: None,
            header: None,
            placeholder: None,
            description: None,
            disabled: false,
            read_only: false,
            accepts_return: false,
            wrapping: TextWrapping::NoWrap,
            width: None,
            min_width: None,
            height: None,
            min_height: None,
            padding: None,
            font_family: None,
            font_size: None,
            italic: false,
            foreground: None,
            selection_highlight: None,
            accessibility_label: None,
            on_text_changed: None,
            on_enter: None,
            on_focus_changed: None,
            begin_edit: None,
        }
    }

    /// Sets `Text`. When set, the text box shows this text on every render; report
    /// edits back through [`Self::on_text_changed`].
    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = Some(text.into());
        self
    }

    /// Sets `Header`.
    pub fn header(mut self, header: impl Into<SharedString>) -> Self {
        self.header = Some(header.into());
        self
    }

    /// Sets `PlaceholderText`.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Sets `Description`.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets `IsEnabled` to the opposite of `disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets `IsReadOnly`.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// Sets `AcceptsReturn`: a multi-line text box.
    pub fn accepts_return(mut self, accepts_return: bool) -> Self {
        self.accepts_return = accepts_return;
        self
    }

    /// Sets `TextWrapping` (multi-line text boxes).
    pub fn wrapping(mut self, wrapping: TextWrapping) -> Self {
        self.wrapping = wrapping;
        self
    }

    /// Sets `Width`.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Sets `MinHeight`.
    pub fn min_height(mut self, height: f32) -> Self {
        self.min_height = Some(height);
        self
    }

    /// Overrides `Padding`.
    pub fn padding(mut self, padding: Thickness) -> Self {
        self.padding = Some(padding);
        self
    }

    /// Sets `MinWidth`.
    pub fn min_width(mut self, width: f32) -> Self {
        self.min_width = Some(width);
        self
    }

    /// Sets `Height`.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// Sets `FontFamily`.
    pub fn font_family(mut self, family: impl Into<SharedString>) -> Self {
        self.font_family = Some(family.into());
        self
    }

    /// Sets `FontSize`.
    pub fn font_size(mut self, size: f32) -> Self {
        self.font_size = Some(size);
        self
    }

    /// Sets `FontStyle="Italic"`.
    pub fn italic(mut self) -> Self {
        self.italic = true;
        self
    }

    /// Sets `Foreground`.
    pub fn foreground(mut self, color: Color) -> Self {
        self.foreground = Some(color);
        self
    }

    /// Sets `SelectionHighlightColor`.
    pub fn selection_highlight_color(mut self, color: Color) -> Self {
        self.selection_highlight = Some(color);
        self
    }

    /// Sets the accessible name (`AutomationProperties.Name`).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Handles `TextChanged` for user edits, with the new text.
    pub fn on_text_changed(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_text_changed = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for TextBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.accepts_return {
            let wrap = self.wrapping != TextWrapping::NoWrap;
            let host = EditorHost::<gpui_base::input::TextareaMode>::get(
                (self.id.clone(), "editor"),
                window,
                cx,
                move |window, cx| {
                    TextareaState::new(window, cx)
                        .auto_grow(1, usize::MAX)
                        .soft_wrap(wrap)
                },
            );
            let state = host.read(cx).state.clone();
            host.read(cx).set_handlers(self.handlers());
            render_text_box(self, state, false, window, cx)
        } else {
            let host = EditorHost::<gpui_base::input::InputMode>::get(
                (self.id.clone(), "editor"),
                window,
                cx,
                InputState::new,
            );
            let state = host.read(cx).state.clone();
            host.read(cx).set_handlers(self.handlers());
            render_text_box(self, state, true, window, cx)
        }
    }
}

impl TextBox {
    /// Handles Enter in a single-line text box.
    #[cfg_attr(not(feature = "collections"), allow(dead_code))]
    pub(crate) fn on_enter(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_enter = Some(Rc::new(handler));
        self
    }

    /// Shows `text` selected and moves focus into the editor on this render, as a host
    /// that opens the text box as an editor does.
    #[cfg_attr(not(feature = "collections"), allow(dead_code))]
    pub(crate) fn begin_edit(mut self, text: Option<SharedString>) -> Self {
        self.begin_edit = text;
        self
    }

    /// Handles focus arriving (`true`) or leaving the editor.
    #[cfg_attr(not(feature = "collections"), allow(dead_code))]
    pub(crate) fn on_focus_changed(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_focus_changed = Some(Rc::new(handler));
        self
    }
}

impl TextBox {
    fn handlers(&self) -> EditorHandlers {
        EditorHandlers {
            changed: self.on_text_changed.clone(),
            enter: self.on_enter.clone(),
            focus: self.on_focus_changed.clone(),
        }
    }
}

fn render_text_box<M: InputModeKind>(
    text_box: TextBox,
    state: Entity<InputBaseState<M>>,
    single_line: bool,
    window: &mut Window,
    cx: &mut App,
) -> gpui::AnyElement {
    let theme = theme(cx).clone();
    if let Some(text) = &text_box.text {
        sync_text(&state, text, window, cx);
    }
    if let Some(text) = text_box.begin_edit.clone() {
        state.update(cx, |state, cx| {
            state.set_value(text, window, cx);
            state.select_all(window, cx);
        });
        editor_focus(&state, cx).focus(window, cx);
    }
    sync_flags(&state, text_box.disabled, text_box.read_only, cx);
    let value = state.read(cx).value();
    let focus = editor_focus(&state, cx);
    let focused = focus.is_focused(window);
    let pointer = pointer_state((text_box.id.clone(), "pointer"), window, cx);
    let mut style = FieldStyle::new(
        &theme.control_style("TextBox", Some(styles::DEFAULT_TEXT_BOX_STYLE)),
        &theme,
    );
    if let Some(padding) = text_box.padding {
        style.padding = padding;
    }
    if let Some(min_height) = text_box.min_height {
        style.min_height = min_height;
    }
    let font = FieldFont::new(
        &theme,
        text_box.font_family.as_ref(),
        text_box.font_size,
        text_box.italic,
    );
    let measured = if text_box.width.is_none() {
        content_width(&font, &value, text_box.placeholder.as_ref(), window)
    } else {
        gpui::px(0.0)
    };

    // ButtonStates: the DeleteButton shows while focused, editable, single-line,
    // not wrapping, and not empty.
    let show_delete =
        focused && !text_box.disabled && !text_box.read_only && single_line && !value.is_empty();
    let mut trailing = Vec::new();
    if show_delete {
        let clear = state.clone();
        let changed = text_box.on_text_changed.clone();
        let mut button = HelperButton::new(
            (text_box.id.clone(), "DeleteButton"),
            DELETE_GLYPH.char(),
            theme.double(keys::TEXT_BOX_ICON_FONT_SIZE) as f32,
        );
        button.margin = theme.thickness(keys::TEXT_BOX_INNER_BUTTON_MARGIN);
        button.width = Some(DELETE_BUTTON_WIDTH);
        button.border_thickness = style.border_thickness;
        button.corner_radius = style.corner_radius;
        button.on_click = Some(Rc::new(move |window, cx| {
            clear.update(cx, |state, cx| state.set_value("", window, cx));
            if let Some(changed) = &changed {
                changed(&SharedString::default(), window, cx);
            }
        }));
        trailing.push(button.into_any_element());
    }

    let field = Field {
        id: text_box.id.clone(),
        style,
        font,
        header: text_box.header.clone(),
        header_margin: keys::TEXT_BOX_TOP_HEADER_MARGIN,
        description: text_box.description.clone(),
        placeholder: text_box.placeholder.clone(),
        show_placeholder: value.is_empty(),
        disabled: text_box.disabled,
        focused,
        pointer,
        foreground: text_box.foreground,
        selection_highlight: text_box.selection_highlight,
        width: text_box.width,
        min_width: text_box.min_width,
        height: text_box.height,
        content_width: measured,
        corner_radius: None,
        reserve_right: 0.0,
        trailing,
        overlays: Vec::new(),
    };
    let editor_style = field.editor_style(&theme, cx);
    let label = text_box
        .accessibility_label
        .clone()
        .or_else(|| text_box.header.clone());
    let placeholder = text_box.placeholder.clone();
    let role = if single_line {
        gpui::Role::TextInput
    } else {
        gpui::Role::MultilineTextInput
    };
    state.update(cx, |state, _| {
        state.set_editor_style(editor_style);
        state.set_accessibility(
            InputAccessibility::new(Some(role))
                .with_label(label)
                .with_placeholder(placeholder),
        );
    });
    let entity_id = state.entity_id();
    field
        .render(
            state.into_any_element(),
            entity_id,
            focus,
            &theme,
            window,
            cx,
            |frame| frame,
        )
        .into_any_element()
}
