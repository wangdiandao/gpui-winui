//! WinUI 3 `MarkdownView`: Fluent-styled Markdown renderer backed by `gpui_base::text::TextView`.

use std::sync::Arc;

use gpui::{
    App, ClickEvent, ElementId, FontWeight, HighlightStyle, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement, StyleRefinement,
    Styled, Window, div, px, rems,
};
use gpui_base::{
    A11yDisabledExt as _, TestSupportExt as _,
    text::{TextView, TextViewStyle},
};
use gpui_winui_foundation::{
    ColorRole, Density, ThemeMode, TypeRole, WinUiTheme, current_winui_theme, font_for_role,
    resolve_color_role, text_style,
};

type LinkClickCallback =
    Arc<dyn Fn(&SharedString, &ClickEvent, &mut Window, &mut App) + Send + Sync>;

/// WinUI 3 styled Markdown viewer backed by `gpui_base::text::TextView`.
///
/// Automatically applies the Windows Type Ramp (`Title` / `Subtitle` / `BodyLargeStrong` /
/// `BodyStrong` / `Body` / `Caption`), `AccentTextFillPrimary` links, and WinUI code,
/// table, and blockquote surfaces across Light, Dark, and High Contrast themes.
#[derive(IntoElement)]
pub struct MarkdownView {
    id: ElementId,
    source: SharedString,
    selectable: bool,
    scrollable: bool,
    max_lines: Option<usize>,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_link_click: Option<LinkClickCallback>,
}

impl MarkdownView {
    /// Creates a new WinUI 3 [`MarkdownView`] from Markdown source text.
    pub fn new(id: impl Into<ElementId>, source: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            source: source.into(),
            selectable: true,
            scrollable: false,
            max_lines: None,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
            on_link_click: None,
        }
    }

    /// Controls whether rendered Markdown text can be selected and copied (`true` by default).
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    /// Controls whether the document renders inside an internal virtualized scroll container.
    pub fn scrollable(mut self, scrollable: bool) -> Self {
        self.scrollable = scrollable;
        self
    }

    /// Clamps rendered output to at most `max_lines` body-text lines (ignored when `scrollable` is true).
    pub fn max_lines(mut self, max_lines: usize) -> Self {
        self.max_lines = Some(max_lines);
        self
    }

    /// Renders Markdown content in disabled ink and suppresses text selection.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the Windows UIA accessible name for the Markdown document container.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for the Markdown document container.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Intercepts link clicks instead of delegating to `cx.open_url(...)`.
    pub fn on_link_click<F>(mut self, handler: F) -> Self
    where
        F: Fn(&SharedString, &ClickEvent, &mut Window, &mut App) + Send + Sync + 'static,
    {
        self.on_link_click = Some(Arc::new(handler));
        self
    }
}

