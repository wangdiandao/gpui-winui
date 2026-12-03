//! Interactive **Elevation** Design Guidance page showcasing all 6 [`ElevationLevel`] Z-depth
//! tiers (`Layer` 1 .. `Dialog` 128) plus directional [`ElevationBorder`] (`Control`,
//! `AccentControl`, `TextControl`, `TextControlFocused`, `Circle`) across Light, Dark, and High Contrast.

use gpui::{
    AnyView, App, AppContext as _, Context, Corners, IntoElement, ParentElement as _, Render,
    RenderOnce, Styled, Window, canvas, div, px,
};
use gpui_base::LogicalStyledExt as _;
use gpui_winui::{
    ColorRole, CornerRadiusRole, ElevationBorder, ElevationBorderRole, ElevationLevel,
    MaterialSurface, StackPanel, Surface, TextBlock, ThemeMode, ThemeScope, ToggleSwitch,
    WinUiTheme, WrapPanel, current_winui_theme, resolve_color_role,
};

use crate::{
    catalog::DesignTopic,
    control_example::ControlExample,
    pages::{
        PageContext,
        design::{control_radius, navigate_related, overlay_radius, related_topics},
    },
};

/// Constructs the interactive **Elevation** Design Guidance page view.
pub fn build_page(page_ctx: PageContext, _window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ElevationGuidancePage {
        page_ctx,
        flattened: false,
    })
    .into()
}

fn level_meta(level: ElevationLevel) -> (&'static str, &'static str) {
    match level {
        ElevationLevel::Layer => ("Layer", "Base content layers & pressed controls"),
        ElevationLevel::Control => ("Control", "Resting & hovered buttons, inputs, checkboxes"),
        ElevationLevel::Card => ("Card", "Elevated Card, SettingsCard, Expander"),
        ElevationLevel::Tooltip => ("Tooltip", "Transient ToolTip & micro-popups"),
        ElevationLevel::Flyout => ("Flyout", "Flyout, MenuFlyout, ComboBox, TeachingTip"),
        ElevationLevel::Dialog => ("Dialog", "ContentDialog & modal overlay surfaces"),
    }
}

fn border_role_label(role: ElevationBorderRole) -> (&'static str, &'static str) {
    match role {
        ElevationBorderRole::Control => ("Control", "Standard resting/hover button stroke"),
        ElevationBorderRole::AccentControl => ("Accent", "Accent button top-lit stroke"),
        ElevationBorderRole::TextControl => ("Text (Rest)", "TextBox resting bottom-accented edge"),
        ElevationBorderRole::TextControlFocused => {
            ("Text (Focused)", "TextBox 2 epx bottom Accent bar")
        }
        ElevationBorderRole::Circle => ("Circle", "RadioButton & Slider circular gradient ring"),
    }
}

/// Paints a live directional WinUI 3 [`ElevationBorder`] inside the enclosing [`ThemeScope`].
#[derive(IntoElement)]
struct ElevationBorderSpecimen {
    role: ElevationBorderRole,
    flattened: bool,
}

impl RenderOnce for ElevationBorderSpecimen {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let border = ElevationBorder::resolve(self.role, &theme, self.flattened);
        let (title, _) = border_role_label(self.role);
        let is_circle = self.role == ElevationBorderRole::Circle;
        let (fill, fg) = match self.role {
            ElevationBorderRole::AccentControl => (
                resolve_color_role(ColorRole::AccentFillDefault, &theme),
                resolve_color_role(ColorRole::TextOnAccentFillPrimary, &theme),
            ),
            ElevationBorderRole::TextControlFocused => (
                resolve_color_role(ColorRole::ControlFillInputActive, &theme),
                resolve_color_role(ColorRole::TextFillPrimary, &theme),
            ),
            _ => (
                resolve_color_role(ColorRole::ControlFillDefault, &theme),
                resolve_color_role(ColorRole::TextFillPrimary, &theme),
            ),
        };
        let radius = if is_circle {
            px(18.0)
        } else {
            MaterialSurface::corner_radius_pixels(CornerRadiusRole::Control)
        };
        let corners = Corners::all(radius);

        let shape_box = div()
            .relative()
            .w(if is_circle { px(36.0) } else { px(136.0) })
            .h(px(36.0))
            .rounded(radius)
            .bg(fill)
            .flex()
            .items_center()
            .justify_center()
            .child(TextBlock::caption(if is_circle { "●" } else { title }).color_hsla(fg))
            .child(
                canvas(
                    |bounds, _, _| bounds,
                    move |bounds, _, window, _| {
                        border.paint(bounds, corners, window);
                    },
                )
                .absolute()
                .inset_0()
                .size_full(),
            );

        div()
            .w_full()
            .flex_row_dir(cx)
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .child(shape_box)
            .child(div().flex_1().min_w_0().child(TextBlock::caption(format!(
                "{:.0}/{:.0} epx · {}",
                f32::from(border.stroke_width),
                f32::from(border.bottom_stroke_width),
                if border.flattened {
                    "Flat"
                } else if border.top_highlight {
                    "Top-lit"
                } else {
                    "Bottom-shaded"
                }
            ))))
    }
}

struct ElevationGuidancePage {
    page_ctx: PageContext,
    flattened: bool,
}

