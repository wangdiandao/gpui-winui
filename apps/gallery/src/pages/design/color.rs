//! Interactive **Color** Design Guidance page covering all 104 semantic [`ColorRole`] tokens
//! across Light, Dark, and High Contrast themes plus the live 7-step [`AccentPalette`] ramp.

use gpui::{
    AnyView, App, AppContext as _, ClipboardItem, Context, Entity, IntoElement, ParentElement as _,
    Render, SharedString, Styled, Subscription, Window, div, px,
};
use gpui_base::LogicalStyledExt as _;
use gpui_winui::{
    AccentPalette, Argb, Button, ColorRole, ColorScheme, Divider, Icon, IconName, StackPanel,
    Surface, TextBlock, TextBox, TextBoxEvent, TextBoxState, ThemeMode, ToggleButton, WrapPanel,
    argb_to_hsla, current_winui_theme, resolve_color_role,
};

use crate::{
    catalog::DesignTopic,
    control_example::ControlExample,
    pages::{
        AccentPreset, PageContext,
        design::{
            control_radius, format_argb_detail, format_argb_hex, navigate_related, related_topics,
        },
    },
};

/// Logical WinUI 3 semantic color token group displayed in the Color browser.
#[derive(Clone, Copy, Debug)]
pub struct ColorGroup {
    /// Stable kebab-case identifier used for filter buttons and accessibility IDs.
    pub id: &'static str,
    /// Human-readable group title.
    pub title: &'static str,
    /// Short WinUI 3 usage guidance for this group.
    pub description: &'static str,
    /// Ordered [`ColorRole`] entries belonging to this group.
    pub roles: &'static [ColorRole],
}

