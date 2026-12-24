//! `TextBlock`.
//!
//! Port of the `TextBlock` element and the type ramp styles in
//! `controls/dev/CommonStyles/TextBlock_themeresources.xaml`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`). A `TextBlock` without a
//! style uses `XamlAutoFontFamily` at `ControlContentThemeFontSize`, does not wrap,
//! does not trim, and inherits its foreground. The type ramp styles set
//! `TextWrapping="Wrap"` and `TextTrimming="CharacterEllipsis"`.
//!
//! `CharacterSpacing` has no GPUI equivalent and is not supported.

use gpui::{
    App, ElementId, InteractiveText, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    StyledText, TextAlign, Window, div,
};
use gpui_winui_core::{
    paint::hsla,
    text::{TextSpec, TypeRamp},
    theme,
};
use gpui_winui_theme::{Color, Theme, keys};

use super::inline::{FlatText, Inline};

/// `TextWrapping`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TextWrapping {
    /// `NoWrap`.
    NoWrap,
    /// `Wrap`.
    Wrap,
    /// `WrapWholeWords`. GPUI breaks inside a word only when the word does not fit
    /// on a line by itself, so this behaves like `Wrap`.
    WrapWholeWords,
}

/// `TextTrimming`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TextTrimming {
    /// `None`: overflowing text is clipped.
    None,
    /// `CharacterEllipsis`.
    CharacterEllipsis,
    /// `WordEllipsis`, drawn as `CharacterEllipsis`.
    WordEllipsis,
    /// `Clip`.
    Clip,
}

/// Font and layout properties shared by `TextBlock` and `RichTextBlock`.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct TextProperties {
    pub style: Option<TypeRamp>,
    pub font_family: Option<SharedString>,
    pub font_size: Option<f32>,
    pub font_weight: Option<f32>,
    pub italic: bool,
    pub foreground: Option<Color>,
    pub wrapping: Option<TextWrapping>,
    pub trimming: Option<TextTrimming>,
    pub max_lines: Option<usize>,
    pub alignment: Option<TextAlign>,
}

impl TextProperties {
    /// The font: the style's (or the `TextBlock` default) with explicit overrides.
    pub fn spec(&self, theme: &Theme) -> TextSpec {
        let mut spec = match self.style {
            Some(ramp) => TextSpec::ramp(theme, ramp),
            None => TextSpec::new(
                "XamlAutoFontFamily",
                theme.double(keys::CONTROL_CONTENT_THEME_FONT_SIZE) as f32,
                gpui::FontWeight::NORMAL.0,
            ),
        };
        if let Some(family) = &self.font_family {
            spec = TextSpec::new(family, f32::from(spec.size), spec.weight.0);
        }
        if let Some(size) = self.font_size {
            spec = spec.with_size(size);
        }
        if let Some(weight) = self.font_weight {
            spec = spec.with_weight(weight);
        }
        spec
    }

    fn style_literal(&self, theme: &Theme, property: &str) -> Option<&'static str> {
        let style = theme.style(self.style?.style_key())?;
        style.get(property)?.literal()
    }

    /// `TextWrapping`: explicit, else the style's, else `NoWrap`.
    pub fn wrapping(&self, theme: &Theme) -> TextWrapping {
        self.wrapping
            .unwrap_or_else(|| match self.style_literal(theme, "TextWrapping") {
                Some("Wrap") => TextWrapping::Wrap,
                Some("WrapWholeWords") => TextWrapping::WrapWholeWords,
                _ => TextWrapping::NoWrap,
            })
    }

    /// `TextTrimming`: explicit, else the style's, else `None`.
    pub fn trimming(&self, theme: &Theme) -> TextTrimming {
        self.trimming
            .unwrap_or_else(|| match self.style_literal(theme, "TextTrimming") {
                Some("CharacterEllipsis") => TextTrimming::CharacterEllipsis,
                Some("WordEllipsis") => TextTrimming::WordEllipsis,
                Some("Clip") => TextTrimming::Clip,
                _ => TextTrimming::None,
            })
    }

    /// Applies font, size, line height, foreground, wrapping, and trimming to `element`.
    pub fn apply<E: Styled>(&self, element: E, theme: &Theme, window: &Window) -> E {
        let spec = self.spec(theme);
        let mut element = element
            .font(spec.font())
            .text_size(spec.size)
            .line_height(spec.line_height(window));
        if self.italic {
            element = element.italic();
        }
        if let Some(color) = self.foreground {
            element = element.text_color(hsla(color));
        }
        if let Some(alignment) = self.alignment {
            element = element.text_align(alignment);
        }
        let ellipsis = matches!(
            self.trimming(theme),
            TextTrimming::CharacterEllipsis | TextTrimming::WordEllipsis
        );
        match self.wrapping(theme) {
            TextWrapping::NoWrap => {
                element = element.whitespace_nowrap().overflow_hidden();
                if ellipsis {
                    element = element.text_ellipsis();
                }
            }
            TextWrapping::Wrap | TextWrapping::WrapWholeWords => {
                element = element.whitespace_normal();
                if let Some(lines) = self.max_lines {
                    element = element.line_clamp(lines);
                    if ellipsis {
                        element = element.text_ellipsis();
                    }
                }
            }
        }
        element
    }
}

