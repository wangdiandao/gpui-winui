use gpui::{
    App, ElementId, Hsla, IntoElement, ParentElement, RenderOnce, SharedString, Styled, TextAlign,
    TextStyleRefinement, Window, div, px,
};
use gpui_base::SelectableText;
use gpui_winui_foundation::{
    ColorRole, ColorSpec, Direction, TypeRole, current_winui_theme, font_for_style,
    resolve_color_role, resolve_color_spec, text_style,
};

/// Truncation behavior applied when [`TextBlock`] content exceeds its available line width.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextTrimming {
    /// Do not append an ellipsis (default).
    #[default]
    None,
    /// Clip at character boundaries with a trailing ellipsis.
    CharacterEllipsis,
    /// Clip at word boundaries with a trailing ellipsis.
    WordEllipsis,
}

/// Non-editable WinUI 3 text element styled with the official Windows Type Ramp.
///
/// Supports all nine Windows [`TypeRole`] shorthands (`caption` through `display`), color role
/// overrides, multi-line wrapping, [`TextTrimming`] truncation, `max_lines` clamping, and
/// optional text selection backed by `gpui_base::SelectableText`.
#[derive(IntoElement)]
pub struct TextBlock {
    text: SharedString,
    role: TypeRole,
    color: ColorSpec,
    custom_color: Option<Hsla>,
    wrap: bool,
    trimming: TextTrimming,
    max_lines: Option<usize>,
    align: Option<TextAlign>,
    selectable: Option<ElementId>,
}

impl TextBlock {
    /// Creates a [`TextBlock`] with [`TypeRole::Body`] and [`ColorRole::TextFillPrimary`].
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            role: TypeRole::Body,
            color: ColorSpec::Role(ColorRole::TextFillPrimary),
            custom_color: None,
            wrap: false,
            trimming: TextTrimming::None,
            max_lines: None,
            align: None,
            selectable: None,
        }
    }

    /// Creates a `Caption` (`12/16`, Regular) text block.
    pub fn caption(text: impl Into<SharedString>) -> Self {
        Self::new(text)
            .type_role(TypeRole::Caption)
            .color(ColorRole::TextFillSecondary)
    }

    /// Creates a `Body` (`14/20`, Regular) text block.
    pub fn body(text: impl Into<SharedString>) -> Self {
        Self::new(text).type_role(TypeRole::Body)
    }

    /// Creates a `BodyStrong` (`14/20`, SemiBold) text block.
    pub fn body_strong(text: impl Into<SharedString>) -> Self {
        Self::new(text).type_role(TypeRole::BodyStrong)
    }

    /// Creates a `BodyLarge` (`18/24`, Regular) text block.
    pub fn body_large(text: impl Into<SharedString>) -> Self {
        Self::new(text).type_role(TypeRole::BodyLarge)
    }

    /// Creates a `BodyLargeStrong` (`18/24`, SemiBold) text block.
    pub fn body_large_strong(text: impl Into<SharedString>) -> Self {
        Self::new(text).type_role(TypeRole::BodyLargeStrong)
    }

    /// Creates a `Subtitle` (`20/28`, SemiBold) text block.
    pub fn subtitle(text: impl Into<SharedString>) -> Self {
        Self::new(text).type_role(TypeRole::Subtitle)
    }

    /// Creates a `Title` (`28/36`, SemiBold) text block.
    pub fn title(text: impl Into<SharedString>) -> Self {
        Self::new(text).type_role(TypeRole::Title)
    }

    /// Creates a `TitleLarge` (`40/52`, SemiBold) text block.
    pub fn title_large(text: impl Into<SharedString>) -> Self {
        Self::new(text).type_role(TypeRole::TitleLarge)
    }

    /// Creates a `Display` (`68/92`, SemiBold) text block.
    pub fn display(text: impl Into<SharedString>) -> Self {
        Self::new(text).type_role(TypeRole::Display)
    }

    /// Overrides the Windows Type Ramp [`TypeRole`].
    pub fn type_role(mut self, role: TypeRole) -> Self {
        self.role = role;
        self
    }

    /// Overrides the foreground [`ColorSpec`] (accepts [`ColorRole`] or [`gpui_winui_foundation::Argb`]).
    pub fn color(mut self, color: impl Into<ColorSpec>) -> Self {
        self.color = color.into();
        self.custom_color = None;
        self
    }

    /// Overrides the foreground color with an explicit GPUI [`Hsla`].
    pub fn color_hsla(mut self, color: impl Into<Hsla>) -> Self {
        self.custom_color = Some(color.into());
        self
    }

    /// Enables multi-line text wrapping (`whitespace_normal`).
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Enables single-line ellipsis truncation (shorthand for [`TextTrimming::CharacterEllipsis`]).
    pub fn truncate(mut self, truncate: bool) -> Self {
        self.trimming = if truncate {
            TextTrimming::CharacterEllipsis
        } else {
            TextTrimming::None
        };
        self
    }

    /// Sets explicit [`TextTrimming`] truncation behavior.
    pub fn trimming(mut self, trimming: TextTrimming) -> Self {
        self.trimming = trimming;
        self
    }

    /// Clamps rendered lines to at most `max_lines` (implies wrapping and ellipsis overflow).
    pub fn max_lines(mut self, max_lines: usize) -> Self {
        self.max_lines = Some(max_lines.max(1));
        self
    }

    /// Overrides horizontal text alignment (defaults to logical start based on theme direction).
    pub fn align(mut self, align: TextAlign) -> Self {
        self.align = Some(align);
        self
    }

    /// Enables user text selection and copy backed by `gpui_base::SelectableText`.
    pub fn selectable(mut self, id: impl Into<ElementId>) -> Self {
        self.selectable = Some(id.into());
        self
    }
}

