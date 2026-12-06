//! Interactive **Materials** Design Guidance page showcasing `Mica`, `MicaAlt`, `DesktopAcrylic`,
//! `InAppAcrylic`, `Smoke`, `LayerOnMicaAlt`, `LayerOnAcrylic`, `CardSolid`, and fallback
//! surfaces across Light, Dark, and High Contrast themes.

use gpui::{
    AnyView, App, AppContext as _, Context, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, RenderOnce, SharedString, StatefulInteractiveElement as _, Styled,
    Window, div, px,
};
use gpui_base::{LogicalStyledExt as _, TestSupportExt as _};
use gpui_winui::{
    ColorRole, Divider, ElevationLevel, MaterialBackdrop, MaterialContext, MaterialFallback,
    SelectorBar, SelectorBarItem, StackPanel, Surface, TextBlock, ThemeMode, ThemeScope,
    ToggleButton, WinUiTheme, WrapPanel, current_winui_theme, resolve_color_role,
};

use crate::{
    catalog::DesignTopic,
    control_example::ControlExample,
    pages::{
        PageContext,
        design::{
            control_radius, format_argb_detail, navigate_related, overlay_radius, related_topics,
        },
    },
};

/// Constructs the interactive **Materials** Design Guidance page view.
pub fn build_page(page_ctx: PageContext, _window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| MaterialsGuidancePage {
        page_ctx,
        context_preset: ContextPreset::ActiveNative,
    })
    .into()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ContextPreset {
    ActiveNative,
    FallbackOnly,
    Inactive,
}

impl ContextPreset {
    const fn key(self) -> &'static str {
        match self {
            Self::ActiveNative => "active-native",
            Self::FallbackOnly => "fallback-only",
            Self::Inactive => "inactive",
        }
    }

    const fn context(self) -> MaterialContext {
        match self {
            Self::ActiveNative => MaterialContext::active_native(),
            Self::FallbackOnly => MaterialContext::fallback_only(),
            Self::Inactive => MaterialContext::inactive(),
        }
    }

    const fn summary(self) -> &'static str {
        match self {
            Self::ActiveNative => "Active window · Transparency On · Native DWM Supported",
            Self::FallbackOnly => "Cross-platform / Unsupported compositor (Solid Mica fallback)",
            Self::Inactive => "Inactive window (Mica, MicaAlt & Acrylic degrade to solid fallback)",
        }
    }
}

fn describe_fallback_lines(fallback: MaterialFallback) -> Vec<String> {
    match fallback {
        MaterialFallback::NativeDwm {
            backdrop,
            fallback_fill,
        } => vec![
            format!("NativeDwm({backdrop:?})"),
            format!("Fallback: {fallback_fill:?}"),
        ],
        MaterialFallback::AcrylicSurface {
            tint,
            fallback_fill,
            opacity,
            ..
        } => vec![
            format!("AcrylicSurface (opacity {:.0}%)", opacity * 100.0),
            format!("Tint: {tint:?}"),
            format!("Fallback: {fallback_fill:?}"),
        ],
        MaterialFallback::Solid { fill, border } => match border {
            Some(b) => vec![format!("Solid: {fill:?}"), format!("Border: {b:?}")],
            None => vec![format!("Solid: {fill:?}")],
        },
        MaterialFallback::SmokeScrim {
            fill,
            high_contrast_border,
        } => match high_contrast_border {
            Some(b) => vec![format!("SmokeScrim: {fill:?}"), format!("HC Border: {b:?}")],
            None => vec![format!("SmokeScrim: {fill:?}")],
        },
    }
}

/// Live showcase preview rendered inside `ControlExample`'s optional per-card [`ThemeScope`]
/// so Mica, MicaAlt, Acrylic, Smoke fills, and hex captions always resolve from the active
/// scoped theme (never stale outer theme colors).
#[derive(IntoElement)]
struct MaterialsShowcasePreview {
    context_preset: ContextPreset,
}

