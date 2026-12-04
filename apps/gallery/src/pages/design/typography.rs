//! Interactive **Typography** Design Guidance page showcasing all 9 Windows Type Ramp steps,
//! live `TextScale` (`1.0..=2.0`) preview, font fallback chains, and [`mono_text_style`].

use gpui::{
    AnyView, App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render,
    SharedString, Styled, Subscription, Window, div, px,
};
use gpui_base::LogicalStyledExt as _;
use gpui_winui::{
    Button, ColorRole, Divider, SelectorBar, SelectorBarItem, Slider, SliderEvent, SliderState,
    StackPanel, Surface, TextBlock, ThemeScope, ToggleButton, TypeRole, WrapPanel,
    current_winui_theme, foundation::mono_text_style, resolve_color_role, theme::OpticalRamp,
};

use crate::{
    catalog::DesignTopic,
    control_example::ControlExample,
    pages::{
        PageContext,
        design::{control_radius, navigate_related, related_topics},
    },
};

/// Constructs the interactive **Typography** Design Guidance page view.
pub fn build_page(page_ctx: PageContext, window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| TypographyGuidancePage::new(page_ctx, window, cx))
        .into()
}

fn role_meta(role: TypeRole) -> (&'static str, &'static str, &'static str) {
    match role {
        TypeRole::Caption => (
            "Caption",
            "CaptionTextBlockStyle",
            "Metadata, timestamps, footnotes",
        ),
        TypeRole::Body => (
            "Body",
            "BodyTextBlockStyle",
            "Standard reading copy and form content",
        ),
        TypeRole::BodyStrong => (
            "Body Strong",
            "BodyStrongTextBlockStyle",
            "Emphasized inline headings and card headers",
        ),
        TypeRole::BodyLarge => (
            "Body Large",
            "BodyLargeTextBlockStyle",
            "Lead paragraphs and prominent callouts",
        ),
        TypeRole::BodyLargeStrong => (
            "Body Large Strong",
            "BodyLargeStrongTextBlockStyle",
            "Emphasized lead headings and sub-banners",
        ),
        TypeRole::Subtitle => (
            "Subtitle",
            "SubtitleTextBlockStyle",
            "Section titles within pages",
        ),
        TypeRole::Title => ("Title", "TitleTextBlockStyle", "Primary page headers"),
        TypeRole::TitleLarge => (
            "Title Large",
            "TitleLargeTextBlockStyle",
            "Hero headers and landing banners",
        ),
        TypeRole::Display => (
            "Display",
            "DisplayTextBlockStyle",
            "Expressive oversized hero numerals & titles",
        ),
    }
}

fn optical_label(ramp: OpticalRamp) -> &'static str {
    match ramp {
        OpticalRamp::Caption => "OpticalRamp::Caption",
        OpticalRamp::Text => "OpticalRamp::Text",
        OpticalRamp::Display => "OpticalRamp::Display",
    }
}

fn weight_label(weight: u16) -> &'static str {
    match weight {
        600 => "SemiBold (600)",
        _ => "Regular (400)",
    }
}

struct TypographyGuidancePage {
    page_ctx: PageContext,
    scale_slider: Entity<SliderState>,
    mono_role: TypeRole,
    _subscriptions: Vec<Subscription>,
}

impl TypographyGuidancePage {
    fn new(page_ctx: PageContext, _window: &mut Window, cx: &mut Context<Self>) -> Self {
        let initial_scale = page_ctx.app_state.read(cx).text_scale;
        let scale_slider = cx.new(|_| {
            SliderState::new()
                .min(1.0)
                .max(2.0)
                .step(0.05)
                .default_value(initial_scale)
        });
        let sub = cx.subscribe(&scale_slider, |_, _, _: &SliderEvent, cx| {
            cx.notify();
        });
        Self {
            page_ctx,
            scale_slider,
            mono_role: TypeRole::Body,
            _subscriptions: vec![sub],
        }
    }
}

