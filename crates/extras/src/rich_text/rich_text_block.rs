//! WinUI 3 `RichTextBlock`: selectable rich formatted text with styled spans and paragraphs.

use std::ops::Range;

use gpui::{
    App, ElementId, FontStyle, FontWeight, HighlightStyle, InteractiveElement, IntoElement,
    ParentElement, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement,
    StrikethroughStyle, Styled, StyledText, TextAlign, TextStyleRefinement, UnderlineStyle, Window,
    div, px,
};
use gpui_base::{A11yDisabledExt as _, SelectableText, TestSupportExt as _, TextSelectionHandle};
use gpui_winui_foundation::{
    ColorRole, ColorSpec, Density, Direction, TypeRole, current_winui_theme, font_for_style,
    resolve_color_role, resolve_color_spec, text_style,
};

/// A styled inline text run inside a [`RichParagraph`].
#[derive(Clone, Debug)]
pub struct RichSpan {
    /// Text content of this inline span.
    pub text: SharedString,
    /// Renders with SemiBold/Bold emphasis (`FontWeight::SEMIBOLD`).
    pub bold: bool,
    /// Renders in italics (`FontStyle::Italic`).
    pub italic: bool,
    /// Renders with an underline decoration.
    pub underline: bool,
    /// Renders with a strikethrough decoration.
    pub strikethrough: bool,
    /// Renders with inline code tint background.
    pub code: bool,
    /// Optional semantic or literal foreground [`ColorSpec`].
    pub color: Option<ColorSpec>,
    /// Optional semantic or literal background highlight [`ColorSpec`].
    pub background: Option<ColorSpec>,
}

impl RichSpan {
    /// Creates a plain inline text span.
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            bold: false,
            italic: false,
            underline: false,
            strikethrough: false,
            code: false,
            color: None,
            background: None,
        }
    }

    /// Creates a SemiBold inline span.
    pub fn bold(text: impl Into<SharedString>) -> Self {
        Self::new(text).with_bold(true)
    }

    /// Creates an italic inline span.
    pub fn italic(text: impl Into<SharedString>) -> Self {
        Self::new(text).with_italic(true)
    }

    /// Creates an accented link-styled span (`ColorRole::AccentTextFillPrimary` + underline).
    pub fn accent(text: impl Into<SharedString>) -> Self {
        Self::new(text)
            .with_color(ColorRole::AccentTextFillPrimary)
            .with_underline(true)
    }

    /// Creates an inline code span (`CardBackgroundFillSecondary` wash).
    pub fn code(text: impl Into<SharedString>) -> Self {
        Self::new(text).with_code(true)
    }

    /// Enables or disables SemiBold weight on this span.
    pub fn with_bold(mut self, bold: bool) -> Self {
        self.bold = bold;
        self
    }

    /// Enables or disables italic styling on this span.
    pub fn with_italic(mut self, italic: bool) -> Self {
        self.italic = italic;
        self
    }

    /// Enables or disables underline decoration on this span.
    pub fn with_underline(mut self, underline: bool) -> Self {
        self.underline = underline;
        self
    }

    /// Enables or disables strikethrough decoration on this span.
    pub fn with_strikethrough(mut self, strikethrough: bool) -> Self {
        self.strikethrough = strikethrough;
        self
    }

    /// Enables or disables inline code background presentation on this span.
    pub fn with_code(mut self, code: bool) -> Self {
        self.code = code;
        self
    }

    /// Sets a semantic [`ColorRole`] or [`gpui_winui_foundation::Argb`] foreground color.
    pub fn with_color(mut self, color: impl Into<ColorSpec>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Sets a semantic [`ColorRole`] or [`gpui_winui_foundation::Argb`] background highlight.
    pub fn with_background(mut self, background: impl Into<ColorSpec>) -> Self {
        self.background = Some(background.into());
        self
    }
}

