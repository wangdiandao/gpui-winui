//! Port of WinUI-Gallery `Samples/SplitView/SplitViewPage.xaml`.
//!
//! The page selects `DisplayMode` from its ComboBox when it loads (index 0,
//! `Inline`), and the pane starts open (`togglePaneButton.IsChecked="True"`).

use gpui::{
    AnyView, App, AppContext, Context, Entity, IntoElement, ParentElement, Render, SharedString,
    Styled, Window, div, px,
};
use gpui_winui::{
    ComboBox, ListView, SelectionMode, Slider, SnapsTo, SplitView, SplitViewDisplayMode,
    SplitViewPanePlacement, ToggleButton, ToggleSwitch, active_theme,
    icons::Glyph,
    text::{TextSpec, TypeRamp},
    theme::{Brush, keys},
};

use crate::{control_example::ControlExample, resources::named, sample_definition, symbols};

/// `NavLinks` in `SplitViewPage.xaml.cs`.
const NAV_LINKS: [(&str, Glyph); 4] = [
    ("People", symbols::People),
    ("Globe", symbols::Globe),
    ("Message", symbols::Message),
    ("Mail", symbols::Mail),
];
/// `displayModeCombobox` items, parsed with `Enum.Parse`.
const DISPLAY_MODES: [(&str, SplitViewDisplayMode); 4] = [
    ("Inline", SplitViewDisplayMode::Inline),
    ("CompactInline", SplitViewDisplayMode::CompactInline),
    ("Overlay", SplitViewDisplayMode::Overlay),
    ("CompactOverlay", SplitViewDisplayMode::CompactOverlay),
];
/// `paneBackgroundCombobox` items: the theme brush, then the `Red`, `Blue`, and
/// `Green` visual states.
const BACKGROUNDS: [&str; 4] = [
    "SystemControlBackgroundChromeMediumLowBrush",
    "Red",
    "Blue",
    "Green",
];

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| SplitViewPage {
        open: true,
        right: false,
        display_mode: 0,
        background: 0,
        open_pane_length: 256.0,
        compact_pane_length: 48.0,
        selected: None,
        content: SharedString::default(),
    })
    .into()
}

struct SplitViewPage {
    open: bool,
    /// The `Placement` toggle switch (`On` is `Right`).
    right: bool,
    display_mode: usize,
    background: usize,
    /// `openPaneLengthSlider` (`Value="256"`) and `compactPaneLengthSlider` (`"48"`).
    open_pane_length: f64,
    compact_pane_length: f64,
    selected: Option<usize>,
    /// The `content` `TextBlock`, set by `NavLinksList_ItemClick`.
    content: SharedString,
}

/// A `ComboBox` of the options pane: `Width="196"`, storing its selection with `set`.
fn option_combo(
    page: &Entity<SplitViewPage>,
    id: &'static str,
    header: &'static str,
    items: Vec<&'static str>,
    selected: usize,
    set: fn(&mut SplitViewPage, usize),
) -> ComboBox {
    let page = page.clone();
    ComboBox::new(id)
        .width(196.0)
        .header(header)
        .items(items)
        .selected_index(Some(selected))
        .on_selection_changed(move |index, _, cx| {
            if let Some(index) = index {
                page.update(cx, |page, cx| {
                    set(page, index);
                    cx.notify();
                })
            }
        })
}

/// A `Width="196"` slider with `SnapsTo="StepValues"` and `StepFrequency="8"`.
fn option_slider(
    page: &Entity<SplitViewPage>,
    id: &'static str,
    header: &'static str,
    (minimum, maximum): (f64, f64),
    value: f64,
    set: fn(&mut SplitViewPage, f64),
) -> impl IntoElement {
    let page = page.clone();
    Slider::new(id)
        .w(px(196.0))
        .header(header)
        .range(minimum, maximum)
        .snaps_to(SnapsTo::StepValues)
        .step_frequency(8.0)
        .value(value)
        .on_change(move |value, _, cx| {
            page.update(cx, |page, cx| {
                set(page, value);
                cx.notify();
            })
        })
}

