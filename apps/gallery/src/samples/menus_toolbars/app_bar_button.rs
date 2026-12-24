//! Port of WinUI-Gallery `Samples/AppBarButton/AppBarButtonPage.xaml`.

use std::path::Path;

use gpui::{
    AnyView, App, AppContext, Context, Entity, IntoElement, ParentElement, Render, SharedString,
    Styled, Window, div, px,
};
use gpui_winui::{
    AppBarButton, AppBarIcon, BitmapIcon, Flyout, KeyboardAccelerator, TextBox, icons::glyphs,
};

use crate::{catalog::GALLERY_ROOT, control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| AppBarButtonPage {
        outputs: Default::default(),
    })
    .into()
}

struct AppBarButtonPage {
    outputs: [SharedString; 5],
}

/// `BitmapIcon UriSource="ms-appx:///Assets/SampleMedia/Slices2.png"`.
pub(super) fn slices_icon() -> AppBarIcon {
    AppBarIcon::Element(
        BitmapIcon::monochrome(Path::new(GALLERY_ROOT).join("Assets/SampleMedia/Slices2.png"))
            .h(px(16.0))
            .into_any_element(),
    )
}

/// `FontIcon FontFamily="Candara" Glyph="&#x03A3;"`.
pub(super) fn sigma_icon() -> AppBarIcon {
    AppBarIcon::Font {
        glyph: "\u{03A3}".into(),
        family: "Candara".into(),
    }
}

/// A horizontal `StackPanel` with the button and its output `TextBlock`
/// (`Margin="8,0,0,0" VerticalAlignment="Center"`).
pub(super) fn with_output(button: impl IntoElement, output: SharedString) -> impl IntoElement {
    div()
        .flex()
        .flex_row()
        .items_center()
        .child(button)
        .child(div().ml(px(8.0)).child(output))
}

fn clicked(
    entity: &Entity<AppBarButtonPage>,
    index: usize,
    name: &'static str,
) -> impl Fn(&mut Window, &mut App) + 'static {
    let entity = entity.clone();
    move |_, cx| {
        entity.update(cx, |page, cx| {
            page.outputs[index] = format!("You clicked: {name}").into();
            cx.notify();
        })
    }
}

impl Render for AppBarButtonPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let example1 = with_output(
            AppBarButton::new("Button1")
                .icon(glyphs::LIKE)
                .label("SymbolIcon")
                .on_click(clicked(&entity, 0, "Button1")),
            self.outputs[0].clone(),
        );
        let example2 = with_output(
            AppBarButton::new("Button2")
                .icon(slices_icon())
                .label("BitmapIcon")
                .on_click(clicked(&entity, 1, "Button2")),
            self.outputs[1].clone(),
        );
        let example3 = with_output(
            AppBarButton::new("Button3")
                .icon(sigma_icon())
                .label("FontIcon")
                .on_click(clicked(&entity, 2, "Button3")),
            self.outputs[2].clone(),
        );
        // `AppBarButton.Content` holds a `PathIcon`; the template presents only
        // `Icon`, so the button shows its label alone.
        let example4 = with_output(
            AppBarButton::new("Button4")
                .label("PathIcon")
                .on_click(clicked(&entity, 3, "Button4")),
            self.outputs[3].clone(),
        );
        let example5 = with_output(
            AppBarButton::new("Button5")
                .icon(glyphs::SAVE)
                .label("Save")
                .keyboard_accelerator(KeyboardAccelerator::control("S"))
                .on_click(clicked(&entity, 4, "Button5")),
            self.outputs[4].clone(),
        );
        let example6 = div().flex().flex_row().child(
            AppBarButton::new("EditButton")
                .icon(glyphs::EDIT)
                .label("Edit")
                .flyout(Flyout::new("EditFlyout").content(|_, _, _| {
                    TextBox::new("EditFlyoutText")
                        .min_width(240.0)
                        .placeholder("Input text here")
                })),
        );

        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "Example1",
                    sample_definition!("AppBarButton/AppbarbuttonSymbolIcon.txt"),
                )
                .example(example1)
                .source(include_str!("app_bar_button.rs")),
            )
            .child(
                ControlExample::new(
                    "Example2",
                    sample_definition!("AppBarButton/AppbarbuttonBitmapIcon.txt"),
                )
                .example(example2),
            )
            .child(
                ControlExample::new(
                    "Example3",
                    sample_definition!("AppBarButton/AppbarbuttonFontIcon.txt"),
                )
                .example(example3),
            )
            .child(
                ControlExample::new(
                    "Example4",
                    sample_definition!("AppBarButton/AppbarbuttonPathIcon.txt"),
                )
                .example(example4),
            )
            .child(
                ControlExample::new(
                    "Example5",
                    sample_definition!("AppBarButton/AppbarbuttonKeyboardaccelerator.txt"),
                )
                .example(example5),
            )
            .child(
                ControlExample::new(
                    "Example6",
                    sample_definition!("AppBarButton/AppbarbuttonOpensFlyoutContaining.txt"),
                )
                .example(example6),
            )
    }
}
