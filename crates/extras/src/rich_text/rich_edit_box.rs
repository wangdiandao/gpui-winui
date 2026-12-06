//! WinUI 3 `RichEditBox`: formatted rich-text editor with attributed spans, multi-step undo/redo,
//! `TextControlElevationBorder`, optional docked or `CommandBarFlyout`-style formatting toolbar,
//! and keyboard shortcuts.

use std::{ops::Range, rc::Rc};

use gpui::{
    AccessibleAction, AnyElement, App, BorderStyle, Bounds, ClipboardItem, Context, Corners, Edges,
    ElementId, Entity, FocusHandle, Focusable, FontStyle, FontWeight, HighlightStyle, Hsla,
    InteractiveElement, IntoElement, KeyDownEvent, MouseButton, ParentElement, Pixels, RenderOnce,
    Role, SharedString, StatefulInteractiveElement, StrikethroughStyle, Styled, StyledText,
    TextAlign, Toggled, UnderlineStyle, Window, accesskit::ActionData, canvas, div, px, quad, size,
    transparent_black,
};
use gpui_base::{A11yDisabledExt as _, TestSupportExt as _};
use gpui_winui_components::display::{Icon, TextBlock};
use gpui_winui_foundation::{
    ColorRole, ColorSpec, CornerRadiusRole, Density, Direction, ElevationBorder,
    ElevationBorderRole, FocusVisual, InteractionSource, InteractionState, MaterialSurface,
    ThemeMode, TypeRole, WinUiTheme, current_winui_strings, current_winui_theme,
    resolve_color_role, resolve_color_spec, text_style,
};
use gpui_winui_icons::IconName;

use crate::support::{PointerState, animated_hsla, focus_visual_overlay, is_keyboard_focused};

const MAX_UNDO_HISTORY: usize = 128;

type ChangeCallback = Rc<dyn Fn(&str, &mut Window, &mut App)>;

/// Logical paragraph text alignment inside a [`RichEditDocument`] and [`RichEditBox`].
///
/// Mirrors automatically in right-to-left (`Direction::Rtl`) windows: [`Self::Start`] resolves
/// to left alignment in LTR and right alignment in RTL, while [`Self::End`] resolves to right
/// in LTR and left in RTL.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RichTextAlignment {
    /// Aligns text to the inline-start edge (left in LTR, right in RTL).
    #[default]
    Start,
    /// Centers text horizontally within the editor.
    Center,
    /// Aligns text to the inline-end edge (right in LTR, left in RTL).
    End,
}

impl RichTextAlignment {
    /// Resolves this logical alignment into a physical GPUI [`TextAlign`] for `direction`.
    #[must_use]
    pub const fn to_text_align(self, direction: Direction) -> TextAlign {
        match (self, direction) {
            (Self::Start, Direction::Ltr) | (Self::End, Direction::Rtl) => TextAlign::Left,
            (Self::Center, _) => TextAlign::Center,
            (Self::End, Direction::Ltr) | (Self::Start, Direction::Rtl) => TextAlign::Right,
        }
    }
}

/// Character-level formatting attributes applied to a [`RichEditSpan`] or the active typing caret.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RichTextFormat {
    /// Renders text in bold weight (`FontWeight::BOLD`).
    pub bold: bool,
    /// Renders text in italics (`FontStyle::Italic`).
    pub italic: bool,
    /// Renders text with an underline decoration.
    pub underline: bool,
    /// Renders text with a strikethrough decoration.
    pub strikethrough: bool,
    /// Optional semantic or literal foreground [`ColorSpec`].
    pub foreground: Option<ColorSpec>,
    /// Optional semantic or literal highlight (background) [`ColorSpec`].
    pub highlight: Option<ColorSpec>,
    /// Optional explicit font size in effective pixels (`epx`).
    pub font_size: Option<f32>,
}

impl RichTextFormat {
    /// Creates an unformatted (plain) [`RichTextFormat`].
    #[must_use]
    pub const fn new() -> Self {
        Self {
            bold: false,
            italic: false,
            underline: false,
            strikethrough: false,
            foreground: None,
            highlight: None,
            font_size: None,
        }
    }

    /// Sets bold styling on this format.
    #[must_use]
    pub const fn with_bold(mut self, bold: bool) -> Self {
        self.bold = bold;
        self
    }

    /// Sets italic styling on this format.
    #[must_use]
    pub const fn with_italic(mut self, italic: bool) -> Self {
        self.italic = italic;
        self
    }

    /// Sets underline decoration on this format.
    #[must_use]
    pub const fn with_underline(mut self, underline: bool) -> Self {
        self.underline = underline;
        self
    }

    /// Sets strikethrough decoration on this format.
    #[must_use]
    pub const fn with_strikethrough(mut self, strikethrough: bool) -> Self {
        self.strikethrough = strikethrough;
        self
    }

    /// Sets a foreground [`ColorSpec`] (accepts [`ColorRole`] or [`gpui_winui_foundation::Argb`]).
    #[must_use]
    pub fn with_foreground(mut self, color: impl Into<ColorSpec>) -> Self {
        self.foreground = Some(color.into());
        self
    }

    /// Sets or clears the foreground [`ColorSpec`].
    #[must_use]
    pub fn foreground_opt(mut self, color: Option<ColorSpec>) -> Self {
        self.foreground = color;
        self
    }

    /// Sets a background highlight [`ColorSpec`] (accepts [`ColorRole`] or [`gpui_winui_foundation::Argb`]).
    #[must_use]
    pub fn with_highlight(mut self, color: impl Into<ColorSpec>) -> Self {
        self.highlight = Some(color.into());
        self
    }

    /// Sets or clears the background highlight [`ColorSpec`].
    #[must_use]
    pub fn highlight_opt(mut self, color: Option<ColorSpec>) -> Self {
        self.highlight = color;
        self
    }

    /// Sets an explicit font size in effective pixels (`epx`); non-finite or non-positive values clear it.
    #[must_use]
    pub fn with_font_size(mut self, size: Option<f32>) -> Self {
        self.font_size = sanitize_font_size(size);
        self
    }

    /// Returns `true` when no character formatting attributes are active.
    #[must_use]
    pub fn is_plain(&self) -> bool {
        *self == Self::default()
    }
}

fn sanitize_font_size(size: Option<f32>) -> Option<f32> {
    size.filter(|s| s.is_finite() && *s > 0.0)
        .map(|s| s.clamp(6.0, 144.0))
}

/// A contiguous run of text sharing a single [`RichTextFormat`] inside a [`RichEditDocument`].
#[derive(Clone, Debug, PartialEq)]
pub struct RichEditSpan {
    /// Text content of this attributed run.
    pub text: SharedString,
    /// Character formatting applied to [`Self::text`].
    pub format: RichTextFormat,
}

