//! `RichEditBox`.
//!
//! Port of `DefaultRichEditBoxStyle` in
//! `controls/dev/CommonStyles/RichEditBox_themeresources.xaml`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`): the text control
//! template (see [`super::field`]) with `TextWrapping="Wrap"`, scrolling content,
//! and no helper buttons. Editing goes through `gpui-base`'s `TextareaState`, which
//! edits plain text: character formatting (`ITextDocument`) and math mode are
//! not available.

use std::rc::Rc;

use gpui::{App, ElementId, IntoElement, RenderOnce, SharedString, Window};
use gpui_base::input::{InputAccessibility, TextareaMode, TextareaState};
use gpui_winui_core::theme;
use gpui_winui_theme::{Color, keys, styles};

use super::field::{
    EditorHandlers, EditorHost, Field, FieldFont, FieldStyle, TextHandler, content_width,
    editor_focus, sync_flags, sync_text,
};
use crate::common::pointer::pointer_state;

/// A WinUI `RichEditBox`: a text editor of several lines. It edits plain text only.
///
/// ```
/// use gpui_winui_controls::text::RichEditBox;
///
/// let notes = RichEditBox::new("notes")
///     .header("Notes")
///     .height(200.0)
///     .on_text_changed(|text, _, _| println!("{text}"));
/// ```
#[derive(IntoElement)]
pub struct RichEditBox {
    id: ElementId,
    text: Option<SharedString>,
    header: Option<SharedString>,
    placeholder: Option<SharedString>,
    disabled: bool,
    read_only: bool,
    width: Option<f32>,
    min_width: Option<f32>,
    height: Option<f32>,
    font_size: Option<f32>,
    foreground: Option<Color>,
    accessibility_label: Option<SharedString>,
    on_text_changed: Option<TextHandler>,
}

impl RichEditBox {
    /// Creates a rich edit box. Its editing state is retained under `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            text: None,
            header: None,
            placeholder: None,
            disabled: false,
            read_only: false,
            width: None,
            min_width: None,
            height: None,
            font_size: None,
            foreground: None,
            accessibility_label: None,
            on_text_changed: None,
        }
    }

    /// Sets the document's character `ForegroundColor` (the whole text: the box edits
    /// plain text).
    pub fn foreground(mut self, color: Color) -> Self {
        self.foreground = Some(color);
        self
    }

    /// Sets the document text. When set, the box shows it on every render.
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

    /// Sets `Width`.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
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

    /// Sets `FontSize`.
    pub fn font_size(mut self, size: f32) -> Self {
        self.font_size = Some(size);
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

impl RenderOnce for RichEditBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let host =
            EditorHost::<TextareaMode>::get((self.id.clone(), "editor"), window, cx, |w, cx| {
                TextareaState::new(w, cx)
                    .auto_grow(1, usize::MAX)
                    .soft_wrap(true)
            });
        let state = host.read(cx).state.clone();
        host.read(cx).set_handlers(EditorHandlers {
            changed: self.on_text_changed.clone(),
            ..EditorHandlers::default()
        });
        if let Some(text) = &self.text {
            sync_text(&state, text, window, cx);
        }
        sync_flags(&state, self.disabled, self.read_only, cx);
        let value = state.read(cx).value();
        let focus = editor_focus(&state, cx);
        let focused = focus.is_focused(window);
        let style = FieldStyle::new(
            &theme.control_style("RichEditBox", Some(styles::DEFAULT_RICH_EDIT_BOX_STYLE)),
            &theme,
        );
        let font = FieldFont::new(&theme, None, self.font_size, false);
        let measured = if self.width.is_none() {
            content_width(&font, &value, self.placeholder.as_ref(), window)
        } else {
            gpui::px(0.0)
        };
        let field = Field {
            id: self.id.clone(),
            style,
            font,
            header: self.header.clone(),
            header_margin: keys::RICH_EDIT_BOX_TOP_HEADER_MARGIN,
            description: None,
            placeholder: self.placeholder.clone(),
            show_placeholder: value.is_empty(),
            disabled: self.disabled,
            focused,
            pointer: pointer_state((self.id.clone(), "pointer"), window, cx),
            foreground: self.foreground,
            selection_highlight: None,
            width: self.width,
            min_width: self.min_width,
            height: self.height,
            content_width: measured,
            corner_radius: None,
            reserve_right: 0.0,
            trailing: Vec::new(),
            overlays: Vec::new(),
        };
        let editor_style = field.editor_style(&theme, cx);
        let label = self
            .accessibility_label
            .clone()
            .or_else(|| self.header.clone());
        let placeholder = self.placeholder.clone();
        state.update(cx, |state, _| {
            state.set_editor_style(editor_style);
            state.set_accessibility(
                InputAccessibility::new(Some(gpui::Role::MultilineTextInput))
                    .with_label(label)
                    .with_placeholder(placeholder),
            );
        });
        let entity_id = state.entity_id();
        field.render(
            state.into_any_element(),
            entity_id,
            focus,
            &theme,
            window,
            cx,
            |frame| frame,
        )
    }
}
