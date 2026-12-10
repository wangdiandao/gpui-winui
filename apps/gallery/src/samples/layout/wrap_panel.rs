//! Port of WinUI-Gallery `Samples/WrapPanel/WrapPanelPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{
    Border, WrapPanel, WrapPanelItemsStretch, active_theme,
    paint::hsla,
    theme::{Brush, Theme, Thickness, keys},
};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| WrapPanelPage).into()
}

struct WrapPanelPage;

/// The item `Border`: `Padding="12,8"`, control fill and stroke, `ControlCornerRadius`.
fn item(theme: &Theme, background: Brush) -> Border {
    Border::new()
        .padding(Thickness::new(12.0, 8.0, 12.0, 8.0))
        .background(background)
        .border_brush(theme.brush(keys::CONTROL_STROKE_COLOR_DEFAULT_BRUSH))
        .border_thickness(Thickness::uniform(1.0))
        .corner_radius(theme.corner_radius(keys::CONTROL_CORNER_RADIUS))
}

/// The host `Border` around each panel.
fn host(theme: &Theme) -> Border {
    Border::new()
        .w(px(360.0))
        .background(theme.brush(keys::CARD_BACKGROUND_FILL_COLOR_SECONDARY_BRUSH))
        .border_brush(theme.brush(keys::CARD_STROKE_COLOR_DEFAULT_BRUSH))
        .border_thickness(Thickness::uniform(1.0))
        .corner_radius(theme.corner_radius(keys::CONTROL_CORNER_RADIUS))
}

impl Render for WrapPanelPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = active_theme(cx).clone();
        let fill = theme.brush(keys::CONTROL_FILL_COLOR_DEFAULT_BRUSH);
        let items = [
            (72.0, "Alpha"),
            (112.0, "Beta item"),
            (88.0, "Gamma"),
            (128.0, "Delta item"),
            (80.0, "Epsilon"),
            (104.0, "Zeta item"),
            (76.0, "Eta"),
            (120.0, "Theta item"),
            (92.0, "Iota"),
            (132.0, "Kappa item"),
        ];
        let basic = WrapPanel::new()
            .item_spacing(8.0)
            .line_spacing(8.0)
            .padding(Thickness::uniform(12.0))
            .children(items.map(|(min_width, text)| {
                item(&theme, fill.clone()).min_w(px(min_width)).child(text)
            }));
        let stretch = WrapPanel::new()
            .item_spacing(8.0)
            .items_stretch(WrapPanelItemsStretch::Last)
            .padding(Thickness::uniform(12.0))
            .children(
                ["One", "Two", "Three", "Four", "Five"]
                    .map(|text| item(&theme, fill.clone()).w(px(72.0)).child(text)),
            )
            .child(
                item(&theme, theme.brush(keys::ACCENT_FILL_COLOR_DEFAULT_BRUSH)).child(
                    div()
                        .text_color(hsla(
                            theme.color(keys::TEXT_ON_ACCENT_FILL_COLOR_PRIMARY_BRUSH),
                        ))
                        .child("Final item"),
                ),
            );
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "wrappanel-1",
                    sample_definition!("WrapPanel/WrapPanelBasic.txt"),
                )
                .example(host(&theme).h(px(200.0)).child(basic))
                .source(include_str!("wrap_panel.rs")),
            )
            .child(
                ControlExample::new(
                    "wrappanel-2",
                    sample_definition!("WrapPanel/WrapPanelItemsStretch.txt"),
                )
                .example(host(&theme).child(stretch))
                .source(include_str!("wrap_panel.rs")),
            )
    }
}
