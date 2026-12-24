//! Port of WinUI-Gallery `Samples/CalendarView/CalendarViewPage.xaml(.cs)`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{CalendarView, CalendarViewSelectionMode, CheckBox, ComboBox, ToggleState};

use crate::{control_example::ControlExample, sample_definition};

/// The `selectionMode` `ComboBox` items.
const SELECTION_MODES: [&str; 3] = ["None", "Single", "Multiple"];

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| CalendarViewPage {
        group_label_visible: true,
        out_of_scope_enabled: true,
        selection_mode: 1,
    })
    .into()
}

struct CalendarViewPage {
    group_label_visible: bool,
    out_of_scope_enabled: bool,
    selection_mode: usize,
}

impl Render for CalendarViewPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = cx.entity();
        let mode = match self.selection_mode {
            0 => CalendarViewSelectionMode::None,
            2 => CalendarViewSelectionMode::Multiple,
            _ => CalendarViewSelectionMode::Single,
        };
        let calendar = CalendarView::new("Control1")
            .group_label_visible(self.group_label_visible)
            .out_of_scope_enabled(self.out_of_scope_enabled)
            .selection_mode(mode);

        let group = page.clone();
        let scope = page.clone();
        let selection = page.clone();
        // `StackPanel Margin="0,-5,0,0"`.
        let options = div()
            .mt(px(-5.0))
            .flex()
            .flex_col()
            .items_start()
            .child(
                CheckBox::new("isGroupLabelVisible")
                    .content("IsGroupLabelVisible")
                    .checked(self.group_label_visible)
                    .on_change(move |state: ToggleState, _, cx| {
                        group.update(cx, |page, cx| {
                            page.group_label_visible = state.is_checked();
                            cx.notify();
                        })
                    }),
            )
            .child(
                CheckBox::new("isOutOfScopeEnabled")
                    .content("IsOutOfScopeEnabled")
                    .checked(self.out_of_scope_enabled)
                    .on_change(move |state: ToggleState, _, cx| {
                        scope.update(cx, |page, cx| {
                            page.out_of_scope_enabled = state.is_checked();
                            cx.notify();
                        })
                    }),
            )
            .child(
                // `Margin="0,10,0,0"`.
                div().mt(px(10.0)).child(
                    ComboBox::new("selectionMode")
                        .header("SelectionMode")
                        .items(SELECTION_MODES)
                        .selected_index(Some(self.selection_mode))
                        .on_selection_changed(move |index, _, cx| {
                            // `SelectionMode_SelectionChanged`.
                            if let Some(index) = index {
                                selection.update(cx, |page, cx| {
                                    page.selection_mode = index;
                                    cx.notify();
                                })
                            }
                        }),
                ),
            );

        div().flex().flex_col().child(
            ControlExample::new(
                "ExampleAccessories",
                sample_definition!("CalendarView/BasicCalendarView.txt"),
            )
            // `VerticalAlignment="Top"`.
            .example(div().flex().items_start().child(calendar))
            .options(options)
            .source(include_str!("calendar_view.rs")),
        )
    }
}
