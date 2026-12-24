//! Port of WinUI-Gallery `Samples/AnimatedIcon/AnimatedIconPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, InteractiveElement, IntoElement, ParentElement, Render,
    SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_winui::{
    AnimatedIcon, AnimatedVisualSource, Button, ComboBox, NavigationView, NavigationViewItem,
    Symbol,
};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| AnimatedIconPage {
        // `SelectedIndex="4"`.
        kind: 4,
        pointer_over: false,
        selected: None,
    })
    .into()
}

const KINDS: [(&str, AnimatedVisualSource); 7] = [
    ("Back", AnimatedVisualSource::Back),
    ("ChevronDownSmall", AnimatedVisualSource::ChevronDownSmall),
    (
        "ChevronRightDownSmall",
        AnimatedVisualSource::ChevronRightDownSmall,
    ),
    (
        "ChevronUpDownSmall",
        AnimatedVisualSource::ChevronUpDownSmall,
    ),
    ("Find", AnimatedVisualSource::Find),
    (
        "GlobalNavigationButton",
        AnimatedVisualSource::GlobalNavigationButton,
    ),
    ("Settings", AnimatedVisualSource::Settings),
];

struct AnimatedIconPage {
    kind: usize,
    pointer_over: bool,
    selected: Option<SharedString>,
}

impl Render for AnimatedIconPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (kind, source) = KINDS[self.kind];
        let button = Button::new("SearchButton")
            .accessibility_label("AnimatedIcon Example")
            .content(
                // `Button Width="75"` inside its 11 px padding and 1 px border.
                div()
                    .w(px(75.0 - 24.0))
                    .flex()
                    .justify_center()
                    .child(
                        AnimatedIcon::new(SharedString::from(kind))
                            .source(source)
                            .fallback(Symbol::Find.glyph())
                            .state(if self.pointer_over {
                                "PointerOver"
                            } else {
                                "Normal"
                            }),
                    )
                    .into_any_element(),
            );
        let page = cx.entity();
        let kinds = ComboBox::new("AnimatedVisualSourceSelection")
            .min_width(340.0)
            .header("Kind")
            .items(KINDS.map(|(name, _)| name))
            .selected_index(Some(self.kind))
            .on_selection_changed(move |index, _, cx| {
                page.update(cx, |page, cx| {
                    page.kind = index.unwrap_or(page.kind);
                    cx.notify();
                })
            });
        let page = cx.entity();
        let navigation = NavigationView::new("AnimatedIconNavigationView")
            .settings_visible(false)
            .menu_items([NavigationViewItem::new("GameSettings", "Game Settings")
                .animated_icon(AnimatedVisualSource::Settings)])
            .selected(self.selected.clone())
            .on_selection_changed(move |event, _, cx| {
                let selected = Some(event.selected_key.clone());
                page.update(cx, |page, cx| {
                    page.selected = selected;
                    cx.notify();
                })
            });
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "animatedicon-1",
                    sample_definition!("AnimatedIcon/AddingAnimatediconButton.txt"),
                )
                .example(
                    div()
                        .flex()
                        .flex_col()
                        .items_start()
                        .child(
                            div()
                                .whitespace_normal()
                                .child("The following example is a button that the user clicks to load a search experience. The AnimatedIcon consumes the animation created using Adobe AfterEffects and translated into Microsoft.UI.Composition objects using Lottie-Windows. For guidance on how to properly structure your animation file see the AnimatedIcon Guidance page."),
                        )
                        .child(div().h(px(20.0)))
                        .child(
                            // `Button_PointerEntered` and `Button_PointerExited`.
                            div()
                                .id("SearchButtonPointer")
                                .on_hover(cx.listener(|page, hovered: &bool, _, cx| {
                                    page.pointer_over = *hovered;
                                    cx.notify();
                                }))
                                .child(button),
                        ),
                )
                .options(kinds)
                .wide_options()
                .source(include_str!("animated_icon.rs")),
            )
            .child(
                ControlExample::new(
                    "animatedicon-2",
                    sample_definition!("AnimatedIcon/AddingAnimatediconNavigationview.txt"),
                )
                .example(
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .whitespace_normal()
                                .child("If you set an animated icon on a NavigationViewItem, the item will set the states of the icon for you, according to the states of the control. For guidance on how to properly structure your animation file see the AnimatedIcon Guidance page."),
                        )
                        .child(div().h(px(20.0)))
                        .child(div().h(px(200.0)).child(navigation)),
                )
                .source(include_str!("animated_icon.rs")),
            )
    }
}