/// A paragraph of styled [`RichSpan`]s inside a [`RichTextBlock`].
#[derive(Clone, Debug, Default)]
pub struct RichParagraph {
    /// Optional Windows Type Ramp override for this paragraph (defaults to block's `TypeRole`).
    pub type_role: Option<TypeRole>,
    /// Ordered inline runs in this paragraph.
    pub spans: Vec<RichSpan>,
}

impl RichParagraph {
    /// Creates an empty paragraph.
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a single-span paragraph with default typography.
    pub fn text(text: impl Into<SharedString>) -> Self {
        Self {
            type_role: None,
            spans: vec![RichSpan::new(text)],
        }
    }

    /// Creates a heading paragraph styled with the given Windows Type Ramp [`TypeRole`].
    pub fn heading(role: TypeRole, text: impl Into<SharedString>) -> Self {
        Self {
            type_role: Some(role),
            spans: vec![RichSpan::new(text)],
        }
    }

    /// Overrides the Windows Type Ramp [`TypeRole`] for this paragraph.
    pub fn type_role(mut self, role: TypeRole) -> Self {
        self.type_role = Some(role);
        self
    }

    /// Appends one [`RichSpan`] to this paragraph.
    pub fn span(mut self, span: RichSpan) -> Self {
        self.spans.push(span);
        self
    }

    /// Appends multiple [`RichSpan`]s to this paragraph.
    pub fn spans(mut self, spans: impl IntoIterator<Item = RichSpan>) -> Self {
        self.spans.extend(spans);
        self
    }
}

/// WinUI 3 `RichTextBlock` rendering multi-paragraph styled rich text with the Windows Type Ramp
/// and `gpui_base::SelectableText` cross-paragraph selection and copy support.
#[derive(IntoElement)]
pub struct RichTextBlock {
    id: ElementId,
    paragraphs: Vec<RichParagraph>,
    default_role: TypeRole,
    is_text_selection_enabled: bool,
    paragraph_spacing: Option<Pixels>,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
}

impl RichTextBlock {
    /// Creates an empty [`RichTextBlock`] with [`TypeRole::Body`] and text selection enabled.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            paragraphs: Vec::new(),
            default_role: TypeRole::Body,
            is_text_selection_enabled: true,
            paragraph_spacing: None,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
        }
    }

    /// Appends one [`RichParagraph`].
    pub fn paragraph(mut self, paragraph: RichParagraph) -> Self {
        self.paragraphs.push(paragraph);
        self
    }

    /// Appends multiple [`RichParagraph`]s.
    pub fn paragraphs(mut self, paragraphs: impl IntoIterator<Item = RichParagraph>) -> Self {
        self.paragraphs.extend(paragraphs);
        self
    }

    /// Sets the default Windows Type Ramp [`TypeRole`] for paragraphs without an explicit override.
    pub fn type_role(mut self, role: TypeRole) -> Self {
        self.default_role = role;
        self
    }

    /// Controls whether the user can drag-select and copy text (`true` by default).
    pub fn is_text_selection_enabled(mut self, enabled: bool) -> Self {
        self.is_text_selection_enabled = enabled;
        self
    }

    /// Sets explicit vertical spacing between paragraphs (defaults to `8 epx` Standard / `6 epx` Compact).
    pub fn paragraph_spacing(mut self, spacing: impl Into<Pixels>) -> Self {
        self.paragraph_spacing = Some(spacing.into());
        self
    }

    /// Renders text in disabled ink (`TextFillDisabled`) and disables selection.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the Windows UIA accessible name for the rich text region.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for the rich text region.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }
}

