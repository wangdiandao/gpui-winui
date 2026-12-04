//! Overview & `ThemeScope` story showcasing WinUI 3 Fluent Design System tokens,
//! typography, iconography, and isolated subtree `ThemeScope` overrides wrapped in
//! [`ControlExample`] cards.

use gpui::{
    AnyView, App, AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString,
    Styled, Window, div, px,
};
use gpui_winui::{
    Border, Button, ColorRole, CornerRadiusRole, Density, Direction, Icon, IconName, StackPanel,
    Surface, TextBlock, ThemeMode, ThemeScope, WinUiTheme, WrapPanel, current_winui_theme,
    resolve_color_role,
};

use crate::{
    ControlExample, StoryEntry, StoryMeta,
    stories::helpers::{
        option_checkbox, option_choice_button, option_choice_group, story_examples,
    },
};

/// Metadata and constructor for the Overview & ThemeScope story.
pub const ENTRY: StoryEntry = StoryEntry {
    meta: StoryMeta {
        id: "overview",
        title: "ThemeScope & Foundations",
        category: "Fundamentals",
        icon: IconName::DarkTheme,
        description: "Isolated ThemeScope overrides (ThemeMode, Compact density, RTL direction) plus Fluent Design tokens.",
    },
    build: build_view,
};

fn build_view(window: &mut Window, cx: &mut App) -> AnyView {
    build_for_control(None, window, cx)
}

pub(crate) fn build_for_control(
    focus_control: Option<&'static str>,
    _window: &mut Window,
    cx: &mut App,
) -> AnyView {
    cx.new(|_| OverviewStory {
        focus_control,
        scope_mode: ThemeMode::Dark,
        scope_compact: true,
        scope_rtl: true,
    })
    .into()
}

/// Interactive `ThemeScope` and Fluent foundations showcase.
pub struct OverviewStory {
    focus_control: Option<&'static str>,
    scope_mode: ThemeMode,
    scope_compact: bool,
    scope_rtl: bool,
}

impl Render for OverviewStory {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity().clone();
        let theme = current_winui_theme(window, cx);

        let swatches = [
            ("Accent Fill", ColorRole::AccentFillDefault),
            ("Control Fill", ColorRole::ControlFillDefault),
            ("Card Surface", ColorRole::CardBackgroundFillDefault),
            ("Success", ColorRole::SystemFillSuccess),
            ("Caution", ColorRole::SystemFillCaution),
            ("Critical", ColorRole::SystemFillCritical),
        ];

        // 1. ThemeScope interactive example
        let mut scoped_theme = WinUiTheme::new(self.scope_mode);
        scoped_theme.layout.density = if self.scope_compact {
            Density::Compact
        } else {
            Density::Standard
        };
        scoped_theme.layout.direction = if self.scope_rtl {
            Direction::Rtl
        } else {
            Direction::Ltr
        };

        let scope_bg = resolve_color_role(ColorRole::SolidBackgroundFillBase, &scoped_theme);
        let scope_fg = resolve_color_role(ColorRole::TextFillPrimary, &scoped_theme);

