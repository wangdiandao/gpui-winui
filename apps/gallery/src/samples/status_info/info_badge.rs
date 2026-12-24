//! Port of WinUI-Gallery `Samples/InfoBadge/InfoBadgePage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, SharedString, Styled,
    Window, div, px,
};
use gpui_winui::{
    Button, ComboBox, InfoBadge, InfoBadgeSeverity, NavigationView, NavigationViewItem,
    NavigationViewItemInfoBadge, NavigationViewMenuItem, NavigationViewPaneDisplayMode, NumberBox,
    SpinButtonPlacement, ToggleSwitch, ToolTip, ToolTipExt, active_theme,
    icons::{Glyph, glyphs},
    text::TextSpec,
    theme::Color,
};

use crate::{control_example::ControlExample, sample_definition, symbols};

/// `NavigationViewDisplayMode` items.
const DISPLAY_MODES: [&str; 3] = ["LeftExpanded", "LeftCompact", "Top"];
/// `InfoBadgeStyleComboBox` items.
const STYLES: [(&str, InfoBadgeSeverity); 4] = [
    ("Attention", InfoBadgeSeverity::Attention),
    ("Informational", InfoBadgeSeverity::Informational),
    ("Success", InfoBadgeSeverity::Success),
    ("Critical", InfoBadgeSeverity::Critical),
];

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| InfoBadgePage {
        value: 1,
        // InfoBadgeOpacityProperty's PropertyMetadata default is 0.0, but loading
        // `IsOn="True"` raises ToggleInfoBadgeOpacity_Toggled once, which flips it
        // to 1.0: the WinUI 3 Gallery opens with the Inbox badge visible.
        badge_opacity: 1.0,
        badge_switch: true,
        display_mode: 0,
        pane_open: true,
        selected: None,
        style: 0,
    })
    .into()
}

struct InfoBadgePage {
    value: i64,
    badge_opacity: f32,
    /// `ToggleInfoBadgeOpacity` (`IsOn="True"`).
    badge_switch: bool,
    /// `NavigationViewDisplayMode` (`SelectedValue="LeftExpanded"`).
    display_mode: usize,
    /// `nvSample1.IsPaneOpen`.
    pane_open: bool,
    selected: Option<SharedString>,
    /// `InfoBadgeStyleComboBox` (`SelectedValue="Attention"`).
    style: usize,
}