impl RenderOnce for RichTextBlock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let compact = theme.layout.density == Density::Compact;
        let disabled = self.disabled;
        let selectable = self.is_text_selection_enabled && !disabled;
        let spacing = self
            .paragraph_spacing
            .unwrap_or_else(|| px(if compact { 6.0 } else { 8.0 }));

        let default_fg = resolve_color_role(
            if disabled {
                ColorRole::TextFillDisabled
            } else {
                ColorRole::TextFillPrimary
            },
            &theme,
        );
        let code_bg = resolve_color_role(ColorRole::ControlFillSecondary, &theme);
        let selection_bg =
            resolve_color_role(ColorRole::AccentFillSelectedTextBackground, &theme).opacity(0.35);
        let text_align = if theme.layout.direction == Direction::Rtl {
            TextAlign::Right
        } else {
            TextAlign::Left
        };

        let fallback_plain: String = self
            .paragraphs
            .iter()
            .map(|p| p.spans.iter().map(|s| s.text.as_ref()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n");

        let selection_handle = window
            .use_keyed_state((self.id.clone(), "rtb-selection-handle"), cx, |_, cx| {
                TextSelectionHandle::new(fallback_plain.clone(), cx)
            })
            .read(cx)
            .clone();

        let mut container = div()
            .id(self.id.clone())
            .test_support()
            .role(Role::Group)
            .aria_label(
                self.accessibility_label
                    .unwrap_or_else(|| SharedString::new_static("Rich Text Block")),
            )
            .aria_value(SharedString::from(fallback_plain))
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(spacing);

        if let Some(aid) = self.accessibility_id {
            container = container.accessibility_id(aid);
        }

        for (p_idx, paragraph) in self.paragraphs.into_iter().enumerate() {
            let role = paragraph.type_role.unwrap_or(self.default_role);
            let spec = theme.type_style(role);
            let base_font = font_for_style(&theme.typography, spec, cx);

            let mut full_text = String::new();
            let mut highlights: Vec<(Range<usize>, HighlightStyle)> = Vec::new();

            for span in paragraph.spans {
                let start = full_text.len();
                full_text.push_str(span.text.as_ref());
                let end = full_text.len();
                if start == end {
                    continue;
                }

                let mut hl = HighlightStyle::default();
                let mut has_hl = false;

                if let Some(color_spec) = span.color {
                    hl.color = Some(if disabled {
                        default_fg
                    } else {
                        resolve_color_spec(color_spec, &theme)
                    });
                    has_hl = true;
                }
                if let Some(bg_spec) = span.background {
                    hl.background_color = Some(resolve_color_spec(bg_spec, &theme));
                    has_hl = true;
                } else if span.code {
                    hl.background_color = Some(code_bg);
                    has_hl = true;
                }
                if span.bold {
                    hl.font_weight = Some(FontWeight::SEMIBOLD);
                    has_hl = true;
                }
                if span.italic {
                    hl.font_style = Some(FontStyle::Italic);
                    has_hl = true;
                }
                if span.underline {
                    hl.underline = Some(UnderlineStyle {
                        thickness: px(1.0),
                        color: hl.color,
                        wavy: false,
                    });
                    has_hl = true;
                }
                if span.strikethrough {
                    hl.strikethrough = Some(StrikethroughStyle {
                        thickness: px(1.0),
                        color: hl.color,
                    });
                    has_hl = true;
                }

                if has_hl {
                    highlights.push((start..end, hl));
                }
            }

            let shared_text = SharedString::from(full_text);
            if selectable {
                let refinement = TextStyleRefinement {
                    color: Some(default_fg),
                    font_family: Some(base_font.family),
                    font_fallbacks: base_font.fallbacks,
                    font_weight: Some(base_font.weight),
                    font_size: Some(px(spec.size).into()),
                    line_height: Some(px(spec.line_height).into()),
                    text_align: Some(text_align),
                    ..Default::default()
                };
                let selectable_el = SelectableText::with_handle(
                    (self.id.clone(), SharedString::from(format!("p-{p_idx}"))),
                    selection_handle.clone(),
                    shared_text,
                )
                .document_order(p_idx as u64)
                .text_style(refinement)
                .highlights(highlights)
                .selection_color(selection_bg);

                container = container.child(div().min_w_0().child(selectable_el));
            } else {
                let styled = StyledText::new(shared_text).with_highlights(highlights);
                container = container.child(
                    text_style(div().min_w_0().whitespace_normal(), role, window, cx)
                        .text_color(default_fg)
                        .child(styled),
                );
            }
        }

        container.a11y_disabled(disabled)
    }
}
