//! Port of WinUI-Gallery `Samples/InfoBar/InfoBarPage.xaml`.
//!
//! The severity, message length, and action button options use `ComboBox`, which
//! waits for its port; the bars keep the options' initial selections.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{CheckBox, InfoBar, InfoBarSeverity, ToggleState};

use crate::{control_example::ControlExample, sample_definition};

const MESSAGE: &str =
    "Essential app message for your users to be informed of, acknowledge, or take action on.";
/// MessageComboBox SelectedIndex="1" (Long).
const LONG_MESSAGE: &str = "A long essential app message for your users to be informed of, acknowledge, or take action on. Lorem ipsum dolor sit amet, consectetur adipiscing elit. Proin dapibus dolor vitae justo rutrum, ut lobortis nibh mattis. Aenean id elit commodo, semper felis nec.";

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| InfoBarPage {
        open: [true; 3],
        icon_visible: true,
        closable: true,
    })
    .into()
}

struct InfoBarPage {
    open: [bool; 3],
    icon_visible: bool,
    closable: bool,
}

impl Render for InfoBarPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let set_open = |index: usize| {
            let entity = entity.clone();
            move |open: bool, cx: &mut App| {
                entity.update(cx, |page, cx| {
                    page.open[index] = open;
                    cx.notify();
                })
            }
        };
        let is_open = |id: &'static str, index: usize, open: bool| {
            let set = set_open(index);
            CheckBox::new(id)
                .content("Is Open")
                .checked(open)
                .on_change(move |state: ToggleState, _, cx| set(state.is_checked(), cx))
        };
        let close = |index: usize| {
            let set = set_open(index);
            move |_: &mut Window, cx: &mut App| set(false, cx)
        };
        let icon = entity.clone();
        let closable = entity.clone();
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "infobar-1",
                    sample_definition!("InfoBar/ClosableInfobarOptionsChange.txt"),
                )
                .example(
                    InfoBar::new("TestInfoBar1")
                        .title("Title")
                        .message(MESSAGE)
                        .severity(InfoBarSeverity::Informational)
                        .is_open(self.open[0])
                        .on_close(close(0)),
                )
                .options(
                    div()
                        .w(px(150.0))
                        .child(is_open("IsOpenCheckBox1", 0, self.open[0])),
                )
                .source(include_str!("info_bar.rs")),
            )
            .child(
                ControlExample::new(
                    "infobar-2",
                    sample_definition!("InfoBar/ClosableInfobarLongShort.txt"),
                )
                .example(
                    InfoBar::new("TestInfoBar2")
                        .title("Title")
                        .message(LONG_MESSAGE)
                        .is_open(self.open[1])
                        .on_close(close(1)),
                )
                .options(div().w(px(150.0)).child(is_open(
                    "IsOpenCheckBox2",
                    1,
                    self.open[1],
                ))),
            )
            .child(
                ControlExample::new(
                    "infobar-3",
                    sample_definition!("InfoBar/ClosableInfobarOptionsDisplay.txt"),
                )
                .example(
                    InfoBar::new("TestInfoBar3")
                        .title("Title")
                        .message(MESSAGE)
                        .closable(self.closable)
                        .icon_visible(self.icon_visible)
                        .is_open(self.open[2])
                        .on_close(close(2)),
                )
                .options(
                    div()
                        .w(px(150.0))
                        .flex()
                        .flex_col()
                        .child(is_open("IsOpenCheckBox3", 2, self.open[2]))
                        .child(
                            CheckBox::new("IsIconVisibleCheckBox")
                                .content("Is Icon Visible")
                                .checked(self.icon_visible)
                                .on_change(move |state: ToggleState, _, cx| {
                                    icon.update(cx, |page, cx| {
                                        page.icon_visible = state.is_checked();
                                        cx.notify();
                                    })
                                }),
                        )
                        .child(
                            CheckBox::new("IsClosableCheckBox")
                                .content("Is Closable")
                                .checked(self.closable)
                                .on_change(move |state: ToggleState, _, cx| {
                                    closable.update(cx, |page, cx| {
                                        page.closable = state.is_checked();
                                        cx.notify();
                                    })
                                }),
                        ),
                ),
            )
    }
}
