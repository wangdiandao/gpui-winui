//! Port of WinUI-Gallery `Samples/WrapPanel/WrapPanelPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{
    Border, Orientation, RadioButtons, Slider, SnapsTo, ToggleSwitch, WrapPanel,
    WrapPanelItemsStretch, active_theme,
    paint::hsla,
    theme::{Brush, Theme, Thickness, keys},
};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| WrapPanelPage {
        vertical: false,
        item_spacing: 8.0,
        line_spacing: 8.0,
        padding: 12.0,
        stretch_last: true,
    })
    .into()
}

/// `OrientationGroup` ("Horizontal" is checked), the spacing and padding sliders
/// (`Value="8"`, `"8"`, `"12"`), and `StretchLastItemToggle` (`IsOn="True"`).
struct WrapPanelPage {
    vertical: bool,
    item_spacing: f64,
    line_spacing: f64,
    padding: f64,
    stretch_last: bool,
}

/// A `SnapsTo="Ticks"` slider from 0 to 24 in steps of 2.
fn spacing_slider(
    page: &gpui::Entity<WrapPanelPage>,
    id: &'static str,
    header: &'static str,
    value: f64,
    set: fn(&mut WrapPanelPage, f64),
) -> Slider {
    let page = page.clone();
    Slider::new(id)
        .header(header)
        .range(0.0, 24.0)
        .snaps_to(SnapsTo::Ticks)
        .step_frequency(2.0)
        .tick_frequency(2.0)
        .value(value)
        .on_change(move |value, _, cx| {
            page.update(cx, |page, cx| {
                set(page, value);
                cx.notify();
            })
        })
}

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
        let entity = cx.entity();
        let basic = WrapPanel::new()
            .orientation(if self.vertical {
                Orientation::Vertical
            } else {
                Orientation::Horizontal
            })
            .item_spacing(self.item_spacing as f32)
            .line_spacing(self.line_spacing as f32)
            .padding(Thickness::uniform(self.padding as f32))
            .children(items.map(|(min_width, text)| {
                item(&theme, fill.clone()).min_w(px(min_width)).child(text)
            }));
        let stretch = WrapPanel::new()
            .item_spacing(8.0)
            // StretchLastItemToggle_Toggled.
            .items_stretch(if self.stretch_last {
                WrapPanelItemsStretch::Last
            } else {
                WrapPanelItemsStretch::None
            })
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
                // OrientationGroup_SelectionChanged: LayoutHost.Height is 360 when
                // vertical, 200 otherwise.
                // LayoutHost keeps the default `VerticalAlignment="Stretch"`, so its
                // fixed Height is centered in the taller example area.
                .example(
                    div().flex_1().flex().flex_col().justify_center().child(
                        host(&theme)
                            .h(px(if self.vertical { 360.0 } else { 200.0 }))
                            .child(basic),
                    ),
                )
                .options({
                    let orientation = entity.clone();
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(12.0))
                        .child(
                            RadioButtons::new("OrientationGroup")
                                .header("Orientation")
                                .items(["Horizontal", "Vertical"])
                                .selected_index(Some(usize::from(self.vertical)))
                                .on_change(move |index, _, cx| {
                                    orientation.update(cx, |page, cx| {
                                        page.vertical = index == 1;
                                        cx.notify();
                                    })
                                }),
                        )
                        .child(spacing_slider(
                            &entity,
                            "ItemSpacingSlider",
                            "Item spacing",
                            self.item_spacing,
                            |page, value| page.item_spacing = value,
                        ))
                        .child(spacing_slider(
                            &entity,
                            "LineSpacingSlider",
                            "Line spacing",
                            self.line_spacing,
                            |page, value| page.line_spacing = value,
                        ))
                        .child(spacing_slider(
                            &entity,
                            "PaddingSlider",
                            "Padding",
                            self.padding,
                            |page, value| page.padding = value,
                        ))
                })
                .source(include_str!("wrap_panel.rs")),
            )
            .child(
                ControlExample::new(
                    "wrappanel-2",
                    sample_definition!("WrapPanel/WrapPanelItemsStretch.txt"),
                )
                .example(host(&theme).child(stretch))
                .options({
                    let entity = entity.clone();
                    ToggleSwitch::new("StretchLastItemToggle")
                        .accessibility_label("Stretch final item")
                        .header("ItemsStretch")
                        .off_content("None")
                        .on_content("Last")
                        .is_on(self.stretch_last)
                        .on_change(move |on, _, cx| {
                            entity.update(cx, |page, cx| {
                                page.stretch_last = on;
                                cx.notify();
                            })
                        })
                })
                .source(include_str!("wrap_panel.rs")),
            )
    }
}