impl RenderOnce for MaterialsShowcasePreview {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let mode = theme.mode();
        let ctx = self.context_preset.context();
        let border = resolve_color_role(ColorRole::CardStrokeDefault, &theme);
        let accent = resolve_color_role(ColorRole::AccentFillDefault, &theme);

        let mica_res = MaterialBackdrop::Mica.resolve(mode, ctx);
        let mica_alt_res = MaterialBackdrop::MicaAlt.resolve(mode, ctx);
        let desktop_acrylic_res = MaterialBackdrop::resolve_desktop_acrylic(mode, ctx);
        let in_app_acrylic_res = MaterialBackdrop::resolve_in_app_acrylic(mode, ctx);
        let smoke_res = MaterialBackdrop::resolve_smoke(mode);

        let mica_tint_hex = format_argb_detail(theme.color(ColorRole::MicaBackgroundFillBase));
        let mica_fallback_hex = format_argb_detail(theme.color(ColorRole::SolidBackgroundFillBase));
        let mica_alt_tint_hex =
            format_argb_detail(theme.color(ColorRole::MicaBackgroundFillBaseAlt));
        let mica_alt_fallback_hex =
            format_argb_detail(theme.color(ColorRole::SolidBackgroundFillBaseAlt));

        let tile_width = px(304.0);