impl Render for TypographyGuidancePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let base_theme = (*current_winui_theme(window, cx)).clone();
        let preview_scale = self.scale_slider.read(cx).value().end().clamp(1.0, 2.0);
        let scaled_theme = base_theme.clone().text_scale(preview_scale);
        let scale_pct = (preview_scale * 100.0).round() as u32;

        // 1. Full 9-step Windows Type Ramp with live TextScale preview.
        let mut ramp_rows = StackPanel::vertical().spacing(px(10.0)).w_full();
        for role in TypeRole::ALL {
            let (name, xaml_style, usage) = role_meta(role);
            let unscaled = role.style();
            let scaled = scaled_theme.type_style(role);
            let spec_line = format!(
                "{:.0} / {:.0} epx (base {:.0}/{:.0}) · {} · {}",
                scaled.size,
                scaled.line_height,
                unscaled.size,
                unscaled.line_height,
                weight_label(scaled.weight),
                optical_label(scaled.optical),
            );
            let specimen_text = if role == TypeRole::Display {
                "Windows 11"
            } else {
                "The quick brown fox jumps over the lazy dog 0123456789"
            };

            ramp_rows = ramp_rows.child(
                Surface::card_solid().padding(px(12.0)).child(
                    div()
                        .w_full()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(
                            div()
                                .flex_row_dir(cx)
                                .flex_wrap()
                                .items_center()
                                .justify_between()
                                .gap(px(8.0))
                                .child(TextBlock::body_strong(format!("{name} · {xaml_style}")))
                                .child(TextBlock::caption(spec_line)),
                        )
                        .child(TextBlock::new(specimen_text).type_role(role).wrap(true))
                        .child(TextBlock::caption(usage)),
                ),
            );
        }

        let scale_presets = [1.0_f32, 1.25, 1.5, 1.75, 2.0];
        let mut preset_row = WrapPanel::new()
            .horizontal_spacing(px(6.0))
            .vertical_spacing(px(6.0));
        for factor in scale_presets {
            let pct = (factor * 100.0).round() as u32;
            let slider = self.scale_slider.clone();
            let btn = ToggleButton::new(SharedString::from(format!("type-scale-preset-{pct}")))
                .label(format!("{pct}%"))
                .checked((preview_scale - factor).abs() < 0.03)
                .accessibility_label(format!("Set text scale preview to {pct} percent"))
                .accessibility_id(format!("gallery.design.typography.scale.{pct}"))
                .on_change(move |_, _, window, cx| {
                    slider.update(cx, |s, cx| {
                        s.set_value(factor, window, cx);
                    });
                });
            preset_row = preset_row.child(btn);
        }

        let app_state_apply = self.page_ctx.app_state.clone();
        let ramp_example = ControlExample::new(
            "design-typography-ramp",
            "Windows Type Ramp (9 roles) & live TextScale",
        )
        .description(
            "All 9 official WinUI 3 type roles with Segoe UI Variable optical sizing and proportional accessibility TextScale (100%–200%).",
        )
        .doc_url(DesignTopic::Typography.doc_url())
        .accessibility_id("gallery.design.typography.ramp")
        .source_code(
            "use gpui_winui::{TextBlock, ThemeScope, TypeRole, WinUiTheme};\n\n\
             let scaled = WinUiTheme::dark().text_scale(1.25);\n\
             ThemeScope::new(\n\
                 TextBlock::new(\"Section Header\").type_role(TypeRole::Subtitle)\n\
             ).theme(scaled)",
        )
        .preview(ThemeScope::new(ramp_rows).theme(scaled_theme))
        .option(
            Slider::new("design-typography-scale-slider", &self.scale_slider)
                .header(format!("Preview TextScale: {scale_pct}%"))
                .tick_frequency(0.25)
                .value_formatter(|v| SharedString::from(format!("{}%", (v * 100.0).round() as u32)))
                .accessibility_label("Typography preview text scale")
                .accessibility_id("gallery.design.typography.scale.slider"),
        )
        .option(preset_row)
        .option(
            Button::new("design-typography-apply-scale")
                .accent()
                .label(format!("Apply {scale_pct}% to Gallery"))
                .accessibility_id("gallery.design.typography.scale.apply")
                .on_click(move |_, _, cx| {
                    app_state_apply.update(cx, |s, cx| {
                        s.set_text_scale(preview_scale);
                        s.apply(cx);
                        cx.notify();
                    });
                }),
        );

        // 2. Font fallback chain showcase.
        let ui_stack = &base_theme.typography.ui;
        let mono_stack = &base_theme.typography.mono;
        let ui_chain = std::iter::once(ui_stack.primary.as_ref())
            .chain(ui_stack.fallback.iter().map(|f| f.as_ref()))
            .collect::<Vec<_>>()
            .join(" -> ");
        let mono_chain = std::iter::once(mono_stack.primary.as_ref())
            .chain(mono_stack.fallback.iter().map(|f| f.as_ref()))
            .collect::<Vec<_>>()
            .join(" -> ");

        let fallback_example = ControlExample::new(
            "design-typography-fallbacks",
            "Cross-platform UI & CJK font fallback chain",
        )
        .description(
            "WinUiTheme resolves Segoe UI Variable first on Windows 11 and degrades cleanly across macOS, Linux, and CJK glyph ranges.",
        )
        .doc_url(DesignTopic::Typography.doc_url())
        .accessibility_id("gallery.design.typography.fallbacks")
        .source_code(
            "use gpui_winui::theme::FontFamilies;\n\n\
             let ui = FontFamilies::ui_default();\n\
             let mono = FontFamilies::monospace_default();",
        )
        .preview(
            StackPanel::vertical()
                .spacing(px(10.0))
                .w_full()
                .child(
                    Surface::card_solid().padding(px(12.0)).child(
                        StackPanel::vertical()
                            .spacing(px(4.0))
                            .child(TextBlock::body_strong("UI Font Stack"))
                            .child(TextBlock::caption(ui_chain).wrap(true))
                            .child(Divider::horizontal())
                            .child(
                                TextBlock::body(
                                    "Latin: Fluent Design System · 中文：微软雅黑 / 苹方 / 思源黑体 · 日本語：フォント · 한국어：타이포그래피",
                                )
                                .wrap(true),
                            ),
                    ),
                )
                .child(
                    Surface::card_solid().padding(px(12.0)).child(
                        StackPanel::vertical()
                            .spacing(px(4.0))
                            .child(TextBlock::body_strong("Monospace Font Stack"))
                            .child(TextBlock::caption(mono_chain).wrap(true)),
                    ),
                ),
        );

        // 3. Monospace code specimen via `mono_text_style`.
        let code_bg = resolve_color_role(ColorRole::LayerFillAlt, &base_theme);
        let code_border = resolve_color_role(ColorRole::DividerStrokeDefault, &base_theme);
        let code_fg = resolve_color_role(ColorRole::TextFillPrimary, &base_theme);
        let selected_mono_key = match self.mono_role {
            TypeRole::Caption => "caption",
            TypeRole::BodyStrong => "body-strong",
            _ => "body",
        };
        let specimen_code = "\
use gpui_winui::{TypeRole, foundation::mono_text_style};\n\
\n\
let code_line = mono_text_style(div(), TypeRole::Body, window, cx)\n\
    .child(\"let radius = CornerRadiusRole::Control.radius(); // Some(4.0)\");";

        let mono_example = ControlExample::new(
            "design-typography-mono",
            "Monospace code specimen (mono_text_style)",
        )
        .description(
            "Uses Cascadia Mono with Consolas / SF Mono / Noto Sans Mono fallbacks and respects the active TypeRole and TextScale.",
        )
        .doc_url(DesignTopic::Typography.doc_url())
        .accessibility_id("gallery.design.typography.mono")
        .source_code(specimen_code)
        .related_controls(related_topics(&[
            DesignTopic::Color,
            DesignTopic::Spacing,
            DesignTopic::Accessibility,
        ]))
        .on_related_click(navigate_related(&self.page_ctx))
        .preview(
            div()
                .w_full()
                .p(px(14.0))
                .rounded(control_radius())
                .bg(code_bg)
                .border_1()
                .border_color(code_border)
                .child(
                    mono_text_style(div().w_full(), self.mono_role, window, cx)
                        .text_color(code_fg)
                        .whitespace_normal()
                        .child(specimen_code),
                ),
        )
        .option(TextBlock::caption("Monospace TypeRole:"))
        .option(
            SelectorBar::new("design-typography-mono-role")
                .selected_key(selected_mono_key)
                .accessibility_label("Choose monospace TypeRole")
                .accessibility_id("gallery.design.typography.mono.role")
                .item(
                    SelectorBarItem::new("caption", "Caption")
                        .accessibility_id("gallery.design.typography.mono.role.caption"),
                )
                .item(
                    SelectorBarItem::new("body", "Body")
                        .accessibility_id("gallery.design.typography.mono.role.body"),
                )
                .item(
                    SelectorBarItem::new("body-strong", "Strong")
                        .accessibility_id("gallery.design.typography.mono.role.body-strong"),
                )
                .on_select(cx.listener(|this, key: &SharedString, _, cx| {
                    this.mono_role = match key.as_ref() {
                        "caption" => TypeRole::Caption,
                        "body-strong" => TypeRole::BodyStrong,
                        _ => TypeRole::Body,
                    };
                    cx.notify();
                })),
        );

        StackPanel::vertical()
            .spacing(px(20.0))
            .w_full()
            .child(ramp_example)
            .child(fallback_example)
            .child(mono_example)
    }
}