impl RichEditSpan {
    /// Creates an unformatted text span.
    #[must_use]
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            format: RichTextFormat::default(),
        }
    }

    /// Creates a span with explicit [`RichTextFormat`].
    #[must_use]
    pub fn formatted(text: impl Into<SharedString>, format: RichTextFormat) -> Self {
        Self {
            text: text.into(),
            format: RichTextFormat {
                font_size: sanitize_font_size(format.font_size),
                ..format
            },
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct DocumentSnapshot {
    spans: Vec<RichEditSpan>,
    paragraph_alignments: Vec<RichTextAlignment>,
    anchor: usize,
    cursor: usize,
    active_format: RichTextFormat,
}

#[derive(Clone, Debug)]
struct RenderedParagraph {
    byte_start: usize,
    byte_end: usize,
    alignment: RichTextAlignment,
    spans: Vec<RichEditSpan>,
}

/// Pure-value attributed rich-text document model backing [`RichEditBoxState`] and [`RichEditBox`].
///
/// Stores normalized non-empty [`RichEditSpan`] runs, per-paragraph [`RichTextAlignment`],
/// UTF-8-safe cursor and selection offsets, active typing [`RichTextFormat`], plain-text and
/// Markdown export, and a bounded multi-step Undo/Redo history stack.
#[derive(Clone, Debug)]
pub struct RichEditDocument {
    spans: Vec<RichEditSpan>,
    paragraph_alignments: Vec<RichTextAlignment>,
    anchor: usize,
    cursor: usize,
    active_format: RichTextFormat,
    undo_stack: Vec<DocumentSnapshot>,
    redo_stack: Vec<DocumentSnapshot>,
}

impl Default for RichEditDocument {
    fn default() -> Self {
        Self::new()
    }
}

impl RichEditDocument {
    /// Creates an empty [`RichEditDocument`] with a single [`RichTextAlignment::Start`] paragraph.
    #[must_use]
    pub fn new() -> Self {
        Self {
            spans: Vec::new(),
            paragraph_alignments: vec![RichTextAlignment::Start],
            anchor: 0,
            cursor: 0,
            active_format: RichTextFormat::default(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    /// Creates a [`RichEditDocument`] initialized with plain text and the caret placed at the end.
    #[must_use]
    pub fn from_plain_text(text: impl AsRef<str>) -> Self {
        let normalized = normalize_newlines(text.as_ref());
        let mut doc = Self::new();
        if !normalized.is_empty() {
            let len = normalized.len();
            let para_count = normalized.bytes().filter(|&b| b == b'\n').count() + 1;
            doc.spans.push(RichEditSpan::new(normalized));
            doc.paragraph_alignments = vec![RichTextAlignment::Start; para_count];
            doc.anchor = len;
            doc.cursor = len;
        }
        doc
    }

    /// Creates a [`RichEditDocument`] from an initial sequence of [`RichEditSpan`]s.
    #[must_use]
    pub fn from_spans(spans: impl IntoIterator<Item = RichEditSpan>) -> Self {
        let mut doc = Self::new();
        for mut span in spans {
            let normalized = normalize_newlines(span.text.as_ref());
            if !normalized.is_empty() {
                span.text = SharedString::from(normalized);
                span.format.font_size = sanitize_font_size(span.format.font_size);
                doc.spans.push(span);
            }
        }
        doc.coalesce_spans();
        let para_count = doc
            .spans
            .iter()
            .flat_map(|s| s.text.bytes())
            .filter(|&b| b == b'\n')
            .count()
            + 1;
        doc.paragraph_alignments = vec![RichTextAlignment::Start; para_count];
        let len = doc.byte_len();
        doc.anchor = len;
        doc.cursor = len;
        doc.sync_active_format_to_cursor();
        doc
    }

    /// Returns the normalized attributed spans in document order.
    #[must_use]
    pub fn spans(&self) -> &[RichEditSpan] {
        &self.spans
    }

    /// Returns per-paragraph alignments (always at least one entry, matching newline count + 1).
    #[must_use]
    pub fn paragraph_alignments(&self) -> &[RichTextAlignment] {
        &self.paragraph_alignments
    }

    /// Returns the concatenated plain text of the document.
    #[must_use]
    pub fn plain_text(&self) -> String {
        let mut out = String::with_capacity(self.byte_len());
        for span in &self.spans {
            out.push_str(span.text.as_ref());
        }
        out
    }

    /// Returns `true` when the document contains no characters.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.spans.is_empty()
    }

    /// Returns the total UTF-8 byte length of the document.
    #[must_use]
    pub fn byte_len(&self) -> usize {
        self.spans.iter().map(|s| s.text.len()).sum()
    }

    /// Returns the total Unicode scalar (`char`) count of the document.
    #[must_use]
    pub fn char_count(&self) -> usize {
        self.spans.iter().map(|s| s.text.chars().count()).sum()
    }

    /// Returns the caret byte offset (`cursor`).
    #[must_use]
    pub const fn cursor(&self) -> usize {
        self.cursor
    }

    /// Returns the selection anchor byte offset (`anchor`).
    #[must_use]
    pub const fn anchor(&self) -> usize {
        self.anchor
    }

    /// Returns the ordered UTF-8 byte range of the current selection (`start..end`).
    #[must_use]
    pub fn selection_range(&self) -> Range<usize> {
        self.anchor.min(self.cursor)..self.anchor.max(self.cursor)
    }

    /// Returns `true` when a non-empty text range is selected.
    #[must_use]
    pub fn has_selection(&self) -> bool {
        self.anchor != self.cursor
    }

    /// Returns the currently selected plain text (empty string if selection is collapsed).
    #[must_use]
    pub fn selected_text(&self) -> String {
        let range = self.selection_range();
        if range.is_empty() {
            return String::new();
        }
        let full = self.plain_text();
        full[range].to_owned()
    }

    /// Returns the active typing format used for newly inserted text at a collapsed caret.
    #[must_use]
    pub const fn active_format(&self) -> RichTextFormat {
        self.active_format
    }

    /// Returns the effective formatting of the current selection (or [`Self::active_format`]
    /// when the selection is collapsed).
    ///
    /// Boolean styles (`bold`, `italic`, `underline`, `strikethrough`) are `true` only when every
    /// character in the selection carries that attribute. Optional attributes (`foreground`,
    /// `highlight`, `font_size`) return `Some(v)` only when uniform across the entire selection.
    #[must_use]
    pub fn selection_format(&self) -> RichTextFormat {
        let range = self.selection_range();
        if range.is_empty() {
            return self.active_format;
        }
        let mut first: Option<RichTextFormat> = None;
        let mut offset = 0;
        for span in &self.spans {
            let span_start = offset;
            let span_end = offset + span.text.len();
            offset = span_end;
            if span_end <= range.start || span_start >= range.end {
                continue;
            }
            match &mut first {
                None => first = Some(span.format),
                Some(acc) => {
                    acc.bold &= span.format.bold;
                    acc.italic &= span.format.italic;
                    acc.underline &= span.format.underline;
                    acc.strikethrough &= span.format.strikethrough;
                    if acc.foreground != span.format.foreground {
                        acc.foreground = None;
                    }
                    if acc.highlight != span.format.highlight {
                        acc.highlight = None;
                    }
                    if acc.font_size != span.format.font_size {
                        acc.font_size = None;
                    }
                }
            }
        }
        first.unwrap_or(self.active_format)
    }

    /// Returns the [`RichTextAlignment`] of the paragraph containing the caret.
    #[must_use]
    pub fn current_alignment(&self) -> RichTextAlignment {
        let idx = self.paragraph_index_at(self.cursor);
        self.paragraph_alignments
            .get(idx)
            .copied()
            .unwrap_or(RichTextAlignment::Start)
    }

    /// Returns `true` when at least one undo step is available.
    #[must_use]
    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    /// Returns `true` when at least one redo step is available.
    #[must_use]
    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    /// Sets the collapsed caret position, clamped to a valid UTF-8 character boundary.
    pub fn set_cursor(&mut self, byte_offset: usize) {
        let clamped = self.clamp_to_char_boundary(byte_offset);
        self.anchor = clamped;
        self.cursor = clamped;
        self.sync_active_format_to_cursor();
    }

    /// Sets an explicit selection (`anchor` and `cursor`), clamped to valid UTF-8 boundaries.
    pub fn set_selection(&mut self, anchor: usize, cursor: usize) {
        self.anchor = self.clamp_to_char_boundary(anchor);
        self.cursor = self.clamp_to_char_boundary(cursor);
        self.sync_active_format_to_cursor();
    }

    /// Selects the given UTF-8 byte range (`range.start` as anchor, `range.end` as cursor).
    pub fn select(&mut self, range: Range<usize>) {
        self.set_selection(range.start, range.end);
    }

    /// Selects the entire document.
    pub fn select_all(&mut self) {
        self.anchor = 0;
        self.cursor = self.byte_len();
        self.active_format = self.selection_format();
    }

    /// Replaces the entire document with plain text (recorded on the undo stack).
    pub fn set_plain_text(&mut self, text: impl AsRef<str>) {
        let normalized = normalize_newlines(text.as_ref());
        if self.spans.len() == 1
            && self.spans[0].text.as_ref() == normalized
            && self.spans[0].format.is_plain()
            && self
                .paragraph_alignments
                .iter()
                .all(|&a| a == RichTextAlignment::Start)
        {
            return;
        }
        if self.spans.is_empty() && normalized.is_empty() {
            return;
        }
        self.push_undo();
        self.spans.clear();
        let len = normalized.len();
        let para_count = normalized.bytes().filter(|&b| b == b'\n').count() + 1;
        if !normalized.is_empty() {
            self.spans.push(RichEditSpan::new(normalized));
        }
        self.paragraph_alignments = vec![RichTextAlignment::Start; para_count];
        self.anchor = len;
        self.cursor = len;
        self.active_format = RichTextFormat::default();
    }

    /// Inserts `text` at the caret (replacing any active selection) using [`Self::active_format`].
    pub fn insert_text(&mut self, text: &str) -> bool {
        self.insert_text_with_limit(text, None)
    }

    /// Inserts `text` at the caret while enforcing an optional character limit (`max_length`).
    ///
    /// A `max_length` of `Some(0)` or `None` imposes no limit (matching WinUI 3 `MaxLength`).
    /// Returns `true` if the document changed.
    pub fn insert_text_with_limit(&mut self, text: &str, max_length: Option<usize>) -> bool {
        let normalized = normalize_newlines(text);
        let range = self.selection_range();
        let full = self.plain_text();
        let removed_chars = full[range.clone()].chars().count();
        let current_chars = full.chars().count();
        let base_chars = current_chars.saturating_sub(removed_chars);

        let limited: String = match max_length.filter(|&m| m > 0) {
            Some(limit) => {
                let remaining = limit.saturating_sub(base_chars);
                normalized.chars().take(remaining).collect()
            }
            None => normalized,
        };

        if range.is_empty() && limited.is_empty() {
            return false;
        }

        self.push_undo();
        let insert_at = range.start;
        let fmt = self.active_format;
        if !range.is_empty() {
            self.delete_range_raw(range);
        }
        if !limited.is_empty() {
            self.insert_formatted_raw(insert_at, &limited, fmt);
        }
        let next_pos = insert_at + limited.len();
        self.anchor = next_pos;
        self.cursor = next_pos;
        self.active_format = fmt;
        true
    }

    /// Deletes the active selection, or the single character before the caret if collapsed.
    ///
    /// Returns `true` if the document changed.
    pub fn backspace(&mut self) -> bool {
        let range = self.selection_range();
        if !range.is_empty() {
            self.push_undo();
            let pos = range.start;
            self.delete_range_raw(range);
            self.anchor = pos;
            self.cursor = pos;
            self.sync_active_format_to_cursor();
            return true;
        }
        if self.cursor == 0 {
            return false;
        }
        let prev = self.prev_char_boundary(self.cursor);
        self.push_undo();
        self.delete_range_raw(prev..self.cursor);
        self.anchor = prev;
        self.cursor = prev;
        self.sync_active_format_to_cursor();
        true
    }

    /// Deletes the active selection, or the single character after the caret if collapsed.
    ///
    /// Returns `true` if the document changed.
    pub fn delete_forward(&mut self) -> bool {
        let range = self.selection_range();
        if !range.is_empty() {
            self.push_undo();
            let pos = range.start;
            self.delete_range_raw(range);
            self.anchor = pos;
            self.cursor = pos;
            self.sync_active_format_to_cursor();
            return true;
        }
        let total = self.byte_len();
        if self.cursor >= total {
            return false;
        }
        let next = self.next_char_boundary(self.cursor);
        self.push_undo();
        self.delete_range_raw(self.cursor..next);
        self.anchor = self.cursor;
        self.sync_active_format_to_cursor();
        true
    }

    /// Toggles bold styling on the current selection, or on [`Self::active_format`] when collapsed.
    pub fn toggle_bold(&mut self) {
        let target = !self.selection_format().bold;
        self.apply_format_change(|fmt| fmt.bold = target);
    }

    /// Toggles italic styling on the current selection, or on [`Self::active_format`] when collapsed.
    pub fn toggle_italic(&mut self) {
        let target = !self.selection_format().italic;
        self.apply_format_change(|fmt| fmt.italic = target);
    }

    /// Toggles underline decoration on the current selection, or on [`Self::active_format`] when collapsed.
    pub fn toggle_underline(&mut self) {
        let target = !self.selection_format().underline;
        self.apply_format_change(|fmt| fmt.underline = target);
    }

    /// Toggles strikethrough decoration on the current selection, or on [`Self::active_format`] when collapsed.
    pub fn toggle_strikethrough(&mut self) {
        let target = !self.selection_format().strikethrough;
        self.apply_format_change(|fmt| fmt.strikethrough = target);
    }

    /// Sets or clears foreground color on the current selection, or on [`Self::active_format`] when collapsed.
    pub fn set_foreground(&mut self, color: Option<ColorSpec>) {
        self.apply_format_change(|fmt| fmt.foreground = color);
    }

    /// Sets or clears background highlight color on the current selection, or on [`Self::active_format`] when collapsed.
    pub fn set_highlight(&mut self, color: Option<ColorSpec>) {
        self.apply_format_change(|fmt| fmt.highlight = color);
    }

    /// Sets or clears explicit font size (`epx`) on the current selection, or on [`Self::active_format`] when collapsed.
    pub fn set_font_size(&mut self, size: Option<f32>) {
        let sanitized = sanitize_font_size(size);
        self.apply_format_change(|fmt| fmt.font_size = sanitized);
    }

    /// Clears all character formatting on the current selection, or on [`Self::active_format`] when collapsed.
    pub fn clear_formatting(&mut self) {
        self.apply_format_change(|fmt| *fmt = RichTextFormat::default());
    }

    /// Sets [`RichTextAlignment`] for every paragraph touched by the current selection (or caret).
    pub fn set_alignment(&mut self, alignment: RichTextAlignment) {
        let range = self.selection_range();
        let start_para = self.paragraph_index_at(range.start);
        let end_para = self.paragraph_index_at(range.end);
        let needs_change = (start_para..=end_para)
            .any(|idx| self.paragraph_alignments.get(idx).copied() != Some(alignment));
        if !needs_change {
            return;
        }
        self.push_undo();
        for idx in start_para..=end_para {
            if let Some(slot) = self.paragraph_alignments.get_mut(idx) {
                *slot = alignment;
            }
        }
    }

    /// Reverts the most recent document edit from the undo stack.
    ///
    /// Returns `true` if a snapshot was restored.
    pub fn undo(&mut self) -> bool {
        let Some(prev) = self.undo_stack.pop() else {
            return false;
        };
        let current = self.snapshot();
        self.redo_stack.push(current);
        self.restore(prev);
        true
    }

    /// Reapplies the most recently undone edit from the redo stack.
    ///
    /// Returns `true` if a snapshot was restored.
    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo_stack.pop() else {
            return false;
        };
        let current = self.snapshot();
        self.undo_stack.push(current);
        self.restore(next);
        true
    }

    /// Moves the caret one Unicode scalar toward the start of the document (or collapses selection).
    pub fn move_left(&mut self, extend: bool) {
        if !extend && self.has_selection() {
            let start = self.selection_range().start;
            self.anchor = start;
            self.cursor = start;
            self.sync_active_format_to_cursor();
            return;
        }
        let next = self.prev_char_boundary(self.cursor);
        self.cursor = next;
        if !extend {
            self.anchor = next;
        }
        self.sync_active_format_to_cursor();
    }

    /// Moves the caret one Unicode scalar toward the end of the document (or collapses selection).
    pub fn move_right(&mut self, extend: bool) {
        if !extend && self.has_selection() {
            let end = self.selection_range().end;
            self.anchor = end;
            self.cursor = end;
            self.sync_active_format_to_cursor();
            return;
        }
        let next = self.next_char_boundary(self.cursor);
        self.cursor = next;
        if !extend {
            self.anchor = next;
        }
        self.sync_active_format_to_cursor();
    }

    /// Moves the caret up one paragraph while preserving the horizontal character column.
    pub fn move_up(&mut self, extend: bool) {
        let full = self.plain_text();
        let (line_start, _) = line_bounds_at(&full, self.cursor);
        if line_start == 0 {
            self.cursor = 0;
        } else {
            let col_chars = full[line_start..self.cursor].chars().count();
            let prev_line_end = line_start - 1; // byte index of preceding '\n'
            let (prev_start, _) = line_bounds_at(&full, prev_line_end);
            self.cursor = byte_offset_for_char_column(&full, prev_start, prev_line_end, col_chars);
        }
        if !extend {
            self.anchor = self.cursor;
        }
        self.sync_active_format_to_cursor();
    }

    /// Moves the caret down one paragraph while preserving the horizontal character column.
    pub fn move_down(&mut self, extend: bool) {
        let full = self.plain_text();
        let (line_start, line_end) = line_bounds_at(&full, self.cursor);
        if line_end >= full.len() {
            self.cursor = full.len();
        } else {
            let col_chars = full[line_start..self.cursor].chars().count();
            let next_start = line_end + 1;
            let (_, next_end) = line_bounds_at(&full, next_start);
            self.cursor = byte_offset_for_char_column(&full, next_start, next_end, col_chars);
        }
        if !extend {
            self.anchor = self.cursor;
        }
        self.sync_active_format_to_cursor();
    }

    /// Moves the caret to the start of the current paragraph (`Home`).
    pub fn move_line_start(&mut self, extend: bool) {
        let full = self.plain_text();
        let (line_start, _) = line_bounds_at(&full, self.cursor);
        self.cursor = line_start;
        if !extend {
            self.anchor = line_start;
        }
        self.sync_active_format_to_cursor();
    }

    /// Moves the caret to the end of the current paragraph (`End`).
    pub fn move_line_end(&mut self, extend: bool) {
        let full = self.plain_text();
        let (_, line_end) = line_bounds_at(&full, self.cursor);
        self.cursor = line_end;
        if !extend {
            self.anchor = line_end;
        }
        self.sync_active_format_to_cursor();
    }

    /// Moves the caret to the start of the document (`Ctrl+Home`).
    pub fn move_doc_start(&mut self, extend: bool) {
        self.cursor = 0;
        if !extend {
            self.anchor = 0;
        }
        self.sync_active_format_to_cursor();
    }

    /// Moves the caret to the end of the document (`Ctrl+End`).
    pub fn move_doc_end(&mut self, extend: bool) {
        let end = self.byte_len();
        self.cursor = end;
        if !extend {
            self.anchor = end;
        }
        self.sync_active_format_to_cursor();
    }

    /// Exports this rich-text document to Markdown (`**bold**`, `*italic*`, `***both***`,
    /// `~~strike~~`, and `<u>underline</u>`), preserving paragraph breaks.
    #[must_use]
    pub fn to_markdown(&self) -> String {
        let paragraphs = self.slice_paragraphs();
        paragraphs
            .into_iter()
            .map(|para| {
                let mut line = String::new();
                for span in para.spans {
                    format_span_markdown(span.text.as_ref(), span.format, &mut line);
                }
                line
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn apply_format_change(&mut self, mutator: impl Fn(&mut RichTextFormat)) {
        let range = self.selection_range();
        if range.is_empty() {
            mutator(&mut self.active_format);
            return;
        }
        self.push_undo();
        let mut next_spans = Vec::with_capacity(self.spans.len() + 2);
        let mut offset = 0;
        for span in &self.spans {
            let span_start = offset;
            let span_end = offset + span.text.len();
            offset = span_end;

            if span_end <= range.start || span_start >= range.end {
                next_spans.push(span.clone());
                continue;
            }
            let text = span.text.as_ref();
            let overlap_start = range.start.max(span_start) - span_start;
            let overlap_end = range.end.min(span_end) - span_start;

            if overlap_start > 0 {
                next_spans.push(RichEditSpan::formatted(
                    text[..overlap_start].to_owned(),
                    span.format,
                ));
            }
            if overlap_start < overlap_end {
                let mut updated = span.format;
                mutator(&mut updated);
                next_spans.push(RichEditSpan::formatted(
                    text[overlap_start..overlap_end].to_owned(),
                    updated,
                ));
            }
            if overlap_end < text.len() {
                next_spans.push(RichEditSpan::formatted(
                    text[overlap_end..].to_owned(),
                    span.format,
                ));
            }
        }
        self.spans = next_spans;
        self.coalesce_spans();
        mutator(&mut self.active_format);
    }

    fn insert_formatted_raw(&mut self, at: usize, text: &str, format: RichTextFormat) {
        if text.is_empty() {
            return;
        }
        let para_idx = self.paragraph_index_at(at);
        let para_align = self
            .paragraph_alignments
            .get(para_idx)
            .copied()
            .unwrap_or(RichTextAlignment::Start);
        let inserted_newlines = text.bytes().filter(|&b| b == b'\n').count();
        if inserted_newlines > 0 {
            let insert_pos = (para_idx + 1).min(self.paragraph_alignments.len());
            for _ in 0..inserted_newlines {
                self.paragraph_alignments.insert(insert_pos, para_align);
            }
        }

        let mut next_spans = Vec::with_capacity(self.spans.len() + 2);
        let mut offset = 0;
        let mut inserted = false;

        for span in &self.spans {
            let span_start = offset;
            let span_end = offset + span.text.len();
            offset = span_end;

            if !inserted && at <= span_start {
                next_spans.push(RichEditSpan::formatted(text.to_owned(), format));
                inserted = true;
            }
            if !inserted && at < span_end {
                let split = at - span_start;
                let s = span.text.as_ref();
                if split > 0 {
                    next_spans.push(RichEditSpan::formatted(s[..split].to_owned(), span.format));
                }
                next_spans.push(RichEditSpan::formatted(text.to_owned(), format));
                if split < s.len() {
                    next_spans.push(RichEditSpan::formatted(s[split..].to_owned(), span.format));
                }
                inserted = true;
            } else {
                next_spans.push(span.clone());
            }
        }

        if !inserted {
            next_spans.push(RichEditSpan::formatted(text.to_owned(), format));
        }

        self.spans = next_spans;
        self.coalesce_spans();
    }

    fn delete_range_raw(&mut self, range: Range<usize>) {
        if range.is_empty() {
            return;
        }
        let full = self.plain_text();
        let start_para = self.paragraph_index_at(range.start);
        let deleted_newlines = full[range.clone()].bytes().filter(|&b| b == b'\n').count();
        if deleted_newlines > 0 {
            let remove_start = (start_para + 1).min(self.paragraph_alignments.len());
            let remove_end = (remove_start + deleted_newlines).min(self.paragraph_alignments.len());
            if remove_start < remove_end {
                self.paragraph_alignments.drain(remove_start..remove_end);
            }
        }

        let mut next_spans = Vec::with_capacity(self.spans.len());
        let mut offset = 0;
        for span in &self.spans {
            let span_start = offset;
            let span_end = offset + span.text.len();
            offset = span_end;

            if span_end <= range.start || span_start >= range.end {
                next_spans.push(span.clone());
                continue;
            }
            let s = span.text.as_ref();
            let keep_left = range.start.saturating_sub(span_start).min(s.len());
            let keep_right = range.end.saturating_sub(span_start).min(s.len());
            if keep_left > 0 {
                next_spans.push(RichEditSpan::formatted(
                    s[..keep_left].to_owned(),
                    span.format,
                ));
            }
            if keep_right < s.len() {
                next_spans.push(RichEditSpan::formatted(
                    s[keep_right..].to_owned(),
                    span.format,
                ));
            }
        }
        self.spans = next_spans;
        self.coalesce_spans();
        if self.paragraph_alignments.is_empty() {
            self.paragraph_alignments.push(RichTextAlignment::Start);
        }
    }

    fn coalesce_spans(&mut self) {
        let mut merged: Vec<RichEditSpan> = Vec::with_capacity(self.spans.len());
        for span in self.spans.drain(..) {
            if span.text.is_empty() {
                continue;
            }
            if let Some(last) = merged.last_mut()
                && last.format == span.format
            {
                let mut combined = String::with_capacity(last.text.len() + span.text.len());
                combined.push_str(last.text.as_ref());
                combined.push_str(span.text.as_ref());
                last.text = SharedString::from(combined);
                continue;
            }
            merged.push(span);
        }
        self.spans = merged;
    }

    fn slice_paragraphs(&self) -> Vec<RenderedParagraph> {
        let mut result = Vec::with_capacity(self.paragraph_alignments.len().max(1));
        let mut current_spans: Vec<RichEditSpan> = Vec::new();
        let mut para_start = 0usize;
        let mut byte_pos = 0usize;
        let mut para_idx = 0usize;

        for span in &self.spans {
            let text = span.text.as_ref();
            let mut seg_start = 0usize;
            for (rel_idx, ch) in text.char_indices() {
                if ch == '\n' {
                    if rel_idx > seg_start {
                        current_spans.push(RichEditSpan::formatted(
                            text[seg_start..rel_idx].to_owned(),
                            span.format,
                        ));
                    }
                    let para_end = byte_pos + rel_idx;
                    let alignment = self
                        .paragraph_alignments
                        .get(para_idx)
                        .copied()
                        .unwrap_or(RichTextAlignment::Start);
                    result.push(RenderedParagraph {
                        byte_start: para_start,
                        byte_end: para_end,
                        alignment,
                        spans: std::mem::take(&mut current_spans),
                    });
                    para_idx += 1;
                    para_start = para_end + 1;
                    seg_start = rel_idx + 1;
                }
            }
            if seg_start < text.len() {
                current_spans.push(RichEditSpan::formatted(
                    text[seg_start..].to_owned(),
                    span.format,
                ));
            }
            byte_pos += text.len();
        }

        let alignment = self
            .paragraph_alignments
            .get(para_idx)
            .copied()
            .unwrap_or(RichTextAlignment::Start);
        result.push(RenderedParagraph {
            byte_start: para_start,
            byte_end: byte_pos,
            alignment,
            spans: current_spans,
        });
        result
    }

    fn paragraph_index_at(&self, byte_offset: usize) -> usize {
        let clamped = byte_offset.min(self.byte_len());
        let mut remaining = clamped;
        let mut newlines = 0usize;
        for span in &self.spans {
            let take = remaining.min(span.text.len());
            newlines += span.text.as_bytes()[..take]
                .iter()
                .filter(|&&b| b == b'\n')
                .count();
            remaining -= take;
            if remaining == 0 {
                break;
            }
        }
        newlines
    }

    fn clamp_to_char_boundary(&self, byte_offset: usize) -> usize {
        let full = self.plain_text();
        let mut idx = byte_offset.min(full.len());
        while idx > 0 && !full.is_char_boundary(idx) {
            idx -= 1;
        }
        idx
    }

    fn prev_char_boundary(&self, byte_offset: usize) -> usize {
        if byte_offset == 0 {
            return 0;
        }
        let full = self.plain_text();
        let clamped = self.clamp_to_char_boundary(byte_offset);
        full[..clamped]
            .char_indices()
            .next_back()
            .map_or(0, |(idx, _)| idx)
    }

    fn next_char_boundary(&self, byte_offset: usize) -> usize {
        let full = self.plain_text();
        let clamped = self.clamp_to_char_boundary(byte_offset);
        if clamped >= full.len() {
            return full.len();
        }
        let mut iter = full[clamped..].char_indices();
        let _ = iter.next();
        iter.next().map_or(full.len(), |(rel, _)| clamped + rel)
    }

    fn sync_active_format_to_cursor(&mut self) {
        if self.has_selection() {
            self.active_format = self.selection_format();
            return;
        }
        if self.spans.is_empty() {
            return;
        }
        // Prefer the format of the character immediately preceding the caret; at offset 0, use the first span.
        let probe = if self.cursor > 0 { self.cursor - 1 } else { 0 };
        let mut offset = 0;
        for span in &self.spans {
            let span_end = offset + span.text.len();
            if probe < span_end {
                self.active_format = span.format;
                return;
            }
            offset = span_end;
        }
    }

    fn snapshot(&self) -> DocumentSnapshot {
        DocumentSnapshot {
            spans: self.spans.clone(),
            paragraph_alignments: self.paragraph_alignments.clone(),
            anchor: self.anchor,
            cursor: self.cursor,
            active_format: self.active_format,
        }
    }

    fn restore(&mut self, snap: DocumentSnapshot) {
        self.spans = snap.spans;
        self.paragraph_alignments = snap.paragraph_alignments;
        self.anchor = snap.anchor;
        self.cursor = snap.cursor;
        self.active_format = snap.active_format;
    }

    fn push_undo(&mut self) {
        if self.undo_stack.len() >= MAX_UNDO_HISTORY {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(self.snapshot());
        self.redo_stack.clear();
    }
}

fn normalize_newlines(raw: &str) -> String {
    if !raw.contains('\r') {
        return raw.to_owned();
    }
    raw.replace("\r\n", "\n").replace('\r', "\n")
}

fn line_bounds_at(text: &str, byte_offset: usize) -> (usize, usize) {
    let clamped = byte_offset.min(text.len());
    let start = text[..clamped].rfind('\n').map_or(0, |idx| idx + 1);
    let end = text[clamped..]
        .find('\n')
        .map_or(text.len(), |rel| clamped + rel);
    (start, end)
}

fn byte_offset_for_char_column(
    text: &str,
    line_start: usize,
    line_end: usize,
    target_col: usize,
) -> usize {
    let slice = &text[line_start..line_end];
    for (col, (rel_byte, _)) in slice.char_indices().enumerate() {
        if col == target_col {
            return line_start + rel_byte;
        }
    }
    line_end
}

fn format_span_markdown(text: &str, fmt: RichTextFormat, out: &mut String) {
    if !fmt.bold && !fmt.italic && !fmt.underline && !fmt.strikethrough {
        out.push_str(text);
        return;
    }
    let trimmed_start = text.trim_start();
    if trimmed_start.is_empty() {
        out.push_str(text);
        return;
    }
    let leading_len = text.len() - trimmed_start.len();
    let core = trimmed_start.trim_end();
    let trailing_start = leading_len + core.len();

    out.push_str(&text[..leading_len]);
    let mut wrapped = core.to_owned();
    if fmt.underline {
        wrapped = format!("<u>{wrapped}</u>");
    }
    if fmt.strikethrough {
        wrapped = format!("~~{wrapped}~~");
    }
    match (fmt.bold, fmt.italic) {
        (true, true) => wrapped = format!("***{wrapped}***"),
        (true, false) => wrapped = format!("**{wrapped}**"),
        (false, true) => wrapped = format!("*{wrapped}*"),
        (false, false) => {}
    }
    out.push_str(&wrapped);
    out.push_str(&text[trailing_start..]);
}

/// Caller-owned GPUI entity storing the [`RichEditDocument`] and [`FocusHandle`] of a [`RichEditBox`].
pub struct RichEditBoxState {
    document: RichEditDocument,
    focus_handle: FocusHandle,
}

impl RichEditBoxState {
    /// Creates an empty [`RichEditBoxState`].
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            document: RichEditDocument::new(),
            focus_handle: cx.focus_handle(),
        }
    }

    /// Creates a [`RichEditBoxState`] initialized with plain text.
    pub fn with_text(text: impl AsRef<str>, cx: &mut Context<Self>) -> Self {
        Self {
            document: RichEditDocument::from_plain_text(text),
            focus_handle: cx.focus_handle(),
        }
    }

    /// Creates a [`RichEditBoxState`] wrapping an existing [`RichEditDocument`].
    pub fn with_document(document: RichEditDocument, cx: &mut Context<Self>) -> Self {
        Self {
            document,
            focus_handle: cx.focus_handle(),
        }
    }

    /// Returns a shared reference to the underlying [`RichEditDocument`].
    #[must_use]
    pub fn document(&self) -> &RichEditDocument {
        &self.document
    }

    /// Returns a mutable reference to the underlying [`RichEditDocument`].
    pub fn document_mut(&mut self) -> &mut RichEditDocument {
        &mut self.document
    }

    /// Returns the document's plain text.
    #[must_use]
    pub fn plain_text(&self) -> String {
        self.document.plain_text()
    }

    /// Exports the document as Markdown.
    #[must_use]
    pub fn to_markdown(&self) -> String {
        self.document.to_markdown()
    }

    /// Returns the normalized attributed spans of the document.
    #[must_use]
    pub fn spans(&self) -> &[RichEditSpan] {
        self.document.spans()
    }

    /// Returns the ordered selection byte range (`start..end`).
    #[must_use]
    pub fn selection(&self) -> Range<usize> {
        self.document.selection_range()
    }

    /// Returns the caret byte offset.
    #[must_use]
    pub const fn cursor(&self) -> usize {
        self.document.cursor()
    }

    /// Returns the active typing format.
    #[must_use]
    pub const fn active_format(&self) -> RichTextFormat {
        self.document.active_format()
    }

    /// Returns the resolved formatting across the active selection (or active typing format).
    #[must_use]
    pub fn selection_format(&self) -> RichTextFormat {
        self.document.selection_format()
    }

    /// Returns the alignment of the caret's paragraph.
    #[must_use]
    pub fn current_alignment(&self) -> RichTextAlignment {
        self.document.current_alignment()
    }

    /// Returns `true` when undo is available.
    #[must_use]
    pub fn can_undo(&self) -> bool {
        self.document.can_undo()
    }

    /// Returns `true` when redo is available.
    #[must_use]
    pub fn can_redo(&self) -> bool {
        self.document.can_redo()
    }

    /// Replaces the document text and notifies observers.
    pub fn set_text(&mut self, text: impl AsRef<str>, cx: &mut Context<Self>) {
        self.document.set_plain_text(text);
        cx.notify();
    }

    /// Inserts text at the caret using the active format and notifies observers.
    pub fn insert_text(&mut self, text: &str, cx: &mut Context<Self>) {
        if self.document.insert_text(text) {
            cx.notify();
        }
    }

    /// Selects a UTF-8 byte range and notifies observers.
    pub fn select(&mut self, range: Range<usize>, cx: &mut Context<Self>) {
        self.document.select(range);
        cx.notify();
    }

    /// Selects the entire document and notifies observers.
    pub fn select_all(&mut self, cx: &mut Context<Self>) {
        self.document.select_all();
        cx.notify();
    }

    /// Toggles bold styling on the selection or active typing format.
    pub fn toggle_bold(&mut self, cx: &mut Context<Self>) {
        self.document.toggle_bold();
        cx.notify();
    }

    /// Toggles italic styling on the selection or active typing format.
    pub fn toggle_italic(&mut self, cx: &mut Context<Self>) {
        self.document.toggle_italic();
        cx.notify();
    }

    /// Toggles underline decoration on the selection or active typing format.
    pub fn toggle_underline(&mut self, cx: &mut Context<Self>) {
        self.document.toggle_underline();
        cx.notify();
    }

    /// Toggles strikethrough decoration on the selection or active typing format.
    pub fn toggle_strikethrough(&mut self, cx: &mut Context<Self>) {
        self.document.toggle_strikethrough();
        cx.notify();
    }

    /// Applies or clears a foreground color on the selection or active typing format.
    pub fn set_foreground(&mut self, color: Option<ColorSpec>, cx: &mut Context<Self>) {
        self.document.set_foreground(color);
        cx.notify();
    }

    /// Applies or clears a highlight color on the selection or active typing format.
    pub fn set_highlight(&mut self, color: Option<ColorSpec>, cx: &mut Context<Self>) {
        self.document.set_highlight(color);
        cx.notify();
    }

    /// Applies or clears an explicit font size (`epx`) on the selection or active typing format.
    pub fn set_font_size(&mut self, size: Option<f32>, cx: &mut Context<Self>) {
        self.document.set_font_size(size);
        cx.notify();
    }

    /// Sets paragraph alignment on all paragraphs intersecting the selection.
    pub fn set_alignment(&mut self, alignment: RichTextAlignment, cx: &mut Context<Self>) {
        self.document.set_alignment(alignment);
        cx.notify();
    }

    /// Clears character formatting on the selection or active typing format.
    pub fn clear_formatting(&mut self, cx: &mut Context<Self>) {
        self.document.clear_formatting();
        cx.notify();
    }

    /// Performs one undo step and notifies observers if state changed.
    pub fn undo(&mut self, cx: &mut Context<Self>) -> bool {
        if self.document.undo() {
            cx.notify();
            true
        } else {
            false
        }
    }

    /// Performs one redo step and notifies observers if state changed.
    pub fn redo(&mut self, cx: &mut Context<Self>) -> bool {
        if self.document.redo() {
            cx.notify();
            true
        } else {
            false
        }
    }

    /// Moves keyboard focus into this rich edit box.
    pub fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus_handle, cx);
    }

    /// Returns `true` when this rich edit box currently owns keyboard focus in `window`.
    #[must_use]
    pub fn is_focused(&self, window: &Window) -> bool {
        self.focus_handle.is_focused(window)
    }
}

impl Focusable for RichEditBoxState {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

/// WinUI 3 `RichEditBox`: rich-text editor supporting attributed spans, paragraph alignment,
/// multi-step undo/redo, optional docked or `CommandBarFlyout`-style formatting toolbar, and
/// standard WinUI 3 keyboard shortcuts.
///
/// Renders WinUI 3's `TextControlElevationBorder` (1 epx bottom strong stroke at rest,
/// 2 epx `AccentFillDefault` bottom underline when focused) with full Light, Dark, High Contrast,
/// Compact density, RTL, `WinUiStrings`, and Windows UIA (`Role::MultilineTextInput` / `Role::TextInput`) support.
#[derive(IntoElement)]
pub struct RichEditBox {
    id: ElementId,
    state: Entity<RichEditBoxState>,
    header: Option<SharedString>,
    placeholder_text: Option<SharedString>,
    description: Option<SharedString>,
    error: Option<SharedString>,
    is_read_only: bool,
    disabled: bool,
    accepts_return: bool,
    max_length: Option<usize>,
    min_height: Option<Pixels>,
    show_toolbar: bool,
    show_selection_flyout: bool,
    on_change: Option<ChangeCallback>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    focus_handle: Option<FocusHandle>,
    interaction_source: Option<Entity<InteractionSource>>,
}

impl RichEditBox {
    /// Creates a new [`RichEditBox`] bound to a caller-owned [`RichEditBoxState`] entity.
    pub fn new(id: impl Into<ElementId>, state: &Entity<RichEditBoxState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            header: None,
            placeholder_text: None,
            description: None,
            error: None,
            is_read_only: false,
            disabled: false,
            accepts_return: true,
            max_length: None,
            min_height: None,
            show_toolbar: true,
            show_selection_flyout: true,
            on_change: None,
            accessibility_label: None,
            accessibility_id: None,
            focus_handle: None,
            interaction_source: None,
        }
    }

    /// Sets the WinUI 3 header label displayed above the editor.
    pub fn header(mut self, header: impl Into<SharedString>) -> Self {
        self.header = Some(header.into());
        self
    }

    /// Sets the placeholder text displayed when the document is empty.
    pub fn placeholder_text(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder_text = Some(placeholder.into());
        self
    }

    /// Alias for [`Self::placeholder_text`], matching `TextBox::placeholder`.
    pub fn placeholder(self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder_text(placeholder)
    }

    /// Sets helper description text displayed below the editor.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets validation error text below the editor and applies critical border styling.
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = Some(error.into());
        self
    }

    /// Prevents user edits and formatting changes while keeping navigation, selection, and copy active.
    pub fn is_read_only(mut self, read_only: bool) -> Self {
        self.is_read_only = read_only;
        self
    }

    /// Alias for [`Self::is_read_only`], matching `TextBox::read_only`.
    pub fn read_only(self, read_only: bool) -> Self {
        self.is_read_only(read_only)
    }

    /// Disables editing, focus, and interaction while projecting AccessKit disabled state.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Controls whether pressing `Enter` inserts newlines (`true` by default, matching WinUI 3).
    pub fn accepts_return(mut self, accepts: bool) -> Self {
        self.accepts_return = accepts;
        self
    }

    /// Sets an optional maximum Unicode character count (`0` means unlimited, matching WinUI 3).
    pub fn max_length(mut self, max_length: usize) -> Self {
        self.max_length = if max_length == 0 {
            None
        } else {
            Some(max_length)
        };
        self
    }

    /// Sets the minimum height of the editable text surface.
    pub fn min_height(mut self, height: impl Into<Pixels>) -> Self {
        self.min_height = Some(height.into());
        self
    }

    /// Shows or hides the built-in docked formatting toolbar (`true` by default).
    pub fn show_toolbar(mut self, show: bool) -> Self {
        self.show_toolbar = show;
        self
    }

    /// Controls whether a `CommandBarFlyout`-style formatting strip appears over an active
    /// selection when [`Self::show_toolbar`] is `false` (`true` by default).
    pub fn show_selection_flyout(mut self, show: bool) -> Self {
        self.show_selection_flyout = show;
        self
    }

    /// Registers a callback invoked with the updated plain text after user edits or formatting changes.
    pub fn on_change(mut self, handler: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Sets the accessible name exposed to Windows UIA / AccessKit.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` (`author_id`).
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Associates an external caller-owned [`FocusHandle`] with this editor.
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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct RichEditHoverState {
    hovered: bool,
}

impl RenderOnce for RichEditBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let strings = current_winui_strings(window, cx);
        let metrics = theme.layout.metrics();
        let compact = theme.layout.density == Density::Compact;
        let is_rtl = theme.layout.direction == Direction::Rtl;
        let disabled = self.disabled;
        let read_only = self.is_read_only;
        let editable = !disabled && !read_only;

        let focus_handle = self
            .focus_handle
            .clone()
            .unwrap_or_else(|| self.state.read(cx).focus_handle(cx));
        let is_focused = !disabled && focus_handle.is_focused(window);
        let focus_visible = is_focused && window.last_input_was_keyboard();

        let hover_entity =
            window.use_keyed_state((self.id.clone(), "winui-rich-edit-hover"), cx, |_, _| {
                RichEditHoverState::default()
            });
        let is_hovered = if disabled {
            if hover_entity.read(cx).hovered {
                hover_entity.update(cx, |s, _| s.hovered = false);
            }
            false
        } else {
            hover_entity.read(cx).hovered
        };

        if let Some(source) = self.interaction_source.as_ref() {
            let mut snapshot = InteractionState::default();
            snapshot.hovered = is_hovered;
            snapshot.focused = is_focused;
            snapshot.disabled = disabled;
            let tracker = InteractionSource::track(source, &self.id, window, cx);
            tracker.record(snapshot, cx);
        }

        let control_radius = px(CornerRadiusRole::Control.radius().unwrap_or(4.0));
        let (rest_fill, hover_fill) = if disabled {
            let f = resolve_color_role(ColorRole::ControlFillDisabled, &theme);
            (f, f)
        } else if is_focused {
            let f = resolve_color_role(ColorRole::ControlFillInputActive, &theme);
            (f, f)
        } else {
            (
                resolve_color_role(ColorRole::ControlFillDefault, &theme),
                resolve_color_role(ColorRole::ControlFillSecondary, &theme),
            )
        };
        let frame_bg_id = ElementId::Name(format!("{}-frame-bg", self.id).into());
        let frame_bg = animated_hsla(
            &frame_bg_id,
            rest_fill,
            hover_fill,
            rest_fill,
            rest_fill,
            !disabled && !is_focused && is_hovered,
            false,
            disabled,
            &theme,
            window,
            cx,
        );

        let mut border = if is_focused {
            ElevationBorder::resolve(ElevationBorderRole::TextControlFocused, &theme, false)
        } else {
            ElevationBorder::resolve(ElevationBorderRole::TextControl, &theme, disabled)
        };
        if self.error.is_some() && !disabled {
            let critical = resolve_color_role(ColorRole::SystemFillCritical, &theme);
            border.bottom = critical;
            border.bottom_stroke_width = px(if is_focused { 2.0 } else { 1.5 });
            border.flattened = false;
            if theme.mode() == ThemeMode::HighContrast {
                border.top = critical;
            }
        }

        let default_fg = resolve_color_role(
            if disabled {
                ColorRole::TextFillDisabled
            } else {
                ColorRole::TextFillPrimary
            },
            &theme,
        );
        let placeholder_fg = resolve_color_role(
            if disabled {
                ColorRole::TextFillDisabled
            } else {
                ColorRole::TextFillSecondary
            },
            &theme,
        );
        let divider_color = resolve_color_role(ColorRole::DividerStrokeDefault, &theme);
        let selection_bg = if theme.mode() == ThemeMode::HighContrast {
            resolve_color_role(ColorRole::AccentFillSelectedTextBackground, &theme)
        } else {
            resolve_color_role(ColorRole::AccentFillSelectedTextBackground, &theme).opacity(0.35)
        };
        let caret_color = resolve_color_role(ColorRole::TextFillPrimary, &theme);

        // Read document snapshot for rendering.
        let (
            plain_text,
            paragraphs,
            selection,
            cursor,
            sel_fmt,
            cur_align,
            can_undo,
            can_redo,
            doc_is_empty,
        ) = {
            let doc = self.state.read(cx).document();
            (
                doc.plain_text(),
                doc.slice_paragraphs(),
                doc.selection_range(),
                doc.cursor(),
                doc.selection_format(),
                doc.current_alignment(),
                doc.can_undo(),
                doc.can_redo(),
                doc.is_empty(),
            )
        };

        let effective_label = self
            .accessibility_label
            .clone()
            .or_else(|| self.header.clone())
            .unwrap_or_else(|| SharedString::new_static("Rich edit box"));
        let role = if self.accepts_return {
            Role::MultilineTextInput
        } else {
            Role::TextInput
        };
        let min_editor_height = self
            .min_height
            .unwrap_or_else(|| px(if compact { 72.0 } else { 96.0 }));
        let pad_x = px(metrics.padding_horizontal.max(10.0));
        let pad_y = px(if compact { 6.0 } else { 8.0 });

        let a11y_prefix = self
            .accessibility_id
            .clone()
            .unwrap_or_else(|| SharedString::from(format!("{}", self.id)));

        let resolve_toolbar_focus = |key: &'static str, window: &mut Window, cx: &mut App| {
            window
                .use_keyed_state((self.id.clone(), key), cx, |_, cx| cx.focus_handle())
                .read(cx)
                .clone()
        };
        let bold_focus = resolve_toolbar_focus("toolbar-bold-focus", window, cx);
        let italic_focus = resolve_toolbar_focus("toolbar-italic-focus", window, cx);
        let underline_focus = resolve_toolbar_focus("toolbar-underline-focus", window, cx);
        let strike_focus = resolve_toolbar_focus("toolbar-strikethrough-focus", window, cx);
        let align_start_focus = resolve_toolbar_focus("toolbar-align-start-focus", window, cx);
        let align_center_focus = resolve_toolbar_focus("toolbar-align-center-focus", window, cx);
        let align_end_focus = resolve_toolbar_focus("toolbar-align-end-focus", window, cx);
        let undo_focus = resolve_toolbar_focus("toolbar-undo-focus", window, cx);
        let redo_focus = resolve_toolbar_focus("toolbar-redo-focus", window, cx);
        let toolbar_has_focus = !disabled
            && [
                &bold_focus,
                &italic_focus,
                &underline_focus,
                &strike_focus,
                &align_start_focus,
                &align_center_focus,
                &align_end_focus,
                &undo_focus,
                &redo_focus,
            ]
            .into_iter()
            .any(|h| h.is_focused(window));

        let show_selection_flyout = !self.show_toolbar
            && self.show_selection_flyout
            && (is_focused || toolbar_has_focus)
            && editable
            && !selection.is_empty();

        // Build formatting toolbar strip (reused for docked toolbar and selection CommandBarFlyout).
        let build_toolbar_buttons =
            |is_flyout: bool, window: &mut Window, cx: &mut App| -> AnyElement {
                let bar_id = if is_flyout {
                    (self.id.clone(), "selection-flyout")
                } else {
                    (self.id.clone(), "toolbar")
                };
                let bar_a11y_id = if is_flyout {
                    SharedString::from(format!("{a11y_prefix}.selection-flyout"))
                } else {
                    SharedString::from(format!("{a11y_prefix}.toolbar"))
                };
                let btn_size = px(if compact { 24.0 } else { 28.0 });
                let icon_size = px(if compact { 14.0 } else { 16.0 });

                let mut row = div()
                    .id(bar_id)
                    .test_support()
                    .role(Role::Toolbar)
                    .aria_label(SharedString::new_static("Formatting toolbar"))
                    .accessibility_id(bar_a11y_id)
                    .flex()
                    .items_center()
                    .gap(px(2.0))
                    .px(px(6.0))
                    .py(px(4.0));
                row = if is_rtl {
                    row.flex_row_reverse()
                } else {
                    row.flex_row()
                };

                let make_action = |action: ToolbarAction| {
                    let state = self.state.clone();
                    let on_change = self.on_change.clone();
                    let focus = focus_handle.clone();
                    move |window: &mut Window, cx: &mut App| {
                        let changed = state.update(cx, |s, cx| match action {
                            ToolbarAction::Bold => {
                                s.toggle_bold(cx);
                                true
                            }
                            ToolbarAction::Italic => {
                                s.toggle_italic(cx);
                                true
                            }
                            ToolbarAction::Underline => {
                                s.toggle_underline(cx);
                                true
                            }
                            ToolbarAction::Strikethrough => {
                                s.toggle_strikethrough(cx);
                                true
                            }
                            ToolbarAction::Align(align) => {
                                s.set_alignment(align, cx);
                                true
                            }
                            ToolbarAction::Undo => s.undo(cx),
                            ToolbarAction::Redo => s.redo(cx),
                        });
                        window.focus(&focus, cx);
                        if changed && let Some(ref cb) = on_change {
                            let text = state.read(cx).plain_text();
                            cb(&text, window, cx);
                        }
                        window.refresh();
                    }
                };

                let start_icon = if is_rtl {
                    IconName::AlignRight
                } else {
                    IconName::AlignLeft
                };
                let end_icon = if is_rtl {
                    IconName::AlignLeft
                } else {
                    IconName::AlignRight
                };

                row = row
                    .child(toolbar_button(
                        (self.id.clone(), "toolbar-bold"),
                        IconName::Bold,
                        icon_size,
                        btn_size,
                        SharedString::new_static("Bold"),
                        SharedString::from(format!("{a11y_prefix}.bold")),
                        &bold_focus,
                        Some(sel_fmt.bold),
                        !editable,
                        &theme,
                        control_radius,
                        window,
                        cx,
                        make_action(ToolbarAction::Bold),
                    ))
                    .child(toolbar_button(
                        (self.id.clone(), "toolbar-italic"),
                        IconName::Italic,
                        icon_size,
                        btn_size,
                        SharedString::new_static("Italic"),
                        SharedString::from(format!("{a11y_prefix}.italic")),
                        &italic_focus,
                        Some(sel_fmt.italic),
                        !editable,
                        &theme,
                        control_radius,
                        window,
                        cx,
                        make_action(ToolbarAction::Italic),
                    ))
                    .child(toolbar_button(
                        (self.id.clone(), "toolbar-underline"),
                        IconName::Underline,
                        icon_size,
                        btn_size,
                        SharedString::new_static("Underline"),
                        SharedString::from(format!("{a11y_prefix}.underline")),
                        &underline_focus,
                        Some(sel_fmt.underline),
                        !editable,
                        &theme,
                        control_radius,
                        window,
                        cx,
                        make_action(ToolbarAction::Underline),
                    ))
                    .child(toolbar_button(
                        (self.id.clone(), "toolbar-strikethrough"),
                        IconName::Strikethrough,
                        icon_size,
                        btn_size,
                        SharedString::new_static("Strikethrough"),
                        SharedString::from(format!("{a11y_prefix}.strikethrough")),
                        &strike_focus,
                        Some(sel_fmt.strikethrough),
                        !editable,
                        &theme,
                        control_radius,
                        window,
                        cx,
                        make_action(ToolbarAction::Strikethrough),
                    ))
                    .child(div().w(px(1.0)).h(px(16.0)).mx(px(3.0)).bg(divider_color))
                    .child(toolbar_button(
                        (self.id.clone(), "toolbar-align-start"),
                        start_icon,
                        icon_size,
                        btn_size,
                        SharedString::new_static("Align start"),
                        SharedString::from(format!("{a11y_prefix}.align-start")),
                        &align_start_focus,
                        Some(cur_align == RichTextAlignment::Start),
                        !editable,
                        &theme,
                        control_radius,
                        window,
                        cx,
                        make_action(ToolbarAction::Align(RichTextAlignment::Start)),
                    ))
                    .child(toolbar_button(
                        (self.id.clone(), "toolbar-align-center"),
                        IconName::AlignCenter,
                        icon_size,
                        btn_size,
                        SharedString::new_static("Align center"),
                        SharedString::from(format!("{a11y_prefix}.align-center")),
                        &align_center_focus,
                        Some(cur_align == RichTextAlignment::Center),
                        !editable,
                        &theme,
                        control_radius,
                        window,
                        cx,
                        make_action(ToolbarAction::Align(RichTextAlignment::Center)),
                    ))
                    .child(toolbar_button(
                        (self.id.clone(), "toolbar-align-end"),
                        end_icon,
                        icon_size,
                        btn_size,
                        SharedString::new_static("Align end"),
                        SharedString::from(format!("{a11y_prefix}.align-end")),
                        &align_end_focus,
                        Some(cur_align == RichTextAlignment::End),
                        !editable,
                        &theme,
                        control_radius,
                        window,
                        cx,
                        make_action(ToolbarAction::Align(RichTextAlignment::End)),
                    ))
                    .child(div().w(px(1.0)).h(px(16.0)).mx(px(3.0)).bg(divider_color))
                    .child(toolbar_button(
                        (self.id.clone(), "toolbar-undo"),
                        IconName::Undo,
                        icon_size,
                        btn_size,
                        SharedString::from(strings.undo.as_ref().to_owned()),
                        SharedString::from(format!("{a11y_prefix}.undo")),
                        &undo_focus,
                        None,
                        !editable || !can_undo,
                        &theme,
                        control_radius,
                        window,
                        cx,
                        make_action(ToolbarAction::Undo),
                    ))
                    .child(toolbar_button(
                        (self.id.clone(), "toolbar-redo"),
                        IconName::Redo,
                        icon_size,
                        btn_size,
                        SharedString::from(strings.redo.as_ref().to_owned()),
                        SharedString::from(format!("{a11y_prefix}.redo")),
                        &redo_focus,
                        None,
                        !editable || !can_redo,
                        &theme,
                        control_radius,
                        window,
                        cx,
                        make_action(ToolbarAction::Redo),
                    ));

                if is_flyout {
                    let overlay_radius = px(CornerRadiusRole::Overlay.radius().unwrap_or(8.0));
                    MaterialSurface::flyout(div().flex().w_auto(), &theme, window)
                        .rounded(overlay_radius)
                        .child(row)
                        .into_any_element()
                } else {
                    div()
                        .w_full()
                        .border_b_1()
                        .border_color(divider_color)
                        .child(row)
                        .into_any_element()
                }
            };

        // Build rich editable document view.
        let body_spec = theme.type_style(TypeRole::Body);
        let default_line_height = px(body_spec.line_height);
        let mut content_col = div()
            .w_full()
            .min_w_0()
            .min_h(min_editor_height)
            .px(pad_x)
            .py(pad_y)
            .flex()
            .flex_col()
            .gap(px(2.0));

        if doc_is_empty {
            let align = paragraphs
                .first()
                .map_or(RichTextAlignment::Start, |p| p.alignment)
                .to_text_align(theme.layout.direction);
            let mut empty_row = div()
                .relative()
                .w_full()
                .min_w_0()
                .min_h(default_line_height)
                .flex()
                .items_center();
            empty_row = match align {
                TextAlign::Left => empty_row.justify_start(),
                TextAlign::Center => empty_row.justify_center(),
                TextAlign::Right => empty_row.justify_end(),
            };
            if is_focused && !disabled {
                empty_row =
                    empty_row.child(div().w(px(1.5)).h(px(body_spec.size + 2.0)).bg(caret_color));
            }
            if let Some(ref ph) = self.placeholder_text {
                empty_row = empty_row.child(
                    text_style(div().min_w_0(), TypeRole::Body, window, cx)
                        .text_color(placeholder_fg)
                        .child(ph.clone()),
                );
            }
            content_col = content_col.child(empty_row);
        } else {
            for (p_idx, para) in paragraphs.into_iter().enumerate() {
                let text_align = para.alignment.to_text_align(theme.layout.direction);
                let mut para_text = String::new();
                let mut highlights: Vec<(Range<usize>, HighlightStyle)> = Vec::new();
                let mut uniform_font_size: Option<f32> = None;
                let mut mixed_font_size = false;

                for (span_idx, span) in para.spans.iter().enumerate() {
                    if span_idx == 0 {
                        uniform_font_size = span.format.font_size;
                    } else if span.format.font_size != uniform_font_size {
                        mixed_font_size = true;
                    }

                    let start = para_text.len();
                    para_text.push_str(span.text.as_ref());
                    let end = para_text.len();
                    if start == end {
                        continue;
                    }

                    let hl = span_highlight_style(span.format, &theme, disabled, default_fg);
                    if hl != HighlightStyle::default() {
                        highlights.push((start..end, hl));
                    }
                }

                // Apply selection highlight overlay if this paragraph intersects selection.
                if !selection.is_empty()
                    && selection.end > para.byte_start
                    && selection.start < para.byte_end
                {
                    let local_start = selection.start.saturating_sub(para.byte_start);
                    let local_end = (selection.end - para.byte_start).min(para_text.len());
                    if local_start < local_end {
                        highlights = merge_selection_highlight(
                            highlights,
                            local_start..local_end,
                            selection_bg,
                        );
                    }
                }

                let has_caret = is_focused
                    && !disabled
                    && selection.is_empty()
                    && cursor >= para.byte_start
                    && cursor <= para.byte_end;
                let local_caret = cursor.saturating_sub(para.byte_start).min(para_text.len());

                let mut para_box = text_style(
                    div()
                        .id((self.id.clone(), SharedString::from(format!("para-{p_idx}"))))
                        .relative()
                        .w_full()
                        .min_w_0()
                        .min_h(default_line_height)
                        .whitespace_normal(),
                    TypeRole::Body,
                    window,
                    cx,
                )
                .text_color(default_fg)
                .text_align(text_align);

                if !mixed_font_size && let Some(sz) = uniform_font_size {
                    para_box = para_box
                        .text_size(px(sz))
                        .line_height(px((sz * 1.4).max(sz + 4.0)));
                }

                if para_text.is_empty() {
                    if has_caret {
                        let mut caret_row = div().w_full().flex().items_center();
                        caret_row = match text_align {
                            TextAlign::Left => caret_row.justify_start(),
                            TextAlign::Center => caret_row.justify_center(),
                            TextAlign::Right => caret_row.justify_end(),
                        };
                        para_box =
                            para_box.child(caret_row.child(
                                div().w(px(1.5)).h(px(body_spec.size + 2.0)).bg(caret_color),
                            ));
                    }
                    if !disabled {
                        let click_state = self.state.clone();
                        let click_focus = focus_handle.clone();
                        let para_start = para.byte_start;
                        para_box =
                            para_box.on_mouse_down(MouseButton::Left, move |ev, window, cx| {
                                window.focus(&click_focus, cx);
                                click_state.update(cx, |s, cx| {
                                    if ev.modifiers.shift {
                                        let anchor = s.document().anchor();
                                        s.document_mut().set_selection(anchor, para_start);
                                    } else {
                                        s.document_mut().set_cursor(para_start);
                                    }
                                    cx.notify();
                                });
                                window.refresh();
                            });
                    }
                } else if mixed_font_size {
                    let mut run_row = div().w_full().min_w_0().flex().flex_wrap().items_baseline();
                    run_row = match text_align {
                        TextAlign::Left => run_row.justify_start(),
                        TextAlign::Center => run_row.justify_center(),
                        TextAlign::Right => run_row.justify_end(),
                    };
                    let mut local_off = 0usize;
                    for span in &para.spans {
                        let span_len = span.text.len();
                        let span_start = para.byte_start + local_off;
                        let span_end = span_start + span_len;
                        local_off += span_len;

                        let mut hl =
                            span_highlight_style(span.format, &theme, disabled, default_fg);
                        let mut run_hls = Vec::new();
                        if !selection.is_empty()
                            && selection.end > span_start
                            && selection.start < span_end
                        {
                            let s0 = selection.start.saturating_sub(span_start);
                            let s1 = (selection.end - span_start).min(span_len);
                            if s0 > 0 && hl != HighlightStyle::default() {
                                run_hls.push((0..s0, hl));
                            }
                            let mut sel_hl = hl;
                            sel_hl.background_color = Some(selection_bg);
                            run_hls.push((s0..s1, sel_hl));
                            if s1 < span_len && hl != HighlightStyle::default() {
                                run_hls.push((s1..span_len, hl));
                            }
                        } else if hl != HighlightStyle::default() {
                            run_hls.push((0..span_len, hl));
                        } else {
                            let _ = &mut hl;
                        }

                        let mut run_el = div()
                            .child(StyledText::new(span.text.clone()).with_highlights(run_hls));
                        if let Some(sz) = span.format.font_size {
                            run_el = run_el
                                .text_size(px(sz))
                                .line_height(px((sz * 1.4).max(sz + 4.0)));
                        }
                        run_row = run_row.child(run_el);
                    }
                    para_box = para_box.child(run_row);
                } else {
                    let styled =
                        StyledText::new(SharedString::from(para_text)).with_highlights(highlights);
                    let layout = styled.layout().clone();

                    if !disabled {
                        let click_layout = layout.clone();
                        let click_state = self.state.clone();
                        let click_focus = focus_handle.clone();
                        let para_start = para.byte_start;
                        let para_end = para.byte_end;
                        para_box =
                            para_box.on_mouse_down(MouseButton::Left, move |ev, window, cx| {
                                window.focus(&click_focus, cx);
                                let target = match click_layout.index_for_position(ev.position) {
                                    Ok(idx) => para_start + idx,
                                    Err(idx) => (para_start + idx).min(para_end),
                                };
                                click_state.update(cx, |s, cx| {
                                    if ev.modifiers.shift {
                                        let anchor = s.document().anchor();
                                        s.document_mut().set_selection(anchor, target);
                                    } else {
                                        s.document_mut().set_cursor(target);
                                    }
                                    cx.notify();
                                });
                                window.refresh();
                            });
                    }

                    para_box = para_box.child(styled);

                    if has_caret {
                        let caret_layout = layout;
                        let caret_height =
                            uniform_font_size.map_or(px(body_spec.size + 2.0), |s| px(s + 2.0));
                        para_box = para_box.child(
                            canvas(
                                |bounds, _, _| bounds,
                                move |_bounds, _, window, _| {
                                    if let Some(pos) = caret_layout.position_for_index(local_caret)
                                    {
                                        let caret_bounds = Bounds {
                                            origin: pos,
                                            size: size(px(1.5), caret_height),
                                        };
                                        window.paint_quad(quad(
                                            caret_bounds,
                                            Corners::all(px(0.0)),
                                            caret_color,
                                            Edges::all(px(0.0)),
                                            transparent_black(),
                                            BorderStyle::Solid,
                                        ));
                                    }
                                },
                            )
                            .absolute()
                            .inset_0(),
                        );
                    }
                }

                content_col = content_col.child(para_box);
            }
        }

        // Main interactive editor frame with TextControlElevationBorder and keyboard handling.
        let mut frame = div()
            .id(self.id.clone())
            .test_support()
            .role(role)
            .aria_label(effective_label)
            .aria_value(SharedString::from(plain_text))
            .relative()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .rounded(control_radius)
            .bg(frame_bg)
            .text_color(default_fg);

        if let Some(ph) = self.placeholder_text.clone() {
            frame = frame.aria_placeholder(ph);
        }
        if let Some(a11y_id) = self.accessibility_id {
            frame = frame.accessibility_id(a11y_id);
        }
        if !disabled || focus_handle.is_focused(window) {
            frame = frame.track_focus(&focus_handle.clone().tab_stop(!disabled));
        }

        if !disabled {
            let hover_track = hover_entity;
            let focus_click = focus_handle.clone();
            let key_state = self.state.clone();
            let key_on_change = self.on_change.clone();
            let accepts_return = self.accepts_return;
            let max_length = self.max_length;

            frame = frame
                .cursor_text()
                .on_hover(move |hovered, window, cx| {
                    let changed = hover_track.update(cx, |s, _| {
                        let changed = s.hovered != *hovered;
                        s.hovered = *hovered;
                        changed
                    });
                    if changed {
                        window.refresh();
                    }
                })
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    if !window.default_prevented() {
                        window.focus(&focus_click, cx);
                    }
                })
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    let mods = event.keystroke.modifiers;
                    let primary = (mods.control || mods.platform) && !mods.alt;
                    let key = event.keystroke.key.as_str();

                    let mut handled = true;
                    let mut mutated = false;

                    if primary {
                        match key {
                            "b" if editable => {
                                key_state.update(cx, |s, cx| s.toggle_bold(cx));
                                mutated = true;
                            }
                            "i" if editable => {
                                key_state.update(cx, |s, cx| s.toggle_italic(cx));
                                mutated = true;
                            }
                            "u" if editable => {
                                key_state.update(cx, |s, cx| s.toggle_underline(cx));
                                mutated = true;
                            }
                            "x" if editable && mods.shift => {
                                key_state.update(cx, |s, cx| s.toggle_strikethrough(cx));
                                mutated = true;
                            }
                            "z" if editable => {
                                mutated = key_state.update(cx, |s, cx| {
                                    if mods.shift { s.redo(cx) } else { s.undo(cx) }
                                });
                            }
                            "y" if editable => {
                                mutated = key_state.update(cx, |s, cx| s.redo(cx));
                            }
                            "a" => {
                                key_state.update(cx, |s, cx| s.select_all(cx));
                            }
                            "c" => {
                                let selected = key_state.read(cx).document().selected_text();
                                if !selected.is_empty() {
                                    cx.write_to_clipboard(ClipboardItem::new_string(selected));
                                }
                            }
                            "x" if editable => {
                                let selected = key_state.read(cx).document().selected_text();
                                if !selected.is_empty() {
                                    cx.write_to_clipboard(ClipboardItem::new_string(selected));
                                    mutated = key_state.update(cx, |s, cx| {
                                        let changed = s.document_mut().backspace();
                                        if changed {
                                            cx.notify();
                                        }
                                        changed
                                    });
                                }
                            }
                            "v" if editable => {
                                if let Some(item) = cx.read_from_clipboard()
                                    && let Some(clip_text) = item.text()
                                {
                                    let paste = if accepts_return {
                                        clip_text
                                    } else {
                                        clip_text.replace(['\r', '\n'], " ")
                                    };
                                    mutated = key_state.update(cx, |s, cx| {
                                        let changed = s
                                            .document_mut()
                                            .insert_text_with_limit(&paste, max_length);
                                        if changed {
                                            cx.notify();
                                        }
                                        changed
                                    });
                                }
                            }
                            "home" => {
                                key_state.update(cx, |s, cx| {
                                    s.document_mut().move_doc_start(mods.shift);
                                    cx.notify();
                                });
                            }
                            "end" => {
                                key_state.update(cx, |s, cx| {
                                    s.document_mut().move_doc_end(mods.shift);
                                    cx.notify();
                                });
                            }
                            "b" | "i" | "u" | "z" | "y" | "x" | "v" => {
                                // Consumed in read-only mode without mutating.
                            }
                            _ => {
                                handled = false;
                            }
                        }
                    } else if !mods.alt {
                        match key {
                            "left" => {
                                key_state.update(cx, |s, cx| {
                                    if is_rtl {
                                        s.document_mut().move_right(mods.shift);
                                    } else {
                                        s.document_mut().move_left(mods.shift);
                                    }
                                    cx.notify();
                                });
                            }
                            "right" => {
                                key_state.update(cx, |s, cx| {
                                    if is_rtl {
                                        s.document_mut().move_left(mods.shift);
                                    } else {
                                        s.document_mut().move_right(mods.shift);
                                    }
                                    cx.notify();
                                });
                            }
                            "up" => {
                                key_state.update(cx, |s, cx| {
                                    s.document_mut().move_up(mods.shift);
                                    cx.notify();
                                });
                            }
                            "down" => {
                                key_state.update(cx, |s, cx| {
                                    s.document_mut().move_down(mods.shift);
                                    cx.notify();
                                });
                            }
                            "home" => {
                                key_state.update(cx, |s, cx| {
                                    s.document_mut().move_line_start(mods.shift);
                                    cx.notify();
                                });
                            }
                            "end" => {
                                key_state.update(cx, |s, cx| {
                                    s.document_mut().move_line_end(mods.shift);
                                    cx.notify();
                                });
                            }
                            "backspace" if editable => {
                                mutated = key_state.update(cx, |s, cx| {
                                    let changed = s.document_mut().backspace();
                                    if changed {
                                        cx.notify();
                                    }
                                    changed
                                });
                            }
                            "delete" if editable => {
                                mutated = key_state.update(cx, |s, cx| {
                                    let changed = s.document_mut().delete_forward();
                                    if changed {
                                        cx.notify();
                                    }
                                    changed
                                });
                            }
                            "enter" if editable && accepts_return => {
                                mutated = key_state.update(cx, |s, cx| {
                                    let changed =
                                        s.document_mut().insert_text_with_limit("\n", max_length);
                                    if changed {
                                        cx.notify();
                                    }
                                    changed
                                });
                            }
                            "backspace" | "delete" | "enter" => {
                                // Consumed in read-only mode without mutating.
                            }
                            _ => {
                                if let Some(ch) = event.keystroke.key_char.as_deref()
                                    && !ch.is_empty()
                                    && ch.chars().all(|c| !c.is_control())
                                {
                                    if editable {
                                        mutated = key_state.update(cx, |s, cx| {
                                            let changed = s
                                                .document_mut()
                                                .insert_text_with_limit(ch, max_length);
                                            if changed {
                                                cx.notify();
                                            }
                                            changed
                                        });
                                    }
                                } else if key == "space" {
                                    if editable {
                                        mutated = key_state.update(cx, |s, cx| {
                                            let changed = s
                                                .document_mut()
                                                .insert_text_with_limit(" ", max_length);
                                            if changed {
                                                cx.notify();
                                            }
                                            changed
                                        });
                                    }
                                } else {
                                    handled = false;
                                }
                            }
                        }
                    } else {
                        handled = false;
                    }

                    if handled {
                        cx.stop_propagation();
                        if mutated && let Some(ref cb) = key_on_change {
                            let text = key_state.read(cx).plain_text();
                            cb(&text, window, cx);
                        }
                        window.refresh();
                    }
                });

            if editable {
                let a11y_state = self.state.clone();
                let a11y_on_change = self.on_change.clone();
                frame =
                    frame.on_a11y_action(AccessibleAction::SetValue, move |data, window, cx| {
                        if let Some(ActionData::Value(raw)) = data {
                            let limited = match max_length {
                                Some(limit) => raw.chars().take(limit).collect::<String>(),
                                None => raw.to_string(),
                            };
                            a11y_state.update(cx, |s, cx| s.set_text(&limited, cx));
                            if let Some(ref cb) = a11y_on_change {
                                let text = a11y_state.read(cx).plain_text();
                                cb(&text, window, cx);
                            }
                            window.refresh();
                        }
                    });
            }
        }

        if self.show_toolbar {
            frame = frame.child(build_toolbar_buttons(false, window, cx));
        }

        frame = frame.child(content_col);

        // Paint directional WinUI 3 TextControlElevationBorder (+ keyboard FocusVisual).
        let focus_visual = focus_visible.then(|| FocusVisual::from_theme(&theme));
        frame = frame.child(
            canvas(
                |bounds, _, _| bounds,
                move |bounds, _, window, _| {
                    let corners = Corners::all(control_radius);
                    border.paint(bounds, corners, window);
                    if let Some(fv) = focus_visual {
                        fv.paint(bounds, corners, window);
                    }
                },
            )
            .absolute()
            .inset_0(),
        );

        let frame = frame.a11y_disabled(disabled);

        // Outer field chrome: optional header, optional CommandBarFlyout selection bar, editor frame,
        // and optional description or validation error.
        let mut column = div().flex().flex_col().gap(px(4.0)).w_full().min_w_0();
        if let Some(header) = self.header {
            let mut label = TextBlock::body(header);
            if disabled {
                label = label.color(ColorRole::TextFillDisabled);
            }
            column = column.child(label);
        }
        if show_selection_flyout {
            column = column.child(
                div()
                    .w_full()
                    .flex()
                    .justify_start()
                    .child(build_toolbar_buttons(true, window, cx)),
            );
        }
        column = column.child(frame);
        if let Some(error) = self.error {
            column = column.child(
                TextBlock::caption(error)
                    .color(ColorRole::SystemFillCritical)
                    .wrap(true),
            );
        } else if let Some(description) = self.description {
            column = column.child(TextBlock::caption(description).wrap(true));
        }
        column
    }
}

#[derive(Clone, Copy)]
enum ToolbarAction {
    Bold,
    Italic,
    Underline,
    Strikethrough,
    Align(RichTextAlignment),
    Undo,
    Redo,
}

#[allow(clippy::too_many_arguments)]
fn toolbar_button(
    id: impl Into<ElementId>,
    icon: IconName,
    icon_size: Pixels,
    btn_size: Pixels,
    aria_label: SharedString,
    a11y_id: SharedString,
    focus_handle: &FocusHandle,
    toggled: Option<bool>,
    disabled: bool,
    theme: &WinUiTheme,
    radius: Pixels,
    window: &mut Window,
    cx: &mut App,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    let id = id.into();
    let is_active = toggled.unwrap_or(false);
    let focus_visible = !disabled && is_keyboard_focused(focus_handle, window);
    let pointer = PointerState::use_state(&id, window, cx);
    let (hovered, pressed) = PointerState::snapshot(&pointer, disabled, cx);
    let disabled_bg = resolve_color_role(ColorRole::SubtleFillDisabled, theme);
    let rest_bg = if is_active {
        resolve_color_role(ColorRole::SubtleFillSecondary, theme)
    } else {
        resolve_color_role(ColorRole::SubtleFillTransparent, theme)
    };
    let hover_bg = resolve_color_role(ColorRole::SubtleFillSecondary, theme);
    let pressed_bg = resolve_color_role(ColorRole::SubtleFillTertiary, theme);
    let bg = animated_hsla(
        &id,
        rest_bg,
        hover_bg,
        pressed_bg,
        disabled_bg,
        hovered,
        pressed,
        disabled,
        theme,
        window,
        cx,
    );
    let fg = resolve_color_role(
        if disabled {
            ColorRole::TextFillDisabled
        } else if is_active {
            ColorRole::AccentTextFillPrimary
        } else {
            ColorRole::TextFillPrimary
        },
        theme,
    );
    let accent_pill = resolve_color_role(ColorRole::AccentFillDefault, theme);

    let mut btn = div()
        .id(id)
        .test_support()
        .relative()
        .role(Role::Button)
        .aria_label(aria_label)
        .accessibility_id(a11y_id)
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .size(btn_size)
        .rounded(radius)
        .bg(bg)
        .text_color(fg);

    if let Some(state) = toggled {
        btn = btn.aria_toggled(if state { Toggled::True } else { Toggled::False });
    }

    if !disabled {
        let on_click = Rc::new(on_click);
        let a11y_click = on_click.clone();
        let hover_ptr = pointer.clone();
        let down_ptr = pointer.clone();
        let up_ptr = pointer.clone();
        let out_ptr = pointer;
        btn = btn
            .track_focus(&focus_handle.clone().tab_stop(true))
            .on_hover(move |hovered, window, cx| {
                PointerState::set_hovered(&hover_ptr, *hovered, window, cx);
            })
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                let changed = down_ptr.update(cx, |state, _| {
                    let c = !state.pressed;
                    state.pressed = true;
                    c
                });
                if changed {
                    window.refresh();
                }
                // Keep keyboard focus inside the RichEditBox when clicking toolbar buttons.
                window.prevent_default();
                cx.stop_propagation();
            })
            .on_mouse_up(MouseButton::Left, move |_, window, cx| {
                let changed = up_ptr.update(cx, |state, _| {
                    let c = state.pressed;
                    state.pressed = false;
                    c
                });
                if changed {
                    window.refresh();
                }
            })
            .on_mouse_up_out(MouseButton::Left, move |_, window, cx| {
                let changed = out_ptr.update(cx, |state, _| {
                    let c = state.pressed;
                    state.pressed = false;
                    c
                });
                if changed {
                    window.refresh();
                }
            })
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                on_click(window, cx);
            })
            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                a11y_click(window, cx);
            });
    }

    btn = btn.child(Icon::new(icon).filled(is_active).size(icon_size));

    if is_active && !disabled {
        btn = btn.child(
            div()
                .absolute()
                .bottom(px(2.0))
                .left(px(6.0))
                .right(px(6.0))
                .h(px(2.0))
                .rounded(px(1.0))
                .bg(accent_pill),
        );
    }

    if let Some(overlay) = focus_visual_overlay(focus_visible, radius, theme) {
        btn = btn.child(overlay);
    }

    btn.a11y_disabled(disabled).into_any_element()
}

fn span_highlight_style(
    fmt: RichTextFormat,
    theme: &WinUiTheme,
    disabled: bool,
    disabled_fg: Hsla,
) -> HighlightStyle {
    let mut hl = HighlightStyle::default();
    if let Some(fg) = fmt.foreground {
        hl.color = Some(if disabled {
            disabled_fg
        } else {
            resolve_color_spec(fg, theme)
        });
    }
    if let Some(bg) = fmt.highlight {
        hl.background_color = Some(resolve_color_spec(bg, theme));
    }
    if fmt.bold {
        hl.font_weight = Some(FontWeight::BOLD);
    }
    if fmt.italic {
        hl.font_style = Some(FontStyle::Italic);
    }
    if fmt.underline {
        hl.underline = Some(UnderlineStyle {
            thickness: px(1.0),
            color: hl.color,
            wavy: false,
        });
    }
    if fmt.strikethrough {
        hl.strikethrough = Some(StrikethroughStyle {
            thickness: px(1.0),
            color: hl.color,
        });
    }
    hl
}

fn merge_selection_highlight(
    existing: Vec<(Range<usize>, HighlightStyle)>,
    sel: Range<usize>,
    selection_bg: Hsla,
) -> Vec<(Range<usize>, HighlightStyle)> {
    let mut out = Vec::with_capacity(existing.len() + 3);
    let mut cursor = sel.start;

    for (range, style) in existing {
        if range.end <= sel.start || range.start >= sel.end {
            out.push((range, style));
            continue;
        }
        if range.start < sel.start {
            out.push((range.start..sel.start, style));
        }
        let overlap_start = range.start.max(sel.start);
        let overlap_end = range.end.min(sel.end);
        if cursor < overlap_start {
            out.push((
                cursor..overlap_start,
                HighlightStyle {
                    background_color: Some(selection_bg),
                    ..Default::default()
                },
            ));
        }
        let mut merged = style;
        merged.background_color = Some(selection_bg);
        out.push((overlap_start..overlap_end, merged));
        cursor = cursor.max(overlap_end);
        if range.end > sel.end {
            out.push((sel.end..range.end, style));
        }
    }

    if cursor < sel.end {
        out.push((
            cursor..sel.end,
            HighlightStyle {
                background_color: Some(selection_bg),
                ..Default::default()
            },
        ));
    }

    out.sort_by_key(|(r, _)| r.start);
    out
}
