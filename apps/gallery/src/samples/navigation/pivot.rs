//! Port of WinUI-Gallery `Samples/Pivot/PivotPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{Pivot, PivotItem};

use crate::{control_example::ControlExample, sample_definition};

/// The `PivotItem` headers and their `TextBlock` content.
const ITEMS: [(&str, &str); 4] = [
    ("All", "all emails go here."),
    ("Unread", "unread emails go here."),
    ("Flagged", "flagged emails go here."),
    ("Urgent", "urgent emails go here."),
];

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| PivotPage { selected: 0 }).into()
}

struct PivotPage {
    selected: usize,
}

impl Render for PivotPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let mut pivot = Pivot::new("Pivot1")
            .title("EMAIL")
            .selected_index(self.selected)
            .on_selection_changed(move |index, _, cx| {
                entity.update(cx, |page, cx| {
                    page.selected = index;
                    cx.notify();
                });
            });
        for (header, text) in ITEMS {
            pivot = pivot.item(PivotItem::new(header).content(div().child(text)));
        }
        // Example1: Margin="0,0,24,0"; the Pivot has MinHeight="400".
        div().flex().flex_col().child(
            div().mr(px(24.0)).child(
                ControlExample::new("Example1", sample_definition!("Pivot/BasicPivot.txt"))
                    .example(pivot.min_h(px(400.0)))
                    .source(include_str!("pivot.rs")),
            ),
        )
    }
}
