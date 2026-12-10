//! Port of WinUI-Gallery `Samples/GridView/GridViewPage.xaml`.

use std::{collections::HashMap, rc::Rc};

use gpui::{
    AnyElement, AnyView, App, AppContext, Context, Entity, IntoElement, ParentElement, Render,
    SharedString, Styled, Window, div, px,
};
use gpui_winui::{
    GridView, SelectionChangedEvent, active_theme,
    paint::hsla,
    text::TypeRamp,
    theme::{Thickness, keys},
};

use super::data::{DataObject, fill_image, output, text};
use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| GridViewPage::new()).into()
}

struct GridViewPage {
    items: Rc<Vec<DataObject>>,
    selection: HashMap<&'static str, Vec<usize>>,
    click_output0: SharedString,
    click_output: SharedString,
    selection_output: SharedString,
}

impl GridViewPage {
    fn new() -> Self {
        Self {
            items: Rc::new(DataObject::all(false)),
            selection: HashMap::new(),
            click_output0: SharedString::default(),
            click_output: SharedString::default(),
            selection_output: SharedString::default(),
        }
    }
}

/// `ImageTemplate`: a 190x130 `UniformToFill` image.
fn image_template(item: &DataObject) -> AnyElement {
    fill_image(item.image.clone())
        .w(px(190.0))
        .h(px(130.0))
        .into_any_element()
}

/// `ImageOverlayTemplate`: a 100 px wide image with a translucent caption bar.
fn image_overlay_template(item: &DataObject, height: f32, window: &Window, cx: &App) -> AnyElement {
    let theme = active_theme(cx);
    let alt = hsla(theme.color(keys::SYSTEM_CONTROL_FOREGROUND_ALT_HIGH_BRUSH));
    div()
        .relative()
        .w(px(100.0))
        .h(px(height))
        .child(fill_image(item.image.clone()).size_full())
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom_0()
                .h(px(40.0))
                .px(px(5.0))
                .py(px(1.0))
                .bg(hsla(
                    theme.color(keys::SYSTEM_CONTROL_BACKGROUND_BASE_MEDIUM_BRUSH),
                ))
                .opacity(0.75)
                .text_color(alt)
                .child(div().child(item.title.clone()))
                .child(text(
                    TypeRamp::Caption,
                    format!("{} Likes", item.likes),
                    window,
                    cx,
                )),
        )
        .into_any_element()
}

impl GridViewPage {
    fn bind(
        &self,
        key: &'static str,
        entity: &Entity<Self>,
        count_output: bool,
    ) -> (
        Vec<usize>,
        impl Fn(&SelectionChangedEvent, &mut Window, &mut App) + 'static,
    ) {
        let selected = self.selection.get(key).cloned().unwrap_or_default();
        let entity = entity.clone();
        (
            selected,
            move |event: &SelectionChangedEvent, _: &mut Window, cx: &mut App| {
                entity.update(cx, |page, cx| {
                    page.selection.insert(key, event.selected.clone());
                    if count_output {
                        page.selection_output =
                            format!("You have selected {} item(s).", event.selected.len()).into();
                    }
                    cx.notify();
                })
            },
        )
    }
}

impl Render for GridViewPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();

        let basic = {
            let (selected, on_change) = self.bind("BasicGridView", &entity, false);
            let data = self.items.clone();
            let click_data = self.items.clone();
            let click_entity = entity.clone();
            GridView::new("BasicGridView", data.len(), move |ix, _, _| {
                image_template(&data[ix])
            })
            .item_label({
                let data = self.items.clone();
                move |ix| data[ix].title.clone()
            })
            .item_click_enabled(true)
            .on_item_click(move |ix, _, cx| {
                let title = click_data[ix].title.clone();
                click_entity.update(cx, |page, cx| {
                    page.click_output0 = format!("You clicked {title}.").into();
                    cx.notify();
                })
            })
            .selected(selected)
            .on_selection_changed(on_change)
        };

        // ItemsWrapGrid gives every item the size of the first.
        let overlay_height = 100.0 / self.items[0].aspect_ratio();
        let styled = {
            let (selected, on_change) = self.bind("StyledGrid", &entity, false);
            let data = self.items.clone();
            GridView::new("StyledGrid", data.len(), move |ix, window, cx| {
                image_overlay_template(&data[ix], overlay_height, window, cx)
            })
            .item_margin(Thickness::uniform(5.0))
            .maximum_columns(3)
            .selected(selected)
            .on_selection_changed(on_change)
        };

        let content = {
            let (selected, on_change) = self.bind("ContentGridView", &entity, true);
            let data = self.items.clone();
            GridView::new("ContentGridView", data.len(), move |ix, _, _| {
                image_template(&data[ix])
            })
            .item_label({
                let data = self.items.clone();
                move |ix| data[ix].title.clone()
            })
            .selected(selected)
            .on_selection_changed(on_change)
        };

        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "gridview-1",
                    sample_definition!("GridView/BasicGridviewSimpleDatatemplate.txt"),
                )
                .example(
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .mb(px(15.0))
                                .child("This is a basic GridView that has the full source code below.")
                                .child("Other samples on this page display only the additional markup needed to customize the specific GridView."),
                        )
                        .child(basic)
                        .child(output(self.click_output0.clone(), window, cx)),
                )
                .source(include_str!("grid_view.rs")),
            )
            .child(
                ControlExample::new(
                    "gridview-2",
                    sample_definition!("GridView/GridviewLayoutCustomization.txt"),
                )
                .example(
                    div()
                        .flex()
                        .flex_col()
                        .child(div().mb(px(15.0)).child(
                            "Use the options on the right to control different layout customizations to the GridView below.",
                        ))
                        .child(styled),
                ),
            )
            .child(
                ControlExample::new(
                    "gridview-3",
                    sample_definition!("GridView/ContentInsideGridview.txt"),
                )
                .example(
                    div()
                        .flex()
                        .flex_col()
                        .child(content)
                        .child(output(self.click_output.clone(), window, cx))
                        .child(output(self.selection_output.clone(), window, cx)),
                ),
            )
    }
}
