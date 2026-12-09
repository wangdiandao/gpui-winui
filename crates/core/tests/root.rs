//! Window root and theme behavior.

use gpui::{AppContext, Context, IntoElement, Render, TestAppContext, Window, div};
use gpui_base::Root;
use gpui_winui_core::{RequestedTheme, resources::ThemeVariant, set_requested_theme, theme};

struct Empty;

impl Render for Empty {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

#[gpui::test]
fn requested_theme_overrides_the_system_and_projects_into_base(cx: &mut TestAppContext) {
    cx.update(gpui_winui_core::init);
    let (_root, cx) = cx.add_window_view(|window, cx| {
        let view = cx.new(|_| Empty);
        Root::new(view, window, cx)
    });
    cx.update(|_, cx| {
        set_requested_theme(RequestedTheme::Dark, cx);
        assert_eq!(theme(cx).variant(), ThemeVariant::Dark);
        assert_eq!(
            gpui_base::Theme::global(cx).appearance,
            gpui_base::ThemeAppearance::Dark
        );
        set_requested_theme(RequestedTheme::Light, cx);
        assert_eq!(theme(cx).variant(), ThemeVariant::Light);
        assert_eq!(
            gpui_base::Theme::global(cx).appearance,
            gpui_base::ThemeAppearance::Light
        );
    });
}