/// Builds a WinUI 3 [`TextViewStyle`] mapped from the active [`WinUiTheme`].
pub fn winui_markdown_style(theme: &WinUiTheme, disabled: bool, cx: &App) -> TextViewStyle {
    let is_dark = theme.mode() == ThemeMode::Dark;
    let compact = theme.layout.density == Density::Compact;

    let fg = resolve_color_role(
        if disabled {
            ColorRole::TextFillDisabled
        } else {
            ColorRole::TextFillPrimary
        },
        theme,
    );
    let muted = resolve_color_role(
        if disabled {
            ColorRole::TextFillDisabled
        } else {
            ColorRole::TextFillSecondary
        },
        theme,
    );
    let link = resolve_color_role(
        if disabled {
            ColorRole::AccentTextFillDisabled
        } else {
            ColorRole::AccentTextFillPrimary
        },
        theme,
    );
    let link_hover = resolve_color_role(ColorRole::AccentTextFillSecondary, theme);
    let selection =
        resolve_color_role(ColorRole::AccentFillSelectedTextBackground, theme).opacity(0.35);
    let code_bg = resolve_color_role(ColorRole::CardBackgroundFillSecondary, theme);
    let inline_code_bg = resolve_color_role(ColorRole::ControlFillSecondary, theme);
    let border = resolve_color_role(ColorRole::CardStrokeDefault, theme);
    let accent_border = resolve_color_role(ColorRole::AccentFillDefault, theme);
    let quote_bg = resolve_color_role(ColorRole::LayerFillDefault, theme);
    let row_hover = resolve_color_role(ColorRole::SubtleFillSecondary, theme);

    let h1_spec = theme.type_style(TypeRole::Title);
    let h2_spec = theme.type_style(TypeRole::Subtitle);
    let h3_spec = theme.type_style(TypeRole::BodyLargeStrong);
    let h4_spec = theme.type_style(TypeRole::BodyStrong);
    let h5_spec = theme.type_style(TypeRole::Body);
    let h6_spec = theme.type_style(TypeRole::Caption);

    let ui_font = font_for_role(&theme.typography, TypeRole::BodyStrong, cx).family;
    let mono_family = SharedString::from(theme.typography.mono.primary.as_ref().to_owned());

    let mut code_block = StyleRefinement {
        background: Some(code_bg.into()),
        border_color: Some(border),
        border_widths: gpui::EdgesRefinement {
            top: Some(px(1.0).into()),
            right: Some(px(1.0).into()),
            bottom: Some(px(1.0).into()),
            left: Some(px(1.0).into()),
        },
        corner_radii: gpui::CornersRefinement {
            top_left: Some(px(4.0).into()),
            top_right: Some(px(4.0).into()),
            bottom_right: Some(px(4.0).into()),
            bottom_left: Some(px(4.0).into()),
        },
        ..Default::default()
    };
    code_block.text.font_family = Some(mono_family.clone());

    let mut inline_code_style = StyleRefinement {
        background: Some(inline_code_bg.into()),
        border_color: Some(border),
        border_widths: gpui::EdgesRefinement {
            top: Some(px(1.0).into()),
            right: Some(px(1.0).into()),
            bottom: Some(px(1.0).into()),
            left: Some(px(1.0).into()),
        },
        corner_radii: gpui::CornersRefinement {
            top_left: Some(px(4.0).into()),
            top_right: Some(px(4.0).into()),
            bottom_right: Some(px(4.0).into()),
            bottom_left: Some(px(4.0).into()),
        },
        ..Default::default()
    };
    inline_code_style.text.font_family = Some(mono_family);

    let blockquote_style = StyleRefinement {
        background: Some(quote_bg.into()),
        border_color: Some(accent_border),
        border_widths: gpui::EdgesRefinement {
            top: Some(px(0.0).into()),
            right: Some(px(0.0).into()),
            bottom: Some(px(0.0).into()),
            left: Some(px(3.0).into()),
        },
        corner_radii: gpui::CornersRefinement {
            top_left: Some(px(4.0).into()),
            top_right: Some(px(4.0).into()),
            bottom_right: Some(px(4.0).into()),
            bottom_left: Some(px(4.0).into()),
        },
        padding: gpui::EdgesRefinement {
            top: Some(px(if compact { 6.0 } else { 8.0 }).into()),
            right: Some(px(12.0).into()),
            bottom: Some(px(if compact { 6.0 } else { 8.0 }).into()),
            left: Some(px(12.0).into()),
        },
        ..Default::default()
    };

    let table_style = StyleRefinement {
        border_color: Some(border),
        corner_radii: gpui::CornersRefinement {
            top_left: Some(px(4.0).into()),
            top_right: Some(px(4.0).into()),
            bottom_right: Some(px(4.0).into()),
            bottom_left: Some(px(4.0).into()),
        },
        ..Default::default()
    };

    TextViewStyle::default()
        .with_foreground(fg)
        .with_muted_foreground(muted)
        .with_link(link)
        .with_link_hover(link_hover)
        .with_selection(selection)
        .with_code_background(code_bg)
        .with_border(border)
        .with_paragraph_gap(rems(if compact { 0.5 } else { 0.75 }))
        .with_heading(move |level| {
            let spec = match level {
                1 => h1_spec,
                2 => h2_spec,
                3 => h3_spec,
                4 => h4_spec,
                5 => h5_spec,
                _ => h6_spec,
            };
            let mut s = StyleRefinement::default();
            s.text.font_family = Some(ui_font.clone());
            s.text.font_size = Some(px(spec.size).into());
            s.text.line_height = Some(px(spec.line_height).into());
            s.text.font_weight = Some(FontWeight(f32::from(spec.weight)));
            s.text.color = Some(fg);
            s
        })
        .with_code_block(code_block)
        .with_inline_code(HighlightStyle {
            background_color: Some(inline_code_bg),
            ..Default::default()
        })
        .with_inline_code_style(inline_code_style)
        .with_blockquote_style(blockquote_style)
        .with_table(table_style)
        .with_table_row_hover(row_hover)
        .with_dark(is_dark)
}

impl RenderOnce for MarkdownView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let style = winui_markdown_style(&theme, self.disabled, cx);

        let mut view = TextView::markdown((self.id.clone(), "md-text"), self.source)
            .style(style)
            .selectable(self.selectable && !self.disabled)
            .scrollable(self.scrollable);

        if let Some(lines) = self.max_lines {
            view = view.max_lines(lines);
        }
        if let Some(handler) = self.on_link_click {
            view = view.on_link_click(move |url, event, window, cx| {
                handler(url, event, window, cx);
            });
        }

        let mut container = text_style(
            div().id(self.id).test_support().w_full().min_w_0(),
            TypeRole::Body,
            window,
            cx,
        )
        .role(Role::Group)
        .aria_label(
            self.accessibility_label
                .unwrap_or_else(|| SharedString::new_static("Markdown View")),
        )
        .child(view);

        if let Some(aid) = self.accessibility_id {
            container = container.accessibility_id(aid);
        }

        container.a11y_disabled(self.disabled)
    }
}
