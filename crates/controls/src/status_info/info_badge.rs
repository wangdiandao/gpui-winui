//! `InfoBadge`.
//!
//! Port of `DefaultInfoBadgeStyle` and the severity styles in
//! `controls/dev/InfoBadge/InfoBadge_themeresources.xaml`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`). The template is a
//! `RootGrid` with a value `TextBlock` and an icon `Viewbox`; `DisplayKindStates`
//! (`Dot`, `FontIcon`, `Value`) pick one. `InfoBadge::MeasureOverride` keeps the
//! badge at least as wide as it is tall, and `OnSizeChanged` rounds the corners to
//! half the height.

use gpui::{
    App, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce, StyleRefinement,
    Styled, Window, div, px,
};
use gpui_base::{StyledExt as _, TestSupportExt};
use gpui_winui_core::{
    icons::Glyph,
    paint::{BackgroundSizing, Chrome, hsla},
    text::TextSpec,
    theme,
};
use gpui_winui_theme::{Brush, Color, CornerRadius, StyleKey, Thickness, keys, styles};

use crate::common::{presenter::chrome_layer_with_focus, style::StyleExt};

/// `FontIconSource`/`SymbolIconSource` render at a default `FontSize` of 20; the
/// `IconPresenter` `Viewbox` scales them to the available height.
const ICON_SOURCE_SIZE: f32 = 20.0;

/// The severity styles defined next to `DefaultInfoBadgeStyle`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum InfoBadgeSeverity {
    /// `DefaultInfoBadgeStyle` (accent background).
    #[default]
    Default,
    /// `Attention*InfoBadgeStyle`.
    Attention,
    /// `Informational*InfoBadgeStyle`.
    Informational,
    /// `Success*InfoBadgeStyle`.
    Success,
    /// `Caution*InfoBadgeStyle`.
    Caution,
    /// `Critical*InfoBadgeStyle`.
    Critical,
}

impl InfoBadgeSeverity {
    /// The `<Severity>IconInfoBadgeStyle` `IconSource` glyph: a `FontIconSource` glyph
    /// or the code point of the `SymbolIconSource` symbol.
    pub fn icon(self) -> Option<Glyph> {
        match self {
            Self::Default => None,
            Self::Attention => Some(Glyph::new('\u{EA38}')),
            Self::Informational => Some(Glyph::new('\u{F13F}')),
            // Symbol.Accept, Symbol.Important, Symbol.Cancel.
            Self::Success => Some(Glyph::new('\u{E10B}')),
            Self::Caution => Some(Glyph::new('\u{E171}')),
            Self::Critical => Some(Glyph::new('\u{E10A}')),
        }
    }

    fn style(self, kind: Kind) -> Option<StyleKey> {
        use Kind::{Dot, Icon, Value};
        Some(match (self, kind) {
            (Self::Default, _) => return None,
            (Self::Attention, Dot) => styles::ATTENTION_DOT_INFO_BADGE_STYLE,
            (Self::Attention, Value) => styles::ATTENTION_VALUE_INFO_BADGE_STYLE,
            (Self::Attention, Icon) => styles::ATTENTION_ICON_INFO_BADGE_STYLE,
            (Self::Informational, Dot) => styles::INFORMATIONAL_DOT_INFO_BADGE_STYLE,
            (Self::Informational, Value) => styles::INFORMATIONAL_VALUE_INFO_BADGE_STYLE,
            (Self::Informational, Icon) => styles::INFORMATIONAL_ICON_INFO_BADGE_STYLE,
            (Self::Success, Dot) => styles::SUCCESS_DOT_INFO_BADGE_STYLE,
            (Self::Success, Value) => styles::SUCCESS_VALUE_INFO_BADGE_STYLE,
            (Self::Success, Icon) => styles::SUCCESS_ICON_INFO_BADGE_STYLE,
            (Self::Caution, Dot) => styles::CAUTION_DOT_INFO_BADGE_STYLE,
            (Self::Caution, Value) => styles::CAUTION_VALUE_INFO_BADGE_STYLE,
            (Self::Caution, Icon) => styles::CAUTION_ICON_INFO_BADGE_STYLE,
            (Self::Critical, Dot) => styles::CRITICAL_DOT_INFO_BADGE_STYLE,
            (Self::Critical, Value) => styles::CRITICAL_VALUE_INFO_BADGE_STYLE,
            (Self::Critical, Icon) => styles::CRITICAL_ICON_INFO_BADGE_STYLE,
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Dot,
    Value,
    Icon,
}

/// A WinUI `InfoBadge`: a dot, a number, or an icon that draws attention.
#[derive(IntoElement)]
pub struct InfoBadge {
    id: ElementId,
    severity: InfoBadgeSeverity,
    value: Option<u32>,
    icon: Option<Glyph>,
    severity_icon: bool,
    background: Option<Color>,
    opacity: f32,
    style: StyleRefinement,
}

impl InfoBadge {
    /// Creates a dot badge with the default style.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            severity: InfoBadgeSeverity::Default,
            value: None,
            icon: None,
            severity_icon: false,
            background: None,
            opacity: 1.0,
            style: StyleRefinement::default(),
        }
    }

    /// Applies a severity style (`Style="{StaticResource <Severity>…InfoBadgeStyle}"`).
    pub fn severity(mut self, severity: InfoBadgeSeverity) -> Self {
        self.severity = severity;
        self
    }

    /// Sets `Value` (`None` is `-1`, no value). A value takes precedence over an icon.
    pub fn value(mut self, value: Option<u32>) -> Self {
        self.value = value;
        self
    }

    /// Sets `IconSource` to a symbol-font glyph.
    pub fn icon(mut self, glyph: Glyph) -> Self {
        self.icon = Some(glyph);
        self
    }

    /// Uses the severity's icon (`<Severity>IconInfoBadgeStyle`).
    pub fn severity_icon(mut self) -> Self {
        self.severity_icon = true;
        self
    }

    /// Overrides `Background`.
    pub fn background(mut self, color: Color) -> Self {
        self.background = Some(color);
        self
    }

    /// Sets `Opacity`.
    pub fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity;
        self
    }
}