        let specimen_cards = WrapPanel::new()
            .horizontal_spacing(px(12.0))
            .vertical_spacing(px(12.0))
            .child(
                div()
                    .id("design-materials-tile-mica")
                    .test_support()
                    .aria_label(format!(
                        "Mica (Base) · Tint {mica_tint_hex} · Fallback {mica_fallback_hex}"
                    ))
                    .accessibility_id("gallery.design.materials.tile.mica")
                    .w(tile_width)
                    .p(px(14.0))
                    .rounded(overlay_radius())
                    .bg(resolve_color_role(ColorRole::MicaBackgroundFillBase, &theme))
                    .border_1()
                    .border_color(border)
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(TextBlock::body_strong("Mica (Base)"))
                    .child(TextBlock::caption(format!(
                        "Tint: {mica_tint_hex} · Fallback: {mica_fallback_hex}"
                    )))
                    .children(
                        describe_fallback_lines(mica_res)
                            .into_iter()
                            .map(|line| TextBlock::caption(line).wrap(true)),
                    ),
            )
            .child(
                div()
                    .id("design-materials-tile-mica-alt")
                    .test_support()
                    .aria_label(format!(
                        "MicaAlt (Tabbed TitleBar) · Tint {mica_alt_tint_hex} · Fallback {mica_alt_fallback_hex}"
                    ))
                    .accessibility_id("gallery.design.materials.tile.mica-alt")
                    .w(tile_width)
                    .p(px(14.0))
                    .rounded(overlay_radius())
                    .bg(resolve_color_role(
                        ColorRole::MicaBackgroundFillBaseAlt,
                        &theme,
                    ))
                    .border_1()
                    .border_color(border)
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(TextBlock::body_strong("MicaAlt (Tabbed TitleBar)"))
                    .child(TextBlock::caption(format!(
                        "Tint: {mica_alt_tint_hex} · Fallback: {mica_alt_fallback_hex}"
                    )))
                    .children(
                        describe_fallback_lines(mica_alt_res)
                            .into_iter()
                            .map(|line| TextBlock::caption(line).wrap(true)),
                    ),
            )
            .child(
                div()
                    .w(tile_width)
                    .p(px(6.0))
                    .rounded(overlay_radius())
                    .bg(accent)
                    .child(
                        Surface::desktop_acrylic().padding(px(12.0)).child(
                            StackPanel::vertical()
                                .spacing(px(3.0))
                                .child(TextBlock::body_strong("DesktopAcrylic"))
                                .children(
                                    describe_fallback_lines(desktop_acrylic_res)
                                        .into_iter()
                                        .map(|line| TextBlock::caption(line).wrap(true)),
                                ),
                        ),
                    ),
            )
            .child(
                div()
                    .w(tile_width)
                    .p(px(6.0))
                    .rounded(overlay_radius())
                    .bg(accent)
                    .child(
                        Surface::in_app_acrylic().padding(px(12.0)).child(
                            StackPanel::vertical()
                                .spacing(px(3.0))
                                .child(TextBlock::body_strong("InAppAcrylic"))
                                .children(
                                    describe_fallback_lines(in_app_acrylic_res)
                                        .into_iter()
                                        .map(|line| TextBlock::caption(line).wrap(true)),
                                ),
                        ),
                    ),
            )
            .child(
                div()
                    .w(tile_width)
                    .p(px(12.0))
                    .rounded(overlay_radius())
                    .bg(resolve_color_role(ColorRole::SmokeFillDefault, &theme))
                    .border_1()
                    .border_color(border)
                    .child(
                        Surface::card_solid()
                            .elevation(ElevationLevel::Dialog)
                            .padding(px(10.0))
                            .child(
                                StackPanel::vertical()
                                    .spacing(px(3.0))
                                    .child(TextBlock::body_strong("Smoke modal scrim"))
                                    .children(
                                        describe_fallback_lines(smoke_res)
                                            .into_iter()
                                            .map(|line| TextBlock::caption(line).wrap(true)),
                                    ),
                            ),
                    ),
            )
            .child(
                div().w(tile_width).child(
                    Surface::layer_on_mica_alt().padding(px(14.0)).child(
                        StackPanel::vertical()
                            .spacing(px(4.0))
                            .child(TextBlock::body_strong("LayerOnMicaAlt"))
                            .child(
                                TextBlock::caption(
                                    "Primary content region layered over a MicaAlt window chrome (e.g. TabView).",
                                )
                                .wrap(true),
                            ),
                    ),
                ),
            )
            .child(
                div().w(tile_width).child(
                    Surface::layer_on_acrylic().padding(px(14.0)).child(
                        StackPanel::vertical()
                            .spacing(px(4.0))
                            .child(TextBlock::body_strong("LayerOnAcrylic"))
                            .child(
                                TextBlock::caption(
                                    "Structured surface layered over Desktop or In-App Acrylic panes.",
                                )
                                .wrap(true),
                            ),
                    ),
                ),
            )
            .child(
                div().w(tile_width).child(
                    Surface::card_solid().padding(px(14.0)).child(
                        StackPanel::vertical()
                            .spacing(px(4.0))
                            .child(TextBlock::body_strong("CardSolid & Solid Fallbacks"))
                            .child(
                                TextBlock::caption(
                                    "Opaque CardBackgroundFillDefaultSolid avoids translucent overdraw inside dense lists.",
                                )
                                .wrap(true),
                            ),
                    ),
                ),
            );

        StackPanel::vertical()
            .spacing(px(12.0))
            .w_full()
            .child(TextBlock::caption(format!(
                "Simulated MaterialContext: {}",
                self.context_preset.summary()
            )))
            .child(specimen_cards)
    }
}

struct MaterialsGuidancePage {
    page_ctx: PageContext,
    context_preset: ContextPreset,
}