/// Complete partition of all 104 WinUI 3 [`ColorRole`] semantic tokens across 12 groups.
pub const COLOR_GROUPS: &[ColorGroup] = &[
    ColorGroup {
        id: "text",
        title: "Text",
        description: "Primary, secondary, tertiary, disabled, and inverse ink roles.",
        roles: &[
            ColorRole::TextFillPrimary,
            ColorRole::TextFillSecondary,
            ColorRole::TextFillTertiary,
            ColorRole::TextFillDisabled,
            ColorRole::TextFillInverse,
        ],
    },
    ColorGroup {
        id: "accent-text",
        title: "Accent Text",
        description: "WCAG-AA accent ink roles for hyperlinks and highlighted text.",
        roles: &[
            ColorRole::AccentTextFillPrimary,
            ColorRole::AccentTextFillSecondary,
            ColorRole::AccentTextFillTertiary,
            ColorRole::AccentTextFillDisabled,
        ],
    },
    ColorGroup {
        id: "text-on-accent",
        title: "Text On Accent",
        description: "High-contrast foreground ink rendered on top of AccentFill surfaces.",
        roles: &[
            ColorRole::TextOnAccentFillPrimary,
            ColorRole::TextOnAccentFillSecondary,
            ColorRole::TextOnAccentFillDisabled,
            ColorRole::TextOnAccentFillSelectedText,
        ],
    },
    ColorGroup {
        id: "control-fill",
        title: "Control Fill",
        description: "Resting, hover, pressed, input-active, disabled, and on-image control fills.",
        roles: &[
            ColorRole::ControlFillDefault,
            ColorRole::ControlFillSecondary,
            ColorRole::ControlFillTertiary,
            ColorRole::ControlFillQuarternary,
            ColorRole::ControlSolidFillDefault,
            ColorRole::ControlFillInputActive,
            ColorRole::ControlFillDisabled,
            ColorRole::ControlFillTransparent,
            ColorRole::ControlOnImageFillDefault,
            ColorRole::ControlOnImageFillSecondary,
            ColorRole::ControlOnImageFillTertiary,
            ColorRole::ControlOnImageFillDisabled,
        ],
    },
    ColorGroup {
        id: "subtle-fill",
        title: "Subtle Fill",
        description: "Borderless resting transparent fills used by list items, nav items, and subtle buttons.",
        roles: &[
            ColorRole::SubtleFillTransparent,
            ColorRole::SubtleFillSecondary,
            ColorRole::SubtleFillTertiary,
            ColorRole::SubtleFillDisabled,
        ],
    },
    ColorGroup {
        id: "control-alt",
        title: "Control Alt",
        description: "Unchecked toggle/checkbox/radio track and container alternate fills.",
        roles: &[
            ColorRole::ControlAltFillTransparent,
            ColorRole::ControlAltFillSecondary,
            ColorRole::ControlAltFillTertiary,
            ColorRole::ControlAltFillQuarternary,
            ColorRole::ControlAltFillDisabled,
        ],
    },
    ColorGroup {
        id: "control-strong",
        title: "Control Strong",
        description: "High-emphasis non-accent control fills such as scrollbars and slider rails.",
        roles: &[
            ColorRole::ControlStrongFillDefault,
            ColorRole::ControlStrongFillDisabled,
        ],
    },
    ColorGroup {
        id: "accent-fill",
        title: "Accent Fill",
        description: "Primary action buttons, checked states, selection pills, and selected text backgrounds.",
        roles: &[
            ColorRole::AccentFillDefault,
            ColorRole::AccentFillSecondary,
            ColorRole::AccentFillTertiary,
            ColorRole::AccentFillDisabled,
            ColorRole::AccentFillSelectedTextBackground,
        ],
    },
    ColorGroup {
        id: "background-layer",
        title: "Background, Layer & Card",
        description: "Solid base canvases, layered content surfaces, and translucent/solid cards.",
        roles: &[
            ColorRole::SolidBackgroundFillBase,
            ColorRole::SolidBackgroundFillBaseAlt,
            ColorRole::SolidBackgroundFillSecondary,
            ColorRole::SolidBackgroundFillTertiary,
            ColorRole::SolidBackgroundFillQuarternary,
            ColorRole::SolidBackgroundFillQuinary,
            ColorRole::SolidBackgroundFillSenary,
            ColorRole::LayerFillDefault,
            ColorRole::LayerFillAlt,
            ColorRole::LayerOnAcrylicFillDefault,
            ColorRole::LayerOnThinAcrylicFillDefault,
            ColorRole::LayerOnAccentAcrylicFillDefault,
            ColorRole::LayerOnMicaBaseAltFillDefault,
            ColorRole::LayerOnMicaBaseAltFillSecondary,
            ColorRole::LayerOnMicaBaseAltFillTertiary,
            ColorRole::LayerOnMicaBaseAltFillTransparent,
            ColorRole::CardBackgroundFillDefault,
            ColorRole::CardBackgroundFillDefaultSolid,
            ColorRole::CardBackgroundFillSecondary,
            ColorRole::CardBackgroundFillTertiary,
            ColorRole::CardBackgroundFillOnThinAcrylicDefault,
            ColorRole::CardBackgroundFillOnThinAcrylicSecondary,
        ],
    },
    ColorGroup {
        id: "materials-smoke",
        title: "Acrylic, Mica & Smoke",
        description: "Translucent Desktop/In-App Acrylic tints, fallbacks, Mica tints, and modal Smoke scrim.",
        roles: &[
            ColorRole::AcrylicBackgroundFillBase,
            ColorRole::AcrylicBackgroundFillDefault,
            ColorRole::AcrylicBackgroundFillBaseFallback,
            ColorRole::AcrylicBackgroundFillDefaultFallback,
            ColorRole::AcrylicInAppFillBase,
            ColorRole::AcrylicInAppFillDefault,
            ColorRole::AcrylicInAppFillBaseFallback,
            ColorRole::AcrylicInAppFillDefaultFallback,
            ColorRole::MicaBackgroundFillBase,
            ColorRole::MicaBackgroundFillBaseAlt,
            ColorRole::SmokeFillDefault,
        ],
    },
    ColorGroup {
        id: "strokes",
        title: "Strokes & Focus",
        description: "Control elevation borders, surface/card strokes, dividers, and two-layer focus rings.",
        roles: &[
            ColorRole::ControlStrokeDefault,
            ColorRole::ControlStrokeSecondary,
            ColorRole::ControlStrokeOnAccentDefault,
            ColorRole::ControlStrokeOnAccentSecondary,
            ColorRole::ControlStrokeOnAccentTertiary,
            ColorRole::ControlStrokeOnAccentDisabled,
            ColorRole::ControlStrokeForStrongFillWhenOnImage,
            ColorRole::ControlStrongStrokeDefault,
            ColorRole::ControlStrongStrokeDisabled,
            ColorRole::SurfaceStrokeDefault,
            ColorRole::SurfaceStrokeFlyout,
            ColorRole::SurfaceStrokeInverse,
            ColorRole::CardStrokeDefault,
            ColorRole::CardStrokeDefaultSolid,
            ColorRole::DividerStrokeDefault,
            ColorRole::FocusStrokeOuter,
            ColorRole::FocusStrokeInner,
        ],
    },
    ColorGroup {
        id: "system-status",
        title: "System Status",
        description: "Semantic Attention, Success, Caution, Critical, and Neutral status fills and banners.",
        roles: &[
            ColorRole::SystemFillAttention,
            ColorRole::SystemFillAttentionBackground,
            ColorRole::SystemFillSolidAttentionBackground,
            ColorRole::SystemFillSuccess,
            ColorRole::SystemFillSuccessBackground,
            ColorRole::SystemFillCaution,
            ColorRole::SystemFillCautionBackground,
            ColorRole::SystemFillCritical,
            ColorRole::SystemFillCriticalBackground,
            ColorRole::SystemFillNeutral,
            ColorRole::SystemFillNeutralBackground,
            ColorRole::SystemFillSolidNeutral,
            ColorRole::SystemFillSolidNeutralBackground,
        ],
    },
];