impl Styled for InfoBadge {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for InfoBadge {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.severity_icon {
            self.icon = self.severity.icon().or(self.icon);
        }
        let theme = theme(cx).clone();
        let kind = if self.value.is_some() {
            Kind::Value
        } else if self.icon.is_some() {
            Kind::Icon
        } else {
            Kind::Dot
        };
        let style = theme.control_style("InfoBadge", self.severity.style(kind));
        let number = |name: &str| style.number(name).unwrap_or_default() as f32;
        let (min_width, min_height, max_height) =
            (number("MinWidth"), number("MinHeight"), number("MaxHeight"));
        let padding = style.thickness("Padding").unwrap_or_default();
        let background = self
            .background
            .map(Brush::Solid)
            .or_else(|| style.brush("Background"))
            .unwrap_or_else(|| theme.brush(keys::INFO_BADGE_BACKGROUND));
        let foreground = style
            .brush("Foreground")
            .unwrap_or_else(|| theme.brush(keys::INFO_BADGE_FOREGROUND))
            .representative_color()
            .with_opacity(self.opacity);
        let background = crate::common::style::faded(background, self.opacity);

        let (content, height) = match kind {
            Kind::Dot => (None, min_height),
            Kind::Value => {
                let margin = theme.thickness(keys::VALUE_INFO_BADGE_TEXT_MARGIN);
                let text = TextSpec::control(&theme)
                    .with_size(theme.double(keys::INFO_BADGE_VALUE_FONT_SIZE) as f32);
                let line = f32::from(text.line_height(window));
                let height = (padding.top + margin.top + line + margin.bottom + padding.bottom)
                    .clamp(min_height, max_height);
                let content = div()
                    .pl(px(margin.left))
                    .pr(px(margin.right))
                    .pb(px(margin.bottom))
                    .pt(px(margin.top))
                    .font(text.font())
                    .text_size(text.size)
                    .line_height(px(line))
                    .child(self.value.unwrap_or_default().to_string());
                (Some(content), height)
            }
            Kind::Icon => {
                let margin = theme.thickness(keys::ICON_INFO_BADGE_FONT_ICON_MARGIN);
                let height =
                    (padding.top + margin.top + ICON_SOURCE_SIZE + margin.bottom + padding.bottom)
                        .clamp(min_height, max_height);
                // The Viewbox scales the icon to the height left by padding and margin.
                let glyph_size =
                    (height - padding.top - padding.bottom - margin.top - margin.bottom).max(0.0);
                let symbol = TextSpec::symbol(&theme, glyph_size);
                let glyph = self.icon.map(|glyph| glyph.char().to_string());
                let content = div()
                    .pl(px(margin.left))
                    .pr(px(margin.right))
                    .pt(px(margin.top))
                    .pb(px(margin.bottom))
                    .font(symbol.font())
                    .text_size(symbol.size)
                    .line_height(px(glyph_size))
                    .children(glyph);
                (Some(content), height)
            }
        };

        div()
            .id(self.id.clone())
            .test_support()
            .relative()
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .h(px(height))
            // MeasureOverride: never narrower than tall.
            .min_w(px(height.max(min_width)))
            .pl(px(padding.left))
            .pr(px(padding.right))
            .pt(px(padding.top))
            .pb(px(padding.bottom))
            .text_color(hsla(foreground))
            .child(chrome_layer_with_focus(
                Chrome {
                    background,
                    background_sizing: BackgroundSizing::InnerBorderEdge,
                    border_brush: Brush::Solid(Color::TRANSPARENT),
                    border_thickness: Thickness::default(),
                    corner_radius: CornerRadius::uniform(height / 2.0),
                },
                None,
                &theme,
            ))
            .children(content)
            .refine_style(&self.style)
    }
}