        let theme_scope_example = ControlExample::new("ex-theme-scope", "ThemeScope (Isolated Subtree)")
            .description("Overrides ThemeMode (Light/Dark/HighContrast), Density (Standard/Compact), and Direction (LTR/RTL) for a single UI subtree.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/style/color")
            .source_code(
                "ThemeScope::new(content)\n\
                 \x20   .theme(WinUiTheme::dark())\n\
                 \x20   .density(Density::Compact)\n\
                 \x20   .direction(Direction::Rtl);",
            )
            .preview(
                ThemeScope::new(
                    Border::new()
                        .background_hsla(scope_bg)
                        .border_color_spec(ColorRole::CardStrokeDefault)
                        .border_thickness(px(1.0))
                        .corner_radius(CornerRadiusRole::Overlay)
                        .padding(px(16.0))
                        .child(
                            div().text_color(scope_fg).child(
                                StackPanel::vertical()
                                    .spacing(px(10.0))
                                    .child(TextBlock::body_strong(format!(
                                        "Scoped Subtree · {:?} · {} · {}",
                                        self.scope_mode,
                                        if self.scope_compact { "Compact" } else { "Standard" },
                                        if self.scope_rtl { "RTL" } else { "LTR" },
                                    )))
                                    .child(
                                        WrapPanel::new()
                                            .horizontal_spacing(px(8.0))
                                            .vertical_spacing(px(8.0))
                                            .child(
                                                Button::new("scope-btn-accent")
                                                    .accent()
                                                    .leading_icon(IconName::Sparkle)
                                                    .label("Accent Button"),
                                            )
                                            .child(
                                                Button::new("scope-btn-std")
                                                    .trailing_icon(IconName::ChevronRight)
                                                    .label("Mirrored Chevron"),
                                            ),
                                    ),
                            ),
                        ),
                )
                .theme(scoped_theme),
            )
            .option(option_choice_group(
                "Subtree ThemeMode",
                [
                    ("Light", ThemeMode::Light, "light"),
                    ("Dark", ThemeMode::Dark, "dark"),
                    ("HighContrast", ThemeMode::HighContrast, "hc"),
                ]
                .into_iter()
                .map(|(label, mode, slug)| {
                    let entity = entity.clone();
                    option_choice_button(
                        SharedString::from(format!("opt-scope-mode-{slug}")),
                        format!("gallery.overview.opt.mode-{slug}"),
                        label,
                        self.scope_mode == mode,
                        move |_, cx| {
                            entity.update(cx, |this, cx| {
                                this.scope_mode = mode;
                                cx.notify();
                            });
                        },
                    )
                }),
            ))
            .option(option_checkbox(
                "opt-scope-compact",
                "gallery.overview.opt.compact",
                "Compact density",
                self.scope_compact,
                {
                    let entity = entity.clone();
                    move |checked, _, cx| {
                        entity.update(cx, |this, cx| {
                            this.scope_compact = checked;
                            cx.notify();
                        });
                    }
                },
            ))
            .option(option_checkbox(
                "opt-scope-rtl",
                "gallery.overview.opt.rtl",
                "Right-to-left (RTL)",
                self.scope_rtl,
                {
                    let entity = entity.clone();
                    move |checked, _, cx| {
                        entity.update(cx, |this, cx| {
                            this.scope_rtl = checked;
                            cx.notify();
                        });
                    }
                },
            ));

        // 2. Semantic Color & Icon tokens snapshot
        let tokens_example =
            ControlExample::new("ex-fluent-tokens", "Fluent Tokens & Icons Snapshot")
                .description(
                    "Quick preview of semantic ColorRoles and Regular/Filled Fluent SVG icons.",
                )
                .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/")
                .source_code(
                    "let accent = resolve_color_role(ColorRole::AccentFillDefault, &theme);\n\
                 Icon::new(IconName::Sparkle).filled(true).size(px(20.0));",
                )
                .preview(
                    StackPanel::vertical()
                        .spacing(px(12.0))
                        .child(
                            WrapPanel::new()
                                .horizontal_spacing(px(8.0))
                                .vertical_spacing(px(8.0))
                                .children(swatches.into_iter().map(|(label, role)| {
                                    let swatch_bg = resolve_color_role(role, &theme);
                                    Surface::card().padding(px(8.0)).child(
                                        StackPanel::horizontal()
                                            .spacing(px(8.0))
                                            .child(
                                                Border::new()
                                                    .background_hsla(swatch_bg)
                                                    .border_color_spec(
                                                        ColorRole::ControlStrokeDefault,
                                                    )
                                                    .border_thickness(px(1.0))
                                                    .corner_radius(CornerRadiusRole::Control)
                                                    .child(div().size(px(16.0))),
                                            )
                                            .child(TextBlock::caption(label)),
                                    )
                                })),
                        )
                        .child(
                            WrapPanel::new()
                                .horizontal_spacing(px(10.0))
                                .vertical_spacing(px(8.0))
                                .children(
                                    [
                                        IconName::Home,
                                        IconName::Settings,
                                        IconName::Search,
                                        IconName::Checkmark,
                                        IconName::Info,
                                        IconName::Sparkle,
                                    ]
                                    .into_iter()
                                    .map(|icon| {
                                        Surface::layer().padding(px(8.0)).child(
                                            StackPanel::horizontal()
                                                .spacing(px(6.0))
                                                .child(Icon::new(icon).size(px(18.0)))
                                                .child(Icon::new(icon).filled(true).size(px(18.0))),
                                        )
                                    }),
                                ),
                        ),
                );

        story_examples(
            self.focus_control,
            vec![
                (&["theme-scope"], theme_scope_example),
                (&["fluent-tokens"], tokens_example),
            ],
        )
    }
}
