//! AppWindowTitleBar: heights, title, and caption buttons.

use gpui::{
    AppContext, Context, ElementId, IntoElement, Render, TestAppContext, VisualTestContext, Window,
    div, prelude::*, px,
};
use gpui_base::Root;
use gpui_winui_controls::windowing::{AppWindowTitleBar, TitleBarColors, TitleBarHeightOption};
use gpui_winui_theme::{Color, Theme, ThemeVariant, keys};

struct View {
    extends: bool,
    height: TitleBarHeightOption,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w_full().child(
            AppWindowTitleBar::new("bar", "Sample")
                .extends_content_into_title_bar(self.extends)
                .preferred_height_option(self.height)
                .colors(TitleBarColors {
                    background: Some(Color::from_argb(0xFFF2_F6FA)),
                    ..Default::default()
                }),
        )
    }
}

fn open(
    cx: &mut TestAppContext,
    extends: bool,
    height: TitleBarHeightOption,
) -> &mut VisualTestContext {
    cx.update(gpui_winui_core::init);
    let (_root, cx) = cx.add_window_view(move |window, cx| {
        let view = cx.new(|_| View { extends, height });
        Root::new(view, window, cx)
    });
    cx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
    });
    cx
}

fn find(
    cx: &mut VisualTestContext,
    id: ElementId,
) -> Option<gpui_base::test_support::ElementSnapshot> {
    cx.update(|window, _| gpui_base::test_support::find(window, &[], &id))
}

fn height(key: gpui_winui_theme::ResourceKey) -> f32 {
    Theme::new(ThemeVariant::Light).double(key) as f32
}

#[gpui::test]
fn standard_title_bar_ignores_the_height_option(cx: &mut TestAppContext) {
    let cx = open(cx, false, TitleBarHeightOption::Tall);
    let bar = find(cx, "bar".into()).expect("bar");
    assert_eq!(
        bar.bounds().size.height,
        px(height(keys::TITLE_BAR_COMPACT_HEIGHT))
    );
    // Elsewhere the caption buttons depend on the window's decorations.
    if cfg!(windows) {
        let close = find(cx, (ElementId::from("bar"), "close").into()).expect("close");
        assert_eq!(close.label(), Some("Close"));
    }
}

#[gpui::test]
fn extended_content_uses_the_tall_height(cx: &mut TestAppContext) {
    let cx = open(cx, true, TitleBarHeightOption::Tall);
    let bar = find(cx, "bar".into()).expect("bar");
    assert_eq!(
        bar.bounds().size.height,
        px(height(keys::TITLE_BAR_EXPANDED_HEIGHT))
    );
}

#[gpui::test]
fn collapsed_hides_the_caption_buttons(cx: &mut TestAppContext) {
    let cx = open(cx, true, TitleBarHeightOption::Collapsed);
    assert!(find(cx, (ElementId::from("bar"), "close").into()).is_none());
}
