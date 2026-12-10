//! Port of WinUI-Gallery `Samples/AppBarToggleButton/AppBarToggleButtonPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, Entity, IntoElement, ParentElement, Render, SharedString,
    Styled, Window, div,
};
use gpui_winui::{AppBarToggleButton, icons::glyphs};

use super::app_bar_button::{sigma_icon, slices_icon, with_output};
use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| AppBarToggleButtonPage {
        checked: [Some(false); 4],
        outputs: Default::default(),
    })
    .into()
}

struct AppBarToggleButtonPage {
    checked: [Option<bool>; 4],
    outputs: [SharedString; 4],
}

/// `"IsChecked = " + b.IsChecked.ToString()`: a null `bool?` prints nothing.
fn describe(checked: Option<bool>) -> SharedString {
    let value = match checked {
        Some(true) => "True",
        Some(false) => "False",
        None => "",
    };
    format!("IsChecked = {value}").into()
}

fn toggled(
    entity: &Entity<AppBarToggleButtonPage>,
    index: usize,
) -> impl Fn(Option<bool>, &mut Window, &mut App) + 'static {
    let entity = entity.clone();
    move |checked, _, cx| {
        entity.update(cx, |page, cx| {
            page.checked[index] = checked;
            page.outputs[index] = describe(checked);
            cx.notify();
        })
    }
}

impl Render for AppBarToggleButtonPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let example1 = with_output(
            AppBarToggleButton::new("Button1")
                .icon(glyphs::SHUFFLE)
                .label("SymbolIcon")
                .is_checked(self.checked[0])
                .on_change(toggled(&entity, 0)),
            self.outputs[0].clone(),
        );
        let example2 = with_output(
            AppBarToggleButton::new("Button2")
                .icon(slices_icon())
                .label("BitmapIcon")
                .is_checked(self.checked[1])
                .on_change(toggled(&entity, 1)),
            self.outputs[1].clone(),
        );
        let example3 = with_output(
            AppBarToggleButton::new("Button3")
                .icon(sigma_icon())
                .label("FontIcon")
                .is_checked(self.checked[2])
                .on_change(toggled(&entity, 2)),
            self.outputs[2].clone(),
        );
        // `AppBarToggleButton.Content` holds a `PathIcon`; the template presents
        // only `Icon`.
        let example4 = with_output(
            AppBarToggleButton::new("Button4")
                .label("PathIcon")
                .three_state(true)
                .is_checked(self.checked[3])
                .on_change(toggled(&entity, 3)),
            self.outputs[3].clone(),
        );

        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "Example1",
                    sample_definition!("AppBarToggleButton/AppbartogglebuttonSymbolIcon.txt"),
                )
                .example(example1)
                .source(include_str!("app_bar_toggle_button.rs")),
            )
            .child(
                ControlExample::new(
                    "Example2",
                    sample_definition!("AppBarToggleButton/AppbartogglebuttonBitmapIcon.txt"),
                )
                .example(example2),
            )
            .child(
                ControlExample::new(
                    "Example3",
                    sample_definition!("AppBarToggleButton/AppbartogglebuttonFontIcon.txt"),
                )
                .example(example3),
            )
            .child(
                ControlExample::new(
                    "Example4",
                    sample_definition!("AppBarToggleButton/ThreeStateAppbartogglebuttonPath.txt"),
                )
                .example(example4),
            )
    }
}
