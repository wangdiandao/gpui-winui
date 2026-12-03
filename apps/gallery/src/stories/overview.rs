//! Overview story showcasing WinUI 3 tokens, typography, iconography, surfaces, and `ThemeScope`.

use gpui::{
    AnyView, App, AppContext as _, Context, IntoElement, ParentElement as _, Render, Styled,
    Window, div, px,
};
use gpui_winui::{
    ColorRole, CornerRadiusRole, Density, Direction, ElevationLevel, Icon, IconName, Surface,
    TextBlock, ThemeScope, TypeRole, current_winui_theme, resolve_color_role,
};

use crate::{StoryEntry, StoryMeta};

/// Metadata and constructor for the Overview story.
pub const ENTRY: StoryEntry = StoryEntry {
    meta: StoryMeta {
        id: "overview",
        title: "Overview",
        category: "Fundamentals",
        icon: IconName::Home,
        description: "WinUI 3 Fluent Design System tokens, Windows Type Ramp, Fluent SVG icons, elevation layers, and subtree ThemeScope.",
    },
    build: build_view,
};

fn build_view(_window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| OverviewStory).into()
}

/// Interactive Overview page rendered on Gallery startup.
pub struct OverviewStory;

impl Render for OverviewStory {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let spacing = px(theme.layout.metrics().item_spacing);

        let swatches = [
            ("Accent Fill", ColorRole::AccentFillDefault),
            ("Control Fill", ColorRole::ControlFillDefault),
            ("Card Surface", ColorRole::CardBackgroundFillDefault),
            ("Success", ColorRole::SystemFillSuccess),
            ("Caution", ColorRole::SystemFillCaution),
            ("Critical", ColorRole::SystemFillCritical),
        ];

        let preview_icons = [
            ("Home", IconName::Home),
            ("Settings", IconName::Settings),
            ("Search", IconName::Search),
            ("Checkmark", IconName::Checkmark),
            ("Info", IconName::Info),
            ("Warning", IconName::Warning),
            ("Error", IconName::ErrorCircle),
            ("Theme", IconName::DarkTheme),
        ];

        div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .w_full()
            .child(
                Surface::card()
                    .elevation(ElevationLevel::Card)
                    .padding(px(16.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(TextBlock::subtitle("Windows Type Ramp"))
                            .child(TextBlock::title("Title · 28/36 SemiBold"))
                            .child(TextBlock::body_large("Body Large · 18/24 Regular"))
                            .child(TextBlock::body_strong("Body Strong · 14/20 SemiBold"))
                            .child(TextBlock::body(
                                "Body · 14/20 Regular — Segoe UI Variable optical sizing with cross-platform CJK fallback.",
                            ).wrap(true))
                            .child(TextBlock::caption("Caption · 12/16 Regular · Secondary metadata")),
                    ),
            )
            .child(
                Surface::card()
                    .padding(px(16.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(12.0))
                            .child(TextBlock::subtitle("Semantic Color Roles"))
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .gap(spacing)
                                    .children(swatches.into_iter().map(|(label, role)| {
                                        let swatch_bg = resolve_color_role(role, &theme);
                                        let border =
                                            resolve_color_role(ColorRole::ControlStrokeDefault, &theme);
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(8.0))
                                            .px(px(10.0))
                                            .py(px(6.0))
                                            .rounded(px(4.0))
                                            .border_1()
                                            .border_color(border)
                                            .child(
                                                div()
                                                    .size(px(16.0))
                                                    .rounded(px(4.0))
                                                    .bg(swatch_bg)
                                                    .border_1()
                                                    .border_color(border),
                                            )
                                            .child(TextBlock::caption(label))
                                    })),
                            ),
                    ),
            )
            .child(
                Surface::card()
                    .padding(px(16.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(12.0))
                            .child(TextBlock::subtitle("Embedded Fluent SVG Icons"))
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .gap(px(12.0))
                                    .children(preview_icons.into_iter().map(|(name, icon)| {
                                        let chip_bg = resolve_color_role(
                                            ColorRole::CardBackgroundFillSecondary,
                                            &theme,
                                        );
                                        let chip_border = resolve_color_role(
                                            ColorRole::ControlStrokeDefault,
                                            &theme,
                                        );
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(6.0))
                                            .px(px(8.0))
                                            .py(px(6.0))
                                            .rounded(px(4.0))
                                            .border_1()
                                            .border_color(chip_border)
                                            .bg(chip_bg)
                                            .child(Icon::new(icon).size(px(18.0)))
                                            .child(Icon::new(icon).filled(true).size(px(18.0)))
                                            .child(TextBlock::caption(name))
                                    })),
                            ),
                    ),
            )
            .child(
                ThemeScope::new(
                    Surface::card()
                        .corner_radius(CornerRadiusRole::Overlay)
                        .padding(px(16.0))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(4.0))
                                .child(
                                    TextBlock::new("Subtree ThemeScope (Compact + RTL)")
                                        .type_role(TypeRole::BodyStrong),
                                )
                                .child(
                                    TextBlock::caption(
                                        "Overrides density and reading direction locally without mutating global Base state.",
                                    )
                                    .wrap(true),
                                ),
                        ),
                )
                .density(Density::Compact)
                .direction(Direction::Rtl),
            )
    }
}
