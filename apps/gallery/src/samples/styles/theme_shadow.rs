//! Port of WinUI-Gallery `Samples/ThemeShadow/ThemeShadowPage.xaml`: a `Border`
//! raised by its `Translation.Z` casts a `ThemeShadow` (drop-shadow mode).

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, canvas,
    div, px,
};
use gpui_winui::{Border, active_theme, shadow::paint_theme_shadow, theme::keys};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    // `TranslationSliderInApp` starts at `Value="32"`.
    cx.new(|_| ThemeShadowPage {
        translation_z: 32.0,
    })
    .into()
}

struct ThemeShadowPage {
    translation_z: f32,
}

impl Render for ThemeShadowPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = active_theme(cx).clone();
        let radius = theme.corner_radius(keys::OVERLAY_CORNER_RADIUS);
        let variant = theme.variant();
        let translation_z = self.translation_z;
        // ShadowRect: Width="200" Height="200", with its shadow painted first.
        let shadow_rect = div()
            .relative()
            .w(px(200.0))
            .h(px(200.0))
            .child(
                canvas(
                    |bounds, _, _| bounds,
                    move |bounds, _, window, _| {
                        paint_theme_shadow(bounds, radius, translation_z, variant, window)
                    },
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
            .child(
                Border::new()
                    .background(theme.brush(keys::CARD_BACKGROUND_FILL_COLOR_DEFAULT_BRUSH))
                    .corner_radius(radius)
                    .size_full(),
            );
        div().flex().flex_col().child(
            ControlExample::new(
                "Example3",
                sample_definition!("ThemeShadow/ThemeshadowAppliedBorder.txt"),
            )
            // Example3Grid: Padding="36".
            .example(div().p(px(36.0)).child(shadow_rect))
            .source(include_str!("theme_shadow.rs")),
        )
    }
}