impl ElevationGuidancePage {
    fn render_border_mode_column(
        &self,
        title: &'static str,
        scoped_theme: WinUiTheme,
    ) -> impl IntoElement {
        let base_bg = resolve_color_role(ColorRole::SolidBackgroundFillBase, &scoped_theme);
        let frame_border = resolve_color_role(ColorRole::CardStrokeDefault, &scoped_theme);

        let mut rows = StackPanel::vertical()
            .spacing(px(10.0))
            .w_full()
            .child(TextBlock::body_strong(title));

        for role in ElevationBorderRole::ALL {
            rows = rows.child(ElevationBorderSpecimen {
                role,
                flattened: self.flattened,
            });
        }

        ThemeScope::new(
            div()
                .w(px(272.0))
                .p(px(14.0))
                .rounded(overlay_radius())
                .bg(base_bg)
                .border_1()
                .border_color(frame_border)
                .child(rows),
        )
        .theme(scoped_theme)
    }
}

impl Render for ElevationGuidancePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let mode = theme.mode();
        let accent = self.page_ctx.app_state.read(cx).accent;

        // 1. All 6 ElevationLevel Z-depth tiers.
        let tier_cards = ElevationLevel::ALL.into_iter().map(|level| {
            let (name, usage) = level_meta(level);
            let depth = level.depth();
            let [key, ambient] = level.shadows(mode);
            let shadow_summary = if !key.is_visible() && !ambient.is_visible() {
                "No shadow (explicit 1 epx stroke)".to_owned()
            } else {
                format!(
                    "Key y={:.0} blur={:.0} · Ambient blur={:.0}",
                    key.offset_y, key.blur_radius, ambient.blur_radius
                )
            };

            Surface::layer().padding(px(14.0)).child(
                Surface::card_solid()
                    .elevation(level)
                    .padding(px(14.0))
                    .child(
                        div()
                            .w(px(214.0))
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .flex_row_dir(cx)
                                    .items_center()
                                    .justify_between()
                                    .child(TextBlock::body_strong(format!(
                                        "ElevationLevel::{name}"
                                    )))
                                    .child(
                                        div()
                                            .px(px(6.0))
                                            .py(px(2.0))
                                            .rounded(control_radius())
                                            .bg(resolve_color_role(
                                                ColorRole::SubtleFillSecondary,
                                                &theme,
                                            ))
                                            .child(TextBlock::caption(format!("Z = {depth:.0}"))),
                                    ),
                            )
                            .child(TextBlock::caption(usage).wrap(true))
                            .child(TextBlock::caption(shadow_summary)),
                    ),
            )
        });

        let tiers_example = ControlExample::new(
            "design-elevation-tiers",
            "All 6 ElevationLevel Z-depth tiers (Layer 1 .. Dialog 128)",
        )
        .description(
            "WinUI 3 pairs calibrated two-layer (key + ambient) shadows with a crisp 1 epx perimeter hairline stroke, suppressing shadows in High Contrast mode.",
        )
        .doc_url(DesignTopic::Elevation.doc_url())
        .accessibility_id("gallery.design.elevation.tiers")
        .source_code(
            "use gpui_winui::{ElevationLevel, Surface};\n\n\
             Surface::card_solid()\n\
                 .elevation(ElevationLevel::Flyout) // Z = 32\n\
                 .padding(px(16.0))",
        )
        .preview(
            WrapPanel::new()
                .horizontal_spacing(px(14.0))
                .vertical_spacing(px(14.0))
                .children(tier_cards),
        );

        // 2. Directional ElevationBorder comparison across Light / Dark / High Contrast.
        let this_flat = cx.entity().clone();
        let borders_example = ControlExample::new(
            "design-elevation-borders",
            "Directional ElevationBorder across Light, Dark & High Contrast",
        )
        .description(
            "Simulates top-down Fluent lighting with a 180° vertical linear gradient stroke (bottom shadow in Light, top highlight in Dark, uniform opaque stroke in High Contrast or when flattened).",
        )
        .doc_url(DesignTopic::Elevation.doc_url())
        .theme_toggle(false)
        .accessibility_id("gallery.design.elevation.borders")
        .source_code(
            "use gpui_winui::{ElevationBorder, ElevationBorderRole};\n\n\
             let border = ElevationBorder::resolve(ElevationBorderRole::Control, &theme, flattened);\n\
             border.paint(bounds, corners, window);",
        )
        .related_controls(related_topics(&[
            DesignTopic::Materials,
            DesignTopic::Geometry,
            DesignTopic::Color,
        ]))
        .on_related_click(navigate_related(&self.page_ctx))
        .preview(
            WrapPanel::new()
                .horizontal_spacing(px(12.0))
                .vertical_spacing(px(12.0))
                .child(self.render_border_mode_column(
                    "Light",
                    WinUiTheme::with_accent(ThemeMode::Light, accent),
                ))
                .child(self.render_border_mode_column(
                    "Dark",
                    WinUiTheme::with_accent(ThemeMode::Dark, accent),
                ))
                .child(self.render_border_mode_column(
                    "High Contrast",
                    WinUiTheme::high_contrast(),
                )),
        )
        .option(
            ToggleSwitch::new("design-elevation-flattened")
                .header("Border state")
                .checked(self.flattened)
                .on_content("Flattened (Pressed)")
                .off_content("Directional (Rest)")
                .accessibility_label("Toggle flattened elevation border preview")
                .accessibility_id("gallery.design.elevation.flattened")
                .on_change(move |flat, _, _, cx| {
                    this_flat.update(cx, |this, cx| {
                        this.flattened = flat;
                        cx.notify();
                    });
                }),
        )
        .option(
            TextBlock::caption(
                "All 5 roles shown: Control, AccentControl, TextControl, TextControlFocused (2 epx bottom accent bar), and Circle.",
            )
            .wrap(true),
        );

        StackPanel::vertical()
            .spacing(px(20.0))
            .w_full()
            .child(tiers_example)
            .child(borders_example)
    }
}
