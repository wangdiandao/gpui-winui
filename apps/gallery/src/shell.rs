//! The window content. Until `NavigationView` is ported, items are listed in a
//! plain pane; the `NavigationView` of `MainWindow.xaml` replaces it.

use gpui::{
    App, AppContext, Context, ElementId, Entity, InteractiveElement, IntoElement, ParentElement,
    Render, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_winui::{active_theme, paint::hsla, theme::keys};

use crate::{catalog, item_page::ItemPage, samples};

pub struct Shell {
    selected: Option<&'static str>,
    page: Option<Entity<ItemPage>>,
}

impl Shell {
    pub fn new(item: Option<String>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut shell = Self {
            selected: None,
            page: None,
        };
        let first = samples::pages().next().map(|(id, _)| id.to_owned());
        if let Some(id) = item.or(first) {
            shell.navigate(&id, window, cx);
        }
        shell
    }

    pub fn navigate(&mut self, unique_id: &str, window: &mut Window, cx: &mut App) {
        let Some(item) = catalog::item(unique_id) else {
            return;
        };
        self.selected = Some(item.unique_id.as_str());
        self.page = Some(cx.new(|cx| ItemPage::new(item, window, cx)));
    }
}

impl Render for Shell {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = active_theme(cx).clone();
        let secondary = hsla(theme.color(keys::TEXT_FILL_COLOR_SECONDARY_BRUSH));
        let selected_bg = hsla(theme.color(keys::SUBTLE_FILL_COLOR_SECONDARY_BRUSH));
        let mut pane = div()
            .id("pane")
            .w(px(320.0))
            .flex_none()
            .flex()
            .flex_col()
            .p(px(8.0))
            .overflow_y_scroll();
        for group in catalog::groups() {
            let items: Vec<_> = group
                .items
                .iter()
                .filter(|item| samples::page(&item.unique_id).is_some())
                .collect();
            if items.is_empty() {
                continue;
            }
            pane = pane.child(
                div()
                    .px(px(12.0))
                    .pt(px(12.0))
                    .pb(px(4.0))
                    .text_color(secondary)
                    .child(group.title.clone()),
            );
            for item in items {
                let id = item.unique_id.clone();
                let selected = self.selected == Some(item.unique_id.as_str());
                pane = pane.child(
                    div()
                        .id(ElementId::Name(format!("nav-{id}").into()))
                        .h(px(36.0))
                        .px(px(12.0))
                        .flex()
                        .items_center()
                        .rounded(px(4.0))
                        .when(selected, |el| el.bg(selected_bg))
                        .child(item.title.clone())
                        .on_click(cx.listener(move |shell, _, window, cx| {
                            shell.navigate(&id, window, cx);
                            cx.notify();
                        })),
                );
            }
        }
        div()
            .size_full()
            .flex()
            .flex_row()
            .child(pane)
            .child(div().flex_1().min_w_0().children(self.page.clone()))
    }
}