impl MaterialsGuidancePage {
    fn render_mode_comparison_column(
        &self,
        title: &'static str,
        scoped_theme: WinUiTheme,
        cx: &App,
    ) -> impl IntoElement {
        let base_bg = resolve_color_role(ColorRole::SolidBackgroundFillBase, &scoped_theme);
        let mica_tint = resolve_color_role(ColorRole::MicaBackgroundFillBase, &scoped_theme);
        let mica_alt_tint = resolve_color_role(ColorRole::MicaBackgroundFillBaseAlt, &scoped_theme);
        let smoke = resolve_color_role(ColorRole::SmokeFillDefault, &scoped_theme);
        let border = resolve_color_role(ColorRole::SurfaceStrokeDefault, &scoped_theme);
        let accent = resolve_color_role(ColorRole::AccentFillDefault, &scoped_theme);

        ThemeScope::new(
            div()
                .w(px(276.0))
                .p(px(14.0))
                .rounded(overlay_radius())
                .bg(base_bg)
                .border_1()
                .border_color(border)
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(TextBlock::body_strong(title))
                // Mica & MicaAlt tint chips
                .child(
                    div()
                        .flex_row_dir(cx)
                        .gap(px(8.0))
                        .child(
                            div()
                                .flex_1()
                                .p(px(10.0))
                                .rounded(control_radius())
                                .bg(mica_tint)
                                .border_1()
                                .border_color(border)
                                .child(TextBlock::caption("Mica")),
                        )
                        .child(
                            div()
                                .flex_1()
                                .p(px(10.0))
                                .rounded(control_radius())
                                .bg(mica_alt_tint)
                                .border_1()
                                .border_color(border)
                                .child(TextBlock::caption("MicaAlt")),
                        ),
                )
                // Acrylic over accent stripe to make translucency visible
                .child(
                    div()
                        .relative()
                        .w_full()
                        .p(px(6.0))
                        .rounded(overlay_radius())
                        .bg(accent)
                        .child(
                            Surface::desktop_acrylic()
                                .padding(px(10.0))
                                .child(TextBlock::caption("DesktopAcrylic over backdrop")),
                        ),
                )
                .child(
                    Surface::in_app_acrylic()
                        .padding(px(10.0))
                        .child(TextBlock::caption("InAppAcrylic transient surface")),
                )
                .child(
                    Surface::layer_on_mica_alt()
                        .padding(px(10.0))
                        .child(TextBlock::caption("LayerOnMicaAlt content layer")),
                )
                .child(
                    Surface::layer_on_acrylic()
                        .padding(px(10.0))
                        .child(TextBlock::caption("LayerOnAcrylic content layer")),
                )
                .child(
                    Surface::card_solid()
                        .padding(px(10.0))
                        .child(TextBlock::caption("CardSolid opaque surface")),
                )
                // Smoke scrim with elevated mini dialog
                .child(
                    div()
                        .w_full()
                        .p(px(12.0))
                        .rounded(overlay_radius())
                        .bg(smoke)
                        .border_1()
                        .border_color(border)
                        .child(
                            Surface::card_solid()
                                .elevation(ElevationLevel::Dialog)
                                .padding(px(8.0))
                                .child(TextBlock::caption("Smoke modal scrim + Dialog")),
                        ),
                ),
        )
        .theme(scoped_theme)
    }
}