impl Render for SplitViewPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = active_theme(cx).clone();
        // `BaseTextBlockStyle` has the size and weight of `BodyStrongTextBlockStyle`.
        let base = TextSpec::ramp(&theme, TypeRamp::BodyStrong);
        let body = TextSpec::ramp(&theme, TypeRamp::Body);
        let symbol = TextSpec::symbol(&theme, 20.0);
        let base_text = |text: &'static str, window: &Window| {
            // `BaseTextBlockStyle` sets `TextWrapping="Wrap"`
            // (`TextBlock_themeresources.xaml`): "SPLITVIEW CONTENT" wraps in the
            // content area that the open pane leaves.
            div()
                .font(base.font())
                .text_size(base.size)
                .line_height(base.line_height(window))
                .child(text)
        };
        let entity = cx.entity();
        let pane_background: Brush = match self.background {
            0 => theme.brush(keys::SYSTEM_CONTROL_BACKGROUND_CHROME_MEDIUM_LOW_BRUSH),
            index => named(BACKGROUNDS[index]),
        };

        // NavLinksList: LeftIconNavLinkItemTemplate, or RightIconNavLinkItemTemplate
        // when the pane is on the right (UpdateNavLinkItemLayout).
        let right = self.right;
        let selection = entity.clone();
        let click = entity.clone();
        let nav_links = ListView::new("NavLinksList", NAV_LINKS.len(), move |ix, _, _| {
            let (label, glyph) = NAV_LINKS[ix];
            let icon = div()
                .flex_none()
                .font(symbol.font())
                .text_size(symbol.size)
                .line_height(symbol.size)
                .child(glyph.char().to_string());
            let row = div().flex().flex_row().items_center();
            if right {
                row.mr(px(2.0))
                    .child(div().flex_1().mr(px(24.0)).child(label))
                    .child(icon)
                    .into_any_element()
            } else {
                row.ml(px(2.0))
                    .child(icon)
                    .child(div().flex_1().ml(px(24.0)).child(label))
                    .into_any_element()
            }
        })
        .item_label(|ix| NAV_LINKS[ix].0.into())
        .selection_mode(SelectionMode::Single)
        .selected(self.selected)
        .on_selection_changed(move |event, _, cx| {
            let selected = event.selected.first().copied();
            selection.update(cx, |page, cx| {
                page.selected = selected;
                cx.notify();
            })
        })
        .item_click_enabled(true)
        .on_item_click(move |ix, _, cx| {
            click.update(cx, |page, cx| {
                page.content = format!("{} Page", NAV_LINKS[ix].0).into();
                cx.notify();
            })
        })
        .flex_1();

        let open = entity.clone();
        let placement = entity.clone();
        let options = div()
            .flex()
            .flex_col()
            .items_start()
            .child(
                ToggleButton::new("togglePaneButton")
                    .content("IsPaneOpen")
                    .checked(self.open)
                    .on_change(move |state, _, cx| {
                        open.update(cx, |page, cx| {
                            page.open = state.is_checked();
                            cx.notify();
                        })
                    }),
            )
            .child(
                ToggleSwitch::new("PanePlacement")
                    .min_w(px(120.0))
                    .mt(px(12.0))
                    .header("Placement")
                    .off_content("Left")
                    .on_content("Right")
                    .is_on(self.right)
                    .on_change(move |on, _, cx| {
                        // PanePlacement_Toggled.
                        placement.update(cx, |page, cx| {
                            page.right = on;
                            cx.notify();
                        })
                    }),
            )
            .child(div().mt(px(4.0)).child(option_combo(
                &entity,
                "displayModeCombobox",
                "DisplayMode",
                DISPLAY_MODES.iter().map(|(name, _)| *name).collect(),
                self.display_mode,
                |page, index| page.display_mode = index,
            )))
            .child(div().mt(px(12.0)).child(option_combo(
                &entity,
                "paneBackgroundCombobox",
                "PaneBackground",
                BACKGROUNDS.to_vec(),
                self.background,
                |page, index| page.background = index,
            )))
            .child(div().mt(px(12.0)).child(option_slider(
                &entity,
                "openPaneLengthSlider",
                "OpenPaneLength",
                (128.0, 500.0),
                self.open_pane_length,
                |page, value| page.open_pane_length = value,
            )))
            .child(option_slider(
                &entity,
                "compactPaneLengthSlider",
                "CompactPaneLength",
                (24.0, 128.0),
                self.compact_pane_length,
                |page, value| page.compact_pane_length = value,
            ));

        let pane_open = entity.clone();
        div().flex().flex_col().child(
            ControlExample::new(
                "splitview-1",
                sample_definition!("SplitView/BasicSplitview.txt"),
            )
            .example(
                div().h(px(300.0)).w(px(400.0)).flex().flex_col().child(
                    SplitView::new("splitView")
                        .flex_1()
                        .max_w(px(400.0))
                        .display_mode(DISPLAY_MODES[self.display_mode].1)
                        .pane_placement(if self.right {
                            SplitViewPanePlacement::Right
                        } else {
                            SplitViewPanePlacement::Left
                        })
                        .pane_open(self.open)
                        .open_pane_length(self.open_pane_length as f32)
                        .compact_pane_length(self.compact_pane_length as f32)
                        .pane_background(pane_background)
                        .on_pane_open_change(move |open, _, cx| {
                            pane_open.update(cx, |page, cx| {
                                page.open = open;
                                cx.notify();
                            })
                        })
                        .pane(
                            div()
                                .size_full()
                                .flex()
                                .flex_col()
                                .child(base_text("PANE CONTENT", window).ml(px(60.0)).mt(px(12.0)))
                                .child(
                                    div()
                                        .mt(px(12.0))
                                        .flex_1()
                                        .flex()
                                        .flex_col()
                                        .child(nav_links),
                                ),
                        )
                        .content(
                            div()
                                .flex()
                                .flex_col()
                                .child(
                                    base_text("SPLITVIEW CONTENT", window)
                                        .ml(px(12.0))
                                        .mt(px(12.0)),
                                )
                                .child(
                                    div()
                                        .ml(px(12.0))
                                        .mt(px(12.0))
                                        .font(body.font())
                                        .text_size(body.size)
                                        .line_height(body.line_height(window))
                                        .child(self.content.clone()),
                                ),
                        ),
                ),
            )
            .options(options)
            .source(include_str!("split_view.rs")),
        )
    }
}
