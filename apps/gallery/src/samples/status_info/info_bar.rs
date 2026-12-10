//! Port of WinUI-Gallery `Samples/InfoBar/InfoBarPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{CheckBox, ComboBox, InfoBar, InfoBarAction, InfoBarSeverity, ToggleState};

use crate::{control_example::ControlExample, sample_definition};

const MESSAGE: &str =
    "Essential app message for your users to be informed of, acknowledge, or take action on.";
/// `MessageComboBox_SelectionChanged`: the short message.
const SHORT_MESSAGE: &str = "A short essential app message.";
/// `MessageComboBox_SelectionChanged`: the long message.
const LONG_MESSAGE: &str = "A long essential app message for your users to be informed of, acknowledge, or take action on. Lorem ipsum dolor sit amet, consectetur adipiscing elit. Proin dapibus dolor vitae justo rutrum, ut lobortis nibh mattis. Aenean id elit commodo, semper felis nec.";

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| InfoBarPage {
        open: [true; 3],
        icon_visible: true,
        closable: true,
        // SeverityComboBox SelectedValue="Informational"; MessageComboBox
        // SelectedIndex="1" (Long); ActionButtonComboBox SelectedIndex="0" (None).
        severity: 0,
        message: 1,
        action: 0,
    })
    .into()
}

struct InfoBarPage {
    open: [bool; 3],
    icon_visible: bool,
    closable: bool,
    severity: usize,
    message: usize,
    action: usize,
}

const SEVERITIES: [(&str, InfoBarSeverity); 4] = [
    ("Informational", InfoBarSeverity::Informational),
    ("Success", InfoBarSeverity::Success),
    ("Warning", InfoBarSeverity::Warning),
    ("Error", InfoBarSeverity::Error),
];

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
        // A HorizontalAlignment="Stretch" options ComboBox that stores its selection.
        let combo = |id: &'static str,
                     header: &'static str,
                     items: Vec<&'static str>,
                     selected: usize,
                     set: fn(&mut InfoBarPage, usize)| {
            let entity = entity.clone();
            ComboBox::new(id)
                .header(header)
                .stretch(true)
                .items(items)
                .selected_index(Some(selected))
                .on_selection_change(move |index, _, cx| {
                    if let Some(index) = index {
                        entity.update(cx, |page, cx| {
                            set(page, index);
                            cx.notify();
                        })
                    }
                })
        };
        // ActionButtonComboBox_SelectionChanged.
        let action = match self.action {
            1 => Some(InfoBarAction::button("Action", |_, _| {})),
            2 => Some(InfoBarAction::hyperlink(
                "Informational link",
                "http://www.microsoft.com/",
            )),
            _ => None,
        };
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
                        .severity(SEVERITIES[self.severity].1)
                        .is_open(self.open[0])
                        .on_close(close(0)),
                )
                .options(
                    div()
                        .w(px(150.0))
                        .flex()
                        .flex_col()
                        .child(is_open("IsOpenCheckBox1", 0, self.open[0]))
                        .child(combo(
                            "SeverityComboBox",
                            "Severity",
                            SEVERITIES.iter().map(|(name, _)| *name).collect(),
                            self.severity,
                            |page, index| page.severity = index,
                        )),
                )
                .source(include_str!("info_bar.rs")),
            )
            .child(
                ControlExample::new(
                    "infobar-2",
                    sample_definition!("InfoBar/ClosableInfobarLongShort.txt"),
                )
                .example({
                    let bar = InfoBar::new("TestInfoBar2")
                        .title("Title")
                        .message(if self.message == 0 {
                            SHORT_MESSAGE
                        } else {
                            LONG_MESSAGE
                        })
                        .is_open(self.open[1])
                        .on_close(close(1));
                    match action {
                        Some(action) => bar.action(action),
                        None => bar,
                    }
                })
                .options(
                    div()
                        .w(px(150.0))
                        .flex()
                        .flex_col()
                        .child(is_open("IsOpenCheckBox2", 1, self.open[1]))
                        .child(combo(
                            "MessageComboBox",
                            "Message Length",
                            vec!["Short", "Long"],
                            self.message,
                            |page, index| page.message = index,
                        ))
                        .child(combo(
                            "ActionButtonComboBox",
                            "Action Button",
                            vec!["None", "Button", "Hyperlink"],
                            self.action,
                            |page, index| page.action = index,
                        )),
                ),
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