macro_rules! text_properties {
    () => {
        /// Applies a type ramp style (`Style="{StaticResource …TextBlockStyle}"`).
        pub fn style(mut self, ramp: gpui_winui_core::text::TypeRamp) -> Self {
            self.props.style = Some(ramp);
            self
        }

        /// Sets `FontFamily` (an XAML family list such as `"Arial"`).
        pub fn font_family(mut self, family: impl Into<gpui::SharedString>) -> Self {
            self.props.font_family = Some(family.into());
            self
        }

        /// Sets `FontSize`.
        pub fn font_size(mut self, size: f32) -> Self {
            self.props.font_size = Some(size);
            self
        }

        /// Sets `FontWeight` (100–900).
        pub fn font_weight(mut self, weight: f32) -> Self {
            self.props.font_weight = Some(weight);
            self
        }

        /// Sets `FontStyle="Italic"`.
        pub fn italic(mut self) -> Self {
            self.props.italic = true;
            self
        }

        /// Sets `Foreground`. Without it the foreground is inherited.
        pub fn foreground(mut self, color: gpui_winui_theme::Color) -> Self {
            self.props.foreground = Some(color);
            self
        }

        /// Sets `TextWrapping`.
        pub fn wrapping(mut self, wrapping: $crate::text::TextWrapping) -> Self {
            self.props.wrapping = Some(wrapping);
            self
        }

        /// Sets `TextTrimming`.
        pub fn trimming(mut self, trimming: $crate::text::TextTrimming) -> Self {
            self.props.trimming = Some(trimming);
            self
        }

        /// Sets `MaxLines`.
        pub fn max_lines(mut self, lines: usize) -> Self {
            self.props.max_lines = Some(lines);
            self
        }

        /// Sets `TextAlignment`.
        pub fn text_alignment(mut self, alignment: gpui::TextAlign) -> Self {
            self.props.alignment = Some(alignment);
            self
        }

        /// Sets `IsTextSelectionEnabled`. Selection is keyed by `id`.
        pub fn selectable(mut self, id: impl Into<gpui::ElementId>, enabled: bool) -> Self {
            self.selection = enabled.then(|| id.into());
            self
        }

        /// Sets `SelectionHighlightColor`.
        pub fn selection_highlight_color(mut self, color: gpui_winui_theme::Color) -> Self {
            self.selection_highlight = Some(color);
            self
        }
    };
}
pub(crate) use text_properties;

/// A WinUI `TextBlock`: a light-weight text element.
///
/// ```
/// use gpui_winui_controls::text::TextBlock;
///
/// let greeting = TextBlock::new("Hello");
/// ```
#[derive(IntoElement)]
pub struct TextBlock {
    text: SharedString,
    inlines: Option<Vec<Inline>>,
    props: TextProperties,
    selection: Option<ElementId>,
    selection_highlight: Option<Color>,
}

impl TextBlock {
    /// A `TextBlock` with `Text`.
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            inlines: None,
            props: TextProperties::default(),
            selection: None,
            selection_highlight: None,
        }
    }

    /// A `TextBlock` with `Inlines`.
    pub fn inlines(inlines: impl IntoIterator<Item = impl Into<Inline>>) -> Self {
        let mut block = Self::new("");
        block.inlines = Some(inlines.into_iter().map(Into::into).collect());
        block
    }

    text_properties!();
}

/// Selectable text: its id, `SelectionHighlightColor`, and the selection shared by the
/// paragraphs of a block with the position in it.
pub(crate) type TextSelection = (
    ElementId,
    Option<Color>,
    Option<(gpui_base::TextSelectionHandle, u64)>,
);

