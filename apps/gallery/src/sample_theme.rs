//! The parts of a sample page the page's theme button leaves alone.
//!
//! WinUI-Gallery themes only a page's `SampleThemeListener`s; here the whole page is in
//! the button's theme, so a page without `ControlExample`s puts everything else back.

use gpui::{App, IntoElement, Window, WindowAppearance};
use gpui_winui::{RequestedTheme, ThemeScope, requested_theme};

/// `child` in the app's theme rather than the theme button's.
pub fn app_themed(child: impl IntoElement, window: &Window, cx: &App) -> ThemeScope {
    let theme = match (requested_theme(cx), window.appearance()) {
        (RequestedTheme::Default, WindowAppearance::Dark | WindowAppearance::VibrantDark) => {
            RequestedTheme::Dark
        }
        (RequestedTheme::Default, _) => RequestedTheme::Light,
        (requested, _) => requested,
    };
    ThemeScope::new(child).requested_theme(theme)
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, rc::Rc};

    use gpui::{Context, ParentElement, Render, RenderOnce, TestAppContext, div};
    use gpui_winui::{active_theme, set_requested_theme, theme::ThemeVariant};

    use super::*;

    type Seen = Rc<RefCell<Vec<ThemeVariant>>>;

    #[derive(IntoElement)]
    struct Probe(Seen);

    impl RenderOnce for Probe {
        fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
            self.0.borrow_mut().push(active_theme(cx).variant());
            div()
        }
    }

    struct Page(Seen);

    impl Render for Page {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            self.0.borrow_mut().clear();
            ThemeScope::new(div().child(Probe(self.0.clone())).child(app_themed(
                Probe(self.0.clone()),
                window,
                cx,
            )))
            .requested_theme(RequestedTheme::Dark)
        }
    }

    #[gpui::test]
    fn the_rest_of_the_page_keeps_the_app_theme(cx: &mut TestAppContext) {
        cx.update(gpui_winui::init);
        let seen = Seen::default();
        let (_, cx) = cx.add_window_view({
            let seen = seen.clone();
            move |_, cx| {
                set_requested_theme(RequestedTheme::Light, cx);
                Page(seen)
            }
        });
        cx.run_until_parked();
        assert_eq!(
            *seen.borrow(),
            [ThemeVariant::Dark, ThemeVariant::Light],
            "only the sample is in the theme button's theme"
        );
    }
}