/// Constructs the interactive **Color** Design Guidance page view.
pub fn build_page(page_ctx: PageContext, window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| ColorGuidancePage::new(page_ctx, window, cx))
        .into()
}

struct TokenSwatchContext<'a> {
    light: &'a ColorScheme,
    dark: &'a ColorScheme,
    hc: &'a ColorScheme,
    active_mode: ThemeMode,
    border_hsla: gpui::Hsla,
}

struct ColorGuidancePage {
    page_ctx: PageContext,
    selected_group: Option<&'static str>,
    filter_state: Entity<TextBoxState>,
    copied_key: Option<SharedString>,
    _subscriptions: Vec<Subscription>,
}

impl ColorGuidancePage {
    fn new(page_ctx: PageContext, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let filter_state = cx.new(|cx| {
            TextBoxState::new(window, cx)
                .placeholder("Filter 104 color roles (e.g. accent, stroke, mica)...")
        });
        let sub = cx.subscribe(&filter_state, |_, _, event: &TextBoxEvent, cx| {
            if matches!(event, TextBoxEvent::Change) {
                cx.notify();
            }
        });
        Self {
            page_ctx,
            selected_group: Some("text"),
            filter_state,
            copied_key: None,
            _subscriptions: vec![sub],
        }
    }

    fn render_accent_ramp(
        &self,
        accent: AccentPalette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let steps: [(&str, &str, Argb, &str); 7] = [
            (
                "Light 3",
                "SystemAccentColorLight3",
                accent.light3,
                "Dark accent text",
            ),
            (
                "Light 2",
                "SystemAccentColorLight2",
                accent.light2,
                "Dark primary fill",
            ),
            (
                "Light 1",
                "SystemAccentColorLight1",
                accent.light1,
                "Dark hover/tint",
            ),
            (
                "Base",
                "SystemAccentColor",
                accent.base,
                "Seed / selected text",
            ),
            (
                "Dark 1",
                "SystemAccentColorDark1",
                accent.dark1,
                "Light primary fill",
            ),
            (
                "Dark 2",
                "SystemAccentColorDark2",
                accent.dark2,
                "Light accent text",
            ),
            (
                "Dark 3",
                "SystemAccentColorDark3",
                accent.dark3,
                "Light pressed text",
            ),
        ];

        let cards = steps.into_iter().map(|(label, token_name, color, usage)| {
            let hex = format_argb_hex(color);
            let on_white = color.contrast_ratio(Argb::WHITE);
            let on_black = color.contrast_ratio(Argb::BLACK);
            let fg_on_swatch = if on_white >= on_black {
                argb_to_hsla(Argb::WHITE)
            } else {
                argb_to_hsla(Argb::BLACK)
            };
            let copy_key = SharedString::from(format!("accent-{token_name}"));
            let is_copied = self.copied_key.as_ref() == Some(&copy_key);
            let hex_for_copy = hex.clone();
            let slug = label.to_ascii_lowercase().replace(' ', "-");

            Surface::card_solid().padding(px(10.0)).child(
                div()
                    .w(px(156.0))
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .w_full()
                            .h(px(44.0))
                            .rounded(control_radius())
                            .bg(argb_to_hsla(color))
                            .px(px(8.0))
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_color(fg_on_swatch)
                                    .child(TextBlock::body_strong(label).color_hsla(fg_on_swatch)),
                            )
                            .child(TextBlock::caption(hex.clone()).color_hsla(fg_on_swatch)),
                    )
                    .child(TextBlock::caption(usage))
                    .child(TextBlock::caption(format!(
                        "vs W {on_white:.1}:1 · vs B {on_black:.1}:1"
                    )))
                    .child(
                        Button::new(SharedString::from(format!("copy-accent-{slug}")))
                            .subtle()
                            .leading_icon(if is_copied {
                                IconName::Checkmark
                            } else {
                                IconName::Copy
                            })
                            .label(if is_copied { "Copied" } else { "Copy hex" })
                            .accessibility_label(format!("Copy {label} hex {hex}"))
                            .accessibility_id(format!("gallery.design.color.accent.copy.{slug}"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(
                                    hex_for_copy.clone(),
                                ));
                                this.copied_key = Some(copy_key.clone());
                                cx.notify();
                            })),
                    ),
            )
        });

        WrapPanel::new()
            .horizontal_spacing(px(10.0))
            .vertical_spacing(px(10.0))
            .children(cards)
    }

    fn render_token_row(
        &self,
        role: ColorRole,
        swatch_ctx: &TokenSwatchContext<'_>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let variant_name = format!("{role:?}");
        let token_name = role.name();
        let copy_key = SharedString::from(token_name);
        let is_copied = self.copied_key.as_ref() == Some(&copy_key);

        let swatch_chip = |mode_label: &'static str, mode: ThemeMode, scheme: &ColorScheme| {
            let color = scheme.color(role);
            let canvas_bg = argb_to_hsla(scheme.color(ColorRole::SolidBackgroundFillBase));
            let is_active = mode == swatch_ctx.active_mode;
            div()
                .flex_row_dir(cx)
                .items_center()
                .gap(px(6.0))
                .px(px(8.0))
                .py(px(4.0))
                .rounded(control_radius())
                .border_1()
                .border_color(if is_active {
                    argb_to_hsla(scheme.color(ColorRole::AccentFillDefault))
                } else {
                    swatch_ctx.border_hsla
                })
                .child(
                    div()
                        .size(px(18.0))
                        .rounded(control_radius())
                        .bg(canvas_bg)
                        .border_1()
                        .border_color(swatch_ctx.border_hsla)
                        .overflow_hidden()
                        .child(div().size_full().bg(argb_to_hsla(color))),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(TextBlock::caption(mode_label))
                        .child(TextBlock::caption(format_argb_detail(color))),
                )
        };

        Surface::card_solid().padding(px(10.0)).child(
            div()
                .w_full()
                .flex_row_dir(cx)
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .child(
                    div()
                        .min_w(px(220.0))
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(TextBlock::body_strong(variant_name.clone()))
                        .child(TextBlock::caption(token_name)),
                )
                .child(
                    WrapPanel::new()
                        .horizontal_spacing(px(6.0))
                        .vertical_spacing(px(6.0))
                        .child(swatch_chip("Light", ThemeMode::Light, swatch_ctx.light))
                        .child(swatch_chip("Dark", ThemeMode::Dark, swatch_ctx.dark))
                        .child(swatch_chip("HC", ThemeMode::HighContrast, swatch_ctx.hc)),
                )
                .child(
                    Button::new(SharedString::from(format!("copy-role-{token_name}")))
                        .subtle()
                        .leading_icon(if is_copied {
                            IconName::Checkmark
                        } else {
                            IconName::Copy
                        })
                        .label(if is_copied { "Copied" } else { "Copy token" })
                        .accessibility_label(format!("Copy token name {token_name}"))
                        .accessibility_id(format!("gallery.design.color.copy.{variant_name}"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(token_name.to_owned()));
                            this.copied_key = Some(copy_key.clone());
                            cx.notify();
                        })),
                ),
        )
    }
}