impl RenderOnce for TextBlock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let color = self
            .custom_color
            .unwrap_or_else(|| resolve_color_spec(self.color, &theme));
        let style_spec = theme.type_style(self.role);

        if let Some(selectable_id) = self.selectable {
            let font = font_for_style(&theme.typography, style_spec, cx);
            let mut refinement = TextStyleRefinement {
                color: Some(color),
                font_family: Some(font.family),
                font_fallbacks: font.fallbacks,
                font_weight: Some(font.weight),
                font_size: Some(px(style_spec.size).into()),
                line_height: Some(px(style_spec.line_height).into()),
                text_align: Some(self.align.unwrap_or(
                    if theme.layout.direction == Direction::Rtl {
                        TextAlign::Right
                    } else {
                        TextAlign::Left
                    },
                )),
                ..Default::default()
            };
            if let Some(max_lines) = self.max_lines {
                refinement.line_clamp = Some(max_lines);
            }
            let selection_bg =
                resolve_color_role(ColorRole::AccentFillSelectedTextBackground, &theme);
            return div()
                .min_w_0()
                .child(
                    SelectableText::new(selectable_id, self.text)
                        .text_style(refinement)
                        .selection_color(selection_bg),
                )
                .into_any_element();
        }

        let mut el = text_style(div().min_w_0(), self.role, window, cx).text_color(color);
        if let Some(align) = self.align {
            el = el.text_align(align);
        }
        if self.wrap || self.max_lines.is_some() {
            el = el.whitespace_normal();
        }
        match self.trimming {
            TextTrimming::None => {}
            TextTrimming::CharacterEllipsis | TextTrimming::WordEllipsis => {
                if self.max_lines.is_none() {
                    el = el.truncate();
                } else {
                    el = el.overflow_hidden().text_ellipsis();
                }
            }
        }
        if let Some(max_lines) = self.max_lines {
            el = el.overflow_hidden().text_ellipsis().line_clamp(max_lines);
        }
        el.child(self.text).into_any_element()
    }
}