impl Render for InfoBadgePage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = active_theme(cx).clone();
        // SymbolIcon renders at 20px.
        let symbol = TextSpec::symbol(&theme, 20.0);
        let entity = cx.entity();
        let severity = STYLES[self.style].1;

        let mode = match self.display_mode {
            1 => NavigationViewPaneDisplayMode::LeftCompact,
            2 => NavigationViewPaneDisplayMode::Top,
            _ => NavigationViewPaneDisplayMode::Left,
        };
        let pane = entity.clone();
        let selection = entity.clone();
        let navigation = NavigationView::new("nvSample1")
            .pane_display_mode(mode)
            .pane_open(self.pane_open)
            .on_pane_open_change(move |open, _, cx| {
                pane.update(cx, |page, cx| {
                    page.pane_open = open;
                    cx.notify();
                })
            })
            .menu_items([
                NavigationViewMenuItem::from(
                    NavigationViewItem::new("Home", "Home").icon(symbols::Home),
                ),
                NavigationViewItem::new("Account", "Account")
                    .icon(symbols::Contact)
                    .into(),
                NavigationViewItem::new("InboxPage", "Inbox")
                    .icon(symbols::Mail)
                    .accessibility_label("Inbox, 5 notifications")
                    .info_badge(
                        NavigationViewItemInfoBadge::new(Some(5)).opacity(self.badge_opacity),
                    )
                    .into(),
            ])
            .selected(self.selected.clone())
            .on_selection_changed(move |event, _, cx| {
                let key = event.selected_key.clone();
                selection.update(cx, |page, cx| {
                    page.selected = Some(key);
                    cx.notify();
                })
            })
            .content(div().size_full());
        let toggle = entity.clone();
        let display = entity.clone();
        let style = entity.clone();

        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "infobadge-1",
                    sample_definition!("InfoBadge/InfobadgeEmbeddedNavigationview.txt"),
                )
                .stretch()
                .example(div().w_full().h(px(300.0)).child(navigation))
                .options(
                    div()
                        .w(px(160.0))
                        .flex()
                        .flex_col()
                        .child(
                            ToggleSwitch::new("ToggleInfoBadgeOpacity")
                                .header("InfoBadge Opacity")
                                .is_on(self.badge_switch)
                                .on_change(move |on, _, cx| {
                                    // ToggleInfoBadgeOpacity_Toggled flips the opacity.
                                    toggle.update(cx, |page, cx| {
                                        page.badge_switch = on;
                                        page.badge_opacity =
                                            if page.badge_opacity == 0.0 { 1.0 } else { 0.0 };
                                        cx.notify();
                                    })
                                }),
                        )
                        .child(
                            ComboBox::new("NavigationViewDisplayMode")
                                .header("Display Mode")
                                .items(DISPLAY_MODES)
                                .selected_index(Some(self.display_mode))
                                .on_selection_changed(move |index, _, cx| {
                                    if let Some(index) = index {
                                        display.update(cx, |page, cx| {
                                            // NavigationViewDisplayMode_SelectionChanged sets
                                            // PaneDisplayMode and IsPaneOpen.
                                            page.display_mode = index;
                                            page.pane_open = index != 1;
                                            cx.notify();
                                        })
                                    }
                                }),
                        ),
                )
                .source(include_str!("info_badge.rs")),
            )
            .child(
                ControlExample::new(
                    "infobadge-2",
                    sample_definition!("InfoBadge/DifferentInfobadgeStyles.txt"),
                )
                .stretch()
                .example(
                    div()
                        .flex()
                        .flex_row()
                        .justify_center()
                        .items_center()
                        .gap(px(20.0))
                        .child(
                            InfoBadge::new("infoBadge2")
                                .severity(severity)
                                .severity_icon(),
                        )
                        .child(
                            InfoBadge::new("infoBadge3")
                                .severity(severity)
                                .value(Some(10)),
                        )
                        .child(InfoBadge::new("infoBadge4").severity(severity)),
                )
                .options(
                    div().w(px(160.0)).child(
                        ComboBox::new("InfoBadgeStyleComboBox")
                            .header("Styles")
                            .items(STYLES.map(|(name, _)| name))
                            .selected_index(Some(self.style))
                            .on_selection_changed(move |index, _, cx| {
                                // InfoBadgeStyleComboBox_SelectionChanged swaps the three styles.
                                if let Some(index) = index {
                                    style.update(cx, |page, cx| {
                                        page.style = index;
                                        cx.notify();
                                    })
                                }
                            }),
                    ),
                ),
            )
            .child(
                ControlExample::new(
                    "infobadge-3",
                    sample_definition!("InfoBadge/PlacingInfobadgeInsideAnother.txt"),
                )
                .stretch()
                .example(
                    div().flex().flex_row().justify_center().child(
                        Button::new("Example3Button")
                            .accessibility_label("Example3Button")
                            .padding(Default::default())
                            .w(px(200.0))
                            .h(px(60.0))
                            .content(
                                div()
                                    .relative()
                                    .size_full()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(
                                        div()
                                            .font(symbol.font())
                                            .text_size(symbol.size)
                                            .child(glyphs::SYNC.char().to_string()),
                                    )
                                    .child(
                                        div().absolute().top_0().right_0().child(
                                            InfoBadge::new("refresh-badge")
                                                // Background="#C42B1C" in the sample.
                                                .background(Color::from_argb(0xFFC4_2B1C))
                                                .icon(Glyph::new('\u{F13C}')),
                                        ),
                                    )
                                    .into_any_element(),
                            )
                            .tool_tip("Example3Button-tooltip", ToolTip::new("Refresh required")),
                    ),
                ),
            )
            .child(
                ControlExample::new(
                    "infobadge-4",
                    sample_definition!("InfoBadge/InfobadgeDynamicValue.txt"),
                )
                .stretch()
                .example(div().flex().flex_row().justify_center().child(
                    InfoBadge::new("DynamicInfoBadge").value(u32::try_from(self.value).ok()),
                ))
                .options({
                    let entity = cx.entity();
                    div().w(px(160.0)).child(
                        NumberBox::new("ValueNumberBox")
                            .header("InfoBadge Value")
                            .minimum(-1.0)
                            .spin_button_placement(SpinButtonPlacement::Inline)
                            .value(self.value as f64)
                            .on_value_changed(move |value, _, cx| {
                                // ValueNumberBox_ValueChanged: values below -1 are ignored.
                                if value >= -1.0 {
                                    entity.update(cx, |page, cx| {
                                        page.value = value as i64;
                                        cx.notify();
                                    })
                                }
                            }),
                    )
                }),
            )
    }
}