/// A `Hyperlink.Click` handler, given the index of the clicked hyperlink.
pub(crate) type LinkClickHandler = std::rc::Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Renders flattened inlines: selectable, with clickable hyperlinks, or plain.
pub(crate) fn render_flat(
    flat: FlatText,
    selection: Option<TextSelection>,
    link_id: impl FnOnce() -> ElementId,
    on_link_click: Option<LinkClickHandler>,
) -> gpui::AnyElement {
    if let Some((id, color, handle)) = selection {
        // SelectableText does not report clicks on ranges: an invisible copy of the text
        // above it takes the clicks on the hyperlinks.
        let links = (!flat.links.is_empty()).then(|| {
            let mut links = flat.clone();
            for (_, highlight) in &mut links.highlights {
                highlight.color = Some(gpui::transparent_black());
                highlight.background_color = None;
                highlight.underline = None;
            }
            let id: ElementId = (id.clone(), "links").into();
            div()
                .absolute()
                .inset_0()
                .text_color(gpui::transparent_black())
                .child(render_links(links, id, on_link_click))
        });
        let mut text = match handle {
            Some((handle, order)) => {
                gpui_base::SelectableText::with_handle(id, handle, flat.text).document_order(order)
            }
            None => gpui_base::SelectableText::new(id, flat.text),
        };
        text = text.highlights(flat.highlights);
        if let Some(color) = color {
            text = text.selection_color(hsla(color));
        }
        return match links {
            Some(links) => div().relative().child(text).child(links).into_any_element(),
            None => text.into_any_element(),
        };
    }
    if flat.links.is_empty() {
        return StyledText::new(flat.text)
            .with_highlights(flat.highlights)
            .with_font_family_overrides(flat.families)
            .into_any_element();
    }
    render_links(flat, link_id(), on_link_click)
}

/// Text whose hyperlinks take clicks.
fn render_links(
    flat: FlatText,
    id: ElementId,
    on_link_click: Option<LinkClickHandler>,
) -> gpui::AnyElement {
    let styled = StyledText::new(flat.text)
        .with_highlights(flat.highlights)
        .with_font_family_overrides(flat.families);
    let (ranges, uris): (Vec<_>, Vec<_>) = flat.links.into_iter().unzip();
    InteractiveText::new(id, styled)
        .on_click(ranges, move |index, window, cx| {
            // `Hyperlink.Click`, then `NavigateUri` if the link has one.
            if let Some(handler) = &on_link_click {
                handler(index, window, cx);
            }
            if !uris[index].is_empty() {
                cx.open_url(&uris[index]);
            }
        })
        .into_any_element()
}

impl RenderOnce for TextBlock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let flat = match &self.inlines {
            Some(inlines) => FlatText::new(inlines, &theme),
            None => FlatText {
                text: self.text.clone(),
                ..FlatText::default()
            },
        };
        // Hyperlinks need retained state; key it by the text unless an id is given.
        let link_id = self
            .selection
            .clone()
            .unwrap_or_else(|| ElementId::Name(format!("text-block:{}", flat.text).into()));
        let content = render_flat(
            flat,
            self.selection
                .map(|id| (id, self.selection_highlight, None)),
            move || link_id,
            None,
        );
        self.props.apply(div(), &theme, window).child(content)
    }
}

#[cfg(test)]
mod tests {
    use gpui_winui_theme::ThemeVariant;

    use super::*;

    #[test]
    fn type_ramp_styles_wrap_and_trim() {
        let theme = Theme::new(ThemeVariant::Light);
        let plain = TextProperties::default();
        assert_eq!(plain.wrapping(&theme), TextWrapping::NoWrap);
        assert_eq!(plain.trimming(&theme), TextTrimming::None);
        let body = TextProperties {
            style: Some(TypeRamp::Body),
            ..TextProperties::default()
        };
        assert_eq!(body.wrapping(&theme), TextWrapping::Wrap);
        assert_eq!(body.trimming(&theme), TextTrimming::CharacterEllipsis);
    }

    #[test]
    fn explicit_font_overrides_the_style() {
        let theme = Theme::new(ThemeVariant::Light);
        let props = TextProperties {
            style: Some(TypeRamp::Title),
            font_family: Some("Arial".into()),
            font_size: Some(24.0),
            ..TextProperties::default()
        };
        let spec = props.spec(&theme);
        assert_eq!(spec.family.as_ref(), "Arial");
        assert_eq!(spec.size, gpui::px(24.0));
        assert_eq!(spec.weight, gpui::FontWeight(600.0));
    }
}