impl Render for ColorGuidancePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let active_mode = theme.mode();
        let app_state = self.page_ctx.app_state.clone();
        let state_snapshot = app_state.read(cx).clone();
        let accent = state_snapshot.accent;

        let light_scheme = ColorScheme::with_accent(ThemeMode::Light, accent);
        let dark_scheme = ColorScheme::with_accent(ThemeMode::Dark, accent);
        let hc_scheme = ColorScheme::high_contrast();
        let border_hsla = resolve_color_role(ColorRole::ControlStrokeDefault, &theme);

        // Accent preset options for the live 7-step ramp.
        let accent_preset_buttons = {
            let mut row = WrapPanel::new()
                .horizontal_spacing(px(6.0))
                .vertical_spacing(px(6.0));
            for &(preset, label) in AccentPreset::PRESETS {
                let entity = app_state.clone();
                let slug = label.to_ascii_lowercase();
                let btn =
                    ToggleButton::new(SharedString::from(format!("color-accent-preset-{slug}")))
                        .label(label)
                        .checked(state_snapshot.accent_preset == preset)
                        .accessibility_label(format!("Select {label} accent preset"))
                        .accessibility_id(format!("gallery.design.color.preset.{slug}"))
                        .on_change(move |_, _, _, cx| {
                            entity.update(cx, |s, cx| {
                                s.set_accent_preset(preset);
                                s.apply(cx);
                                cx.notify();
                            });
                        });
                row = row.child(btn);
            }
            row
        };

        let accent_example = ControlExample::new(
            "design-color-accent-ramp",
            "Live 7-step AccentPalette ramp",
        )
        .description(
            "WinUI 3 derives 3 lighter tints and 3 darker shades from the active accent seed while enforcing WCAG AA (>= 4.5:1) contrast for primary fills and accent text.",
        )
        .doc_url(DesignTopic::Color.doc_url())
        .accessibility_id("gallery.design.color.accent-ramp")
        .source_code(
            "use gpui_winui::{AccentPalette, Argb, ThemeMode, WinUiTheme};\n\n\
             let palette = AccentPalette::from_seed(Argb::from_rgb(0x00, 0x78, 0xD4));\n\
             let theme = WinUiTheme::with_accent(ThemeMode::Dark, palette);",
        )
        .preview(self.render_accent_ramp(accent, cx))
        .option(TextBlock::caption("Switch live Gallery accent seed:"))
        .option(accent_preset_buttons);

        // Semantic token browser filters.
        let query = self
            .filter_state
            .read(cx)
            .value()
            .trim()
            .to_ascii_lowercase();
        let this_all = cx.entity().clone();
        let mut group_chips = WrapPanel::new()
            .horizontal_spacing(px(6.0))
            .vertical_spacing(px(6.0))
            .child(
                ToggleButton::new("color-group-all")
                    .label(format!("All ({})", ColorRole::ALL.len()))
                    .checked(self.selected_group.is_none())
                    .accessibility_label("Show all 104 color roles")
                    .accessibility_id("gallery.design.color.group.all")
                    .on_change(move |_, _, _, cx| {
                        this_all.update(cx, |this, cx| {
                            this.selected_group = None;
                            cx.notify();
                        });
                    }),
            );

        for group in COLOR_GROUPS {
            let group_id = group.id;
            let checked = self.selected_group == Some(group_id);
            let this_group = cx.entity().clone();
            group_chips = group_chips.child(
                ToggleButton::new(SharedString::from(format!("color-group-{group_id}")))
                    .label(format!("{} ({})", group.title, group.roles.len()))
                    .checked(checked)
                    .accessibility_label(format!("Filter color roles to {}", group.title))
                    .accessibility_id(format!("gallery.design.color.group.{group_id}"))
                    .on_change(move |_, _, _, cx| {
                        this_group.update(cx, |this, cx| {
                            this.selected_group = Some(group_id);
                            cx.notify();
                        });
                    }),
            );
        }

        let mut token_sections = StackPanel::vertical().spacing(px(14.0)).w_full();
        let mut total_matches = 0usize;

        for group in COLOR_GROUPS {
            if query.is_empty()
                && let Some(selected) = self.selected_group
                && selected != group.id
            {
                continue;
            }

            let matching_roles: Vec<ColorRole> = group
                .roles
                .iter()
                .copied()
                .filter(|role| {
                    if query.is_empty() {
                        return true;
                    }
                    let variant_lower = format!("{role:?}").to_ascii_lowercase();
                    role.name().contains(&query)
                        || variant_lower.contains(&query)
                        || group.title.to_ascii_lowercase().contains(&query)
                })
                .collect();

            if matching_roles.is_empty() {
                continue;
            }
            total_matches += matching_roles.len();

            let swatch_ctx = TokenSwatchContext {
                light: &light_scheme,
                dark: &dark_scheme,
                hc: &hc_scheme,
                active_mode,
                border_hsla,
            };
            let mut rows = StackPanel::vertical().spacing(px(6.0)).w_full();
            for role in matching_roles {
                rows = rows.child(self.render_token_row(role, &swatch_ctx, cx));
            }

            token_sections = token_sections.child(
                StackPanel::vertical()
                    .spacing(px(6.0))
                    .w_full()
                    .child(
                        div()
                            .flex_row_dir(cx)
                            .items_center()
                            .justify_between()
                            .gap(px(8.0))
                            .child(TextBlock::body_strong(group.title))
                            .child(TextBlock::caption(group.description)),
                    )
                    .child(rows),
            );
        }

        if total_matches == 0 {
            token_sections = token_sections.child(Surface::card_solid().padding(px(16.0)).child(
                TextBlock::body("No semantic color roles match the current filter."),
            ));
        }

        let browser_preview = StackPanel::vertical()
            .spacing(px(12.0))
            .w_full()
            .child(
                div()
                    .w_full()
                    .flex_row_dir(cx)
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(px(10.0))
                    .child(
                        div().w(px(340.0)).child(
                            TextBox::new("design-color-filter", &self.filter_state)
                                .leading(
                                    Icon::new(IconName::Search)
                                        .size(px(14.0))
                                        .color_spec(ColorRole::TextFillSecondary),
                                )
                                .accessibility_label("Filter semantic color roles")
                                .accessibility_id("gallery.design.color.filter"),
                        ),
                    )
                    .child(TextBlock::caption(format!(
                        "Showing {total_matches} of {} ColorRole tokens",
                        ColorRole::ALL.len()
                    ))),
            )
            .child(group_chips)
            .child(Divider::horizontal())
            .child(token_sections);

        let browser_example = ControlExample::new(
            "design-color-token-browser",
            "Semantic ColorRole token browser (all 104 roles)",
        )
        .description(
            "Compare every WinUI 3 semantic color role across Light, Dark, and High Contrast themes simultaneously and copy its canonical token identifier.",
        )
        .doc_url(DesignTopic::Color.doc_url())
        .theme_toggle(false)
        .accessibility_id("gallery.design.color.browser")
        .source_code(
            "use gpui_winui::{ColorRole, current_winui_theme, resolve_color_role};\n\n\
             let theme = current_winui_theme(window, cx);\n\
             let surface = resolve_color_role(ColorRole::CardBackgroundFillDefault, &theme);\n\
             let ink = resolve_color_role(ColorRole::TextFillPrimary, &theme);",
        )
        .related_controls(related_topics(&[
            DesignTopic::Materials,
            DesignTopic::Elevation,
            DesignTopic::Accessibility,
        ]))
        .on_related_click(navigate_related(&self.page_ctx))
        .preview(browser_preview);

        StackPanel::vertical()
            .spacing(px(20.0))
            .w_full()
            .child(accent_example)
            .child(browser_example)
    }
}