impl Render for MaterialsGuidancePage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let app_state = self.page_ctx.app_state.clone();
        let active_backdrop = app_state.read(cx).backdrop;

        let backdrop_buttons = {
            let mut row = WrapPanel::new()
                .horizontal_spacing(px(6.0))
                .vertical_spacing(px(6.0));
            for (label, backdrop, slug) in [
                ("Mica", MaterialBackdrop::Mica, "mica"),
                ("MicaAlt", MaterialBackdrop::MicaAlt, "mica-alt"),
                ("Acrylic", MaterialBackdrop::Acrylic, "acrylic"),
                ("Solid", MaterialBackdrop::Solid, "solid"),
            ] {
                let state = app_state.clone();
                let btn =
                    ToggleButton::new(SharedString::from(format!("materials-backdrop-{slug}")))
                        .label(label)
                        .checked(active_backdrop == backdrop)
                        .accessibility_label(format!("Apply {label} window backdrop"))
                        .accessibility_id(format!("gallery.design.materials.backdrop.{slug}"))
                        .on_change(move |_, _, _, cx| {
                            state.update(cx, |s, cx| {
                                s.set_backdrop(backdrop);
                                s.apply(cx);
                                cx.notify();
                            });
                        });
                row = row.child(btn);
            }
            row
        };

        let showcase_example = ControlExample::new(
            "design-materials-showcase",
            "Fluent Materials, Layers & Fallback Precedence",
        )
        .theme_toggle(true)
        .description(
            "WinUI 3 materials degrade gracefully from native DWM Mica/MicaAlt and translucent Acrylic down to official solid tokens whenever a window is inactive, High Contrast is enabled, or native backdrops are unavailable.",
        )
        .doc_url(DesignTopic::Materials.doc_url())
        .accessibility_id("gallery.design.materials.showcase")
        .source_code(
            "use gpui_winui::{MaterialBackdrop, MaterialContext, Surface, ThemeMode};\n\n\
             let directive = MaterialBackdrop::Mica.resolve(\n\
                 ThemeMode::Dark,\n\
                 MaterialContext::active_native(),\n\
             );\n\
             let card = Surface::layer_on_mica_alt().padding(px(16.0));",
        )
        .preview(MaterialsShowcasePreview {
            context_preset: self.context_preset,
        })
        .option(TextBlock::caption("Simulated MaterialContext:"))
        .option(
            SelectorBar::new("design-materials-context")
                .selected_key(self.context_preset.key())
                .accessibility_label("Choose simulated MaterialContext")
                .accessibility_id("gallery.design.materials.context")
                .item(
                    SelectorBarItem::new("active-native", "Native")
                        .accessibility_id("gallery.design.materials.context.active-native"),
                )
                .item(
                    SelectorBarItem::new("fallback-only", "Fallback")
                        .accessibility_id("gallery.design.materials.context.fallback-only"),
                )
                .item(
                    SelectorBarItem::new("inactive", "Inactive")
                        .accessibility_id("gallery.design.materials.context.inactive"),
                )
                .on_select(cx.listener(|this, key: &SharedString, _, cx| {
                    this.context_preset = match key.as_ref() {
                        "fallback-only" => ContextPreset::FallbackOnly,
                        "inactive" => ContextPreset::Inactive,
                        _ => ContextPreset::ActiveNative,
                    };
                    cx.notify();
                })),
        )
        .option(Divider::horizontal())
        .option(TextBlock::caption("Live Gallery window backdrop:"))
        .option(backdrop_buttons);

        // 2. Live Light / Dark / High Contrast comparison via ThemeScope.
        let accent_palette = app_state.read(cx).accent;
        let comparison_example = ControlExample::new(
            "design-materials-themes",
            "Live Light, Dark & High Contrast material comparison",
        )
        .description(
            "High Contrast collapses all translucent Acrylic and Mica backdrops into opaque SystemColorWindow surfaces framed with explicit SurfaceStroke borders.",
        )
        .doc_url(DesignTopic::Materials.doc_url())
        .theme_toggle(false)
        .accessibility_id("gallery.design.materials.themes")
        .source_code(
            "use gpui_winui::{Surface, ThemeScope, WinUiTheme};\n\n\
             ThemeScope::new(Surface::desktop_acrylic().padding(px(12.0)))\n\
                 .theme(WinUiTheme::high_contrast())",
        )
        .related_controls(related_topics(&[
            DesignTopic::Color,
            DesignTopic::Elevation,
            DesignTopic::Accessibility,
        ]))
        .on_related_click(navigate_related(&self.page_ctx))
        .preview(
            WrapPanel::new()
                .horizontal_spacing(px(12.0))
                .vertical_spacing(px(12.0))
                .child(self.render_mode_comparison_column(
                    "Light",
                    WinUiTheme::with_accent(ThemeMode::Light, accent_palette),
                    cx,
                ))
                .child(self.render_mode_comparison_column(
                    "Dark",
                    WinUiTheme::with_accent(ThemeMode::Dark, accent_palette),
                    cx,
                ))
                .child(self.render_mode_comparison_column(
                    "High Contrast",
                    WinUiTheme::high_contrast(),
                    cx,
                )),
        );

        StackPanel::vertical()
            .spacing(px(20.0))
            .w_full()
            .child(showcase_example)
            .child(comparison_example)
    }
}
