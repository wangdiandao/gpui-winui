//! Port of WinUI-Gallery `Samples/ToggleSplitButton/ToggleSplitButtonPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, SharedString, Styled,
    Window, div, px,
};
use gpui_winui::{
    Button, Flyout, FlyoutPlacementMode, RichEditBox, ToggleSplitButton, active_theme,
    icons::{Glyph, glyphs},
    text::TextSpec,
    theme::Thickness,
};

use crate::{control_example::ControlExample, sample_definition};

/// `Symbol.List`.
const LIST: Glyph = glyphs::LIST;
/// `Symbol.Bullets`.
const BULLETS: Glyph = glyphs::BULLETED_LIST;

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ToggleSplitButtonPage {
        symbol: LIST,
        name: "Bullets".into(),
        checked: false,
    })
    .into()
}

struct ToggleSplitButtonPage {
    symbol: Glyph,
    name: SharedString,
    checked: bool,
}

/// A `SymbolIcon` (20 px).
fn symbol_icon(glyph: Glyph, cx: &App) -> gpui::AnyElement {
    let spec = TextSpec::symbol(active_theme(cx), 20.0);
    div()
        .font(spec.font())
        .text_size(spec.size)
        .child(glyph.char().to_string())
        .into_any_element()
}

impl Render for ToggleSplitButtonPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let toggled = entity.clone();
        let list_icon = symbol_icon(LIST, cx);
        let bullets_icon = symbol_icon(BULLETS, cx);
        ControlExample::new(
            "toggle-split-button-1",
            sample_definition!("ToggleSplitButton/ToggleSplitButtonBulletList.txt"),
        )
        .example(
            ToggleSplitButton::new("myListButton")
                .accessibility_label(self.name.clone())
                .checked(self.checked)
                .content(symbol_icon(self.symbol, cx))
                .on_checked_change(move |checked, _, cx| {
                    toggled.update(cx, |page, cx| {
                        page.checked = checked;
                        cx.notify();
                    })
                })
                .flyout(
                    Flyout::new("myListButtonFlyout")
                        .placement(FlyoutPlacementMode::Bottom)
                        .content(move |handle, _, _| {
                            // StackPanel Orientation="Horizontal"; Buttons with
                            // Padding="4" and Margin="6".
                            let choice =
                                |id: &'static str, name: &'static str, glyph: Glyph, icon| {
                                    let handle = handle.clone();
                                    let entity = entity.clone();
                                    div().m(px(6.0)).child(
                                        Button::new(id)
                                            .accessibility_label(name)
                                            .padding(Thickness::uniform(4.0))
                                            .content(icon)
                                            .on_click(move |_, window, cx| {
                                                entity.update(cx, |page, cx| {
                                                    page.symbol = glyph;
                                                    page.name = if glyph == LIST {
                                                        "Bullets".into()
                                                    } else {
                                                        "Roman Numerals".into()
                                                    };
                                                    page.checked = true;
                                                    cx.notify();
                                                });
                                                handle.hide(window, cx);
                                            }),
                                    )
                                };
                            div()
                                .flex()
                                .child(choice("bulleted", "Bulleted list", LIST, list_icon))
                                .child(choice(
                                    "roman",
                                    "Roman numerals list",
                                    BULLETS,
                                    bullets_icon,
                                ))
                        }),
                ),
        )
        // pending: applying the list format to the RichEditBox paragraph.
        .options(
            RichEditBox::new("myRichEditBox")
                .width(240.0)
                .accessibility_label("Text entry"),
        )
        .source(include_str!("toggle_split_button.rs"))
    }
}
