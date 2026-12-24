//! Port of WinUI-Gallery `Samples/NavigationView/NavigationViewPage.xaml(.cs)`.

use gpui::{
    AnyElement, AnyView, App, AppContext, Context, ElementId, Entity, IntoElement, ParentElement,
    Render, SharedString, Styled, Window, div, px,
};
use gpui_winui::{
    CheckBox, HyperlinkButton, NavigationView, NavigationViewBackButtonVisible, NavigationViewItem,
    NavigationViewMenuItem, NavigationViewPaneDisplayMode, NavigationViewSelectionChanged,
    RadioButton, RadioButtons, TextBox, ToggleState,
};

use crate::{
    control_example::ControlExample,
    page_frame::{NavigationTransition, PageFrame},
    sample_definition, sample_pages, symbols,
};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| NavigationViewPage::new()).into()
}

/// One sample's selection, `Header`, and `Frame`.
struct Sample {
    selected: SharedString,
    header: Option<SharedString>,
    frame: PageFrame<SharedString>,
}

impl Sample {
    fn new(selected: &str, header: Option<&str>) -> Self {
        Self {
            selected: selected.to_owned().into(),
            header: header.map(|h| h.to_owned().into()),
            frame: PageFrame::new(),
        }
    }

    /// A sample whose handler navigates with `RecommendedNavigationTransitionInfo`,
    /// which also plays for the first page.
    fn recommended(mut self) -> Self {
        self.frame = PageFrame::entering(NavigationTransition::Entrance);
        self
    }

    /// Selects `key` and navigates the frame to its page.
    fn navigate(&mut self, key: SharedString, transition: NavigationTransition, cx: &App) {
        // Without a selection the frame has no page yet.
        if !self.selected.is_empty() {
            self.frame
                .navigate(self.selected.clone(), transition, false, cx);
        }
        self.selected = key;
    }
}

struct NavigationViewPage {
    /// `nvSample5`, `nvSample6`, `nvSample2`, `nvSample7`, `nvSample4`,
    /// `nvSample9`, `nvSample8`, and `nvSample`.
    samples: [Sample; 8],
    /// nvSample9's "Pane position:" (`SelectedIndex="0"`: Left mode).
    footer_top: bool,
    /// nvSample8's "PanePosition:" radio buttons: Left, Top, or LeftCompact.
    hierarchy_mode: usize,
    /// nvSample's options.
    api: ApiOptions,
}

/// The options of the API example, at their XAML values.
struct ApiOptions {
    settings_visible: bool,
    back_visible: bool,
    back_enabled: bool,
    auto_suggest_box: bool,
    always_show_header: bool,
    pane_title: SharedString,
    pane_custom_content: bool,
    pane_footer: bool,
    top: bool,
    selection_follows_focus: bool,
    suppress_item2: bool,
}

impl Default for ApiOptions {
    fn default() -> Self {
        Self {
            settings_visible: true,
            back_visible: true,
            back_enabled: false,
            auto_suggest_box: true,
            always_show_header: true,
            pane_title: "Pane Title".into(),
            pane_custom_content: false,
            pane_footer: false,
            top: false,
            selection_follows_focus: false,
            suppress_item2: false,
        }
    }
}

/// An options check box that stores its state with `set`.
fn check(
    page: &Entity<NavigationViewPage>,
    id: &'static str,
    content: &'static str,
    checked: bool,
    set: fn(&mut ApiOptions, bool),
) -> CheckBox {
    let page = page.clone();
    CheckBox::new(id)
        .content(content)
        .checked(checked)
        .on_change(move |state: ToggleState, _, cx| {
            page.update(cx, |page, cx| {
                set(&mut page.api, state.is_checked());
                cx.notify();
            })
        })
}

/// A `TextBlock Margin="0,12,0,0"` label in the options.
fn option_label(text: &'static str) -> impl IntoElement {
    div().mt(px(12.0)).child(text)
}

/// A menu item whose key is its content and whose `Tag` names a sample page.
struct Entry {
    content: &'static str,
    tag: &'static str,
}

const fn entry(content: &'static str, tag: &'static str) -> Entry {
    Entry { content, tag }
}

const DEFAULT_ITEMS: [Entry; 4] = [
    entry("Menu Item1", "SamplePage1"),
    entry("Menu Item2", "SamplePage2"),
    entry("Menu Item3", "SamplePage3"),
    entry("Menu Item4", "SamplePage4"),
];
const TOP_ITEMS: [Entry; 4] = [
    entry("Menu Item1", "SamplePage1"),
    entry("Menu Item2", "SamplePage2"),
    entry("Menu Item3", "SamplePage3"),
    entry("Menu Item4", "SamplePage3"),
];
const TAB_ITEMS: [Entry; 4] = [
    entry("Item1", "SamplePage1"),
    entry("Item2", "SamplePage2"),
    entry("Item3", "SamplePage3"),
    entry("Item4", "SamplePage4"),
];
const FOOTER_SAMPLE: [Entry; 6] = [
    entry("Browse", "SamplePage1"),
    entry("Track an Order", "SamplePage2"),
    entry("Order History", "SamplePage3"),
    entry("Account", "SamplePage4"),
    entry("Your Cart", "SamplePage5"),
    entry("Help", "SamplePage5"),
];
const HIERARCHY: [Entry; 6] = [
    entry("Home", "SamplePage1"),
    entry("Account", "SamplePage2"),
    entry("Mail", "SamplePage3"),
    entry("Calendar", "SamplePage4"),
    entry("Create new", "SamplePage5"),
    entry("Upload file", "SamplePage6"),
];
const API_ITEMS: [Entry; 3] = [
    entry("Menu Item1", "SamplePage1"),
    entry("Menu Item2", "SamplePage2"),
    entry("Menu Item3", "SamplePage3"),
];

/// The sample page number a tag names (`SamplePageN`).
fn page_number(entries: &[Entry], key: &str) -> usize {
    entries
        .iter()
        .find(|e| e.content == key)
        .and_then(|e| e.tag.chars().last())
        .and_then(|c| c.to_digit(10))
        .unwrap_or(1) as usize
}

/// `RecommendedNavigationTransitionInfo`: a top pane slides toward the selected item
/// (the settings item follows the others), other panes use the default.
fn recommended_transition(
    entries: &[Entry],
    from: &str,
    to: &str,
    top: bool,
) -> NavigationTransition {
    let position = |key: &str| {
        entries
            .iter()
            .position(|e| e.content == key)
            .unwrap_or(entries.len())
    };
    if top {
        NavigationTransition::slide(position(from), position(to))
    } else {
        NavigationTransition::Entrance
    }
}

impl NavigationViewPage {
    fn new() -> Self {
        // The constructor selects the first item of each sample, which raises
        // `SelectionChanged` and sets the header where the handler does.
        Self {
            samples: [
                Sample::new("Menu Item1", Some("Sample Page 1")),
                Sample::new("Menu Item1", Some("This is Header Text")),
                Sample::new("Menu Item1", None),
                Sample::new("Item1", None).recommended(),
                Sample::new("Category 1", Some("Sample Page 1")),
                Sample::new("Browse", Some("This is Header Text")).recommended(),
                Sample::new("Home", Some("Sample Page 1")),
                Sample::new("", Some("Header")),
            ],
            footer_top: false,
            hierarchy_mode: 0,
            api: ApiOptions::default(),
        }
    }
}

fn item(content: &'static str, icon: Option<gpui_winui::icons::Glyph>) -> NavigationViewItem {
    let item = NavigationViewItem::new(content, content);
    match icon {
        Some(glyph) => item.icon(glyph),
        None => item,
    }
}

/// A `TextBlock` with `Margin="0,0,0,12"` and `TextWrapping="WrapWholeWords"`.
fn description(text: &'static str) -> impl IntoElement {
    div().mb(px(12.0)).child(text)
}

/// The `Frame` of a sample: the selected item's page.
fn frame(
    id: &'static str,
    entries: &[Entry],
    sample: &Sample,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let fill = || div().flex_1().min_h_0().flex().flex_col();
    fill().overflow_hidden().child(sample.frame.render(
        &sample.selected,
        fill(),
        window,
        cx,
        |selected, window, cx| sample_page(id, entries, selected, window, cx),
    ))
}

fn sample_page(
    id: &'static str,
    entries: &[Entry],
    selected: &SharedString,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    if selected.as_ref() == gpui_winui::SETTINGS_ITEM_KEY {
        return sample_pages::settings_page(window, cx);
    }
    if selected.is_empty() {
        return div().into_any_element();
    }
    sample_pages::sample_page(
        page_number(entries, selected),
        ElementId::from(SharedString::from(format!("{id}-{selected}"))),
        window,
        cx,
    )
}

/// The `SelectionChanged` handler of sample `index`; `header` sets
/// `"Sample Page " + last character of the tag`.
fn on_selection(
    page: &Entity<NavigationViewPage>,
    index: usize,
    entries: &'static [Entry],
    header: bool,
) -> impl Fn(&NavigationViewSelectionChanged, &mut Window, &mut App) + 'static {
    let page = page.clone();
    move |event, _, cx| {
        let key = event.selected_key.clone();
        page.update(cx, |page, cx| {
            // `NavigationView_SelectionChanged7` (except for the settings page) and `9`
            // pass the recommended transition.
            let top = match index {
                3 => !event.is_settings_selected,
                5 => page.footer_top,
                _ => false,
            };
            let sample = &mut page.samples[index];
            let transition = recommended_transition(entries, &sample.selected, &key, top);
            if header && !event.is_settings_selected {
                sample.header = Some(format!("Sample Page {}", page_number(entries, &key)).into());
            }
            sample.navigate(key, transition, cx);
            cx.notify();
        });
    }
}

impl NavigationViewPage {
    /// The API example's options pane.
    fn api_options(&self, entity: &Entity<Self>) -> impl IntoElement {
        let o = &self.api;
        let header_page = entity.clone();
        let title_page = entity.clone();
        let left_page = entity.clone();
        let top_page = entity.clone();
        div()
            .flex()
            .flex_col()
            .items_start()
            .child(check(
                entity,
                "settingsCheck",
                "Settings item visible",
                o.settings_visible,
                |o, v| o.settings_visible = v,
            ))
            .child(check(
                entity,
                "visibleCheck",
                "Back button visible",
                o.back_visible,
                |o, v| o.back_visible = v,
            ))
            .child(check(
                entity,
                "enableCheck",
                "Back button enabled",
                o.back_enabled,
                |o, v| o.back_enabled = v,
            ))
            .child(check(
                entity,
                "autoSuggestCheck",
                "AutoSuggestBox visible",
                o.auto_suggest_box,
                |o, v| o.auto_suggest_box = v,
            ))
            .child(option_label("Header:"))
            .child(
                TextBox::new("headerText")
                    .accessibility_label("Header property")
                    .text(self.samples[7].header.clone().unwrap_or_default())
                    .on_text_changed(move |text, _, cx| {
                        let text = text.clone();
                        header_page.update(cx, |page, cx| {
                            page.samples[7].header = Some(text);
                            cx.notify();
                        })
                    }),
            )
            .child(check(
                entity,
                "headerCheck",
                "Always show header",
                o.always_show_header,
                |o, v| o.always_show_header = v,
            ))
            .child(option_label("PaneTitle:"))
            .child(
                TextBox::new("paneText")
                    .accessibility_label("PaneTitle property")
                    .text(o.pane_title.clone())
                    .on_text_changed(move |text, _, cx| {
                        let text = text.clone();
                        title_page.update(cx, |page, cx| {
                            page.api.pane_title = text;
                            cx.notify();
                        })
                    }),
            )
            .child(check(
                entity,
                "panemc_Check",
                "PaneCustomContent visible",
                o.pane_custom_content,
                |o, v| o.pane_custom_content = v,
            ))
            .child(check(
                entity,
                "paneFooterCheck",
                "PaneFooter visible",
                o.pane_footer,
                |o, v| o.pane_footer = v,
            ))
            .child(option_label("PanePosition:"))
            .child(
                RadioButton::new("nvSampleLeft")
                    .content("Left")
                    .checked(!o.top)
                    .on_change(move |checked, _, cx| {
                        if checked {
                            left_page.update(cx, |page, cx| {
                                page.api.top = false;
                                cx.notify();
                            })
                        }
                    }),
            )
            .child(
                RadioButton::new("nvSampleTop")
                    .mb(px(12.0))
                    .content("Top")
                    .checked(o.top)
                    .on_change(move |checked, _, cx| {
                        if checked {
                            top_page.update(cx, |page, cx| {
                                page.api.top = true;
                                cx.notify();
                            })
                        }
                    }),
            )
            .child(check(
                entity,
                "sffCheck",
                "Keyboard SelectionFollowsFocus",
                o.selection_follows_focus,
                |o, v| o.selection_follows_focus = v,
            ))
            .child(check(
                entity,
                "suppressselectionCheck_Checked",
                "Selection of Menu Item2 suppressed",
                o.suppress_item2,
                |o, v| o.suppress_item2 = v,
            ))
    }
}

/// `Height="460"`, stretched across the example (`HorizontalContentAlignment="Stretch"`).
fn host(view: NavigationView, height: f32) -> impl IntoElement {
    div().w_full().h(px(height)).child(view)
}

impl Render for NavigationViewPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let s = &self.samples;

        // nvSample5: default PaneDisplayMode.
        let sample5 = NavigationView::new("nvSample5")
            .pane_display_mode(NavigationViewPaneDisplayMode::Auto)
            .menu_items([
                item("Menu Item1", Some(symbols::Play)),
                item("Menu Item2", Some(symbols::Save)),
                item("Menu Item3", Some(symbols::Refresh)),
                item("Menu Item4", Some(symbols::Download)),
            ])
            .selected(Some(s[0].selected.clone()))
            .on_selection_changed(on_selection(&entity, 0, &DEFAULT_ITEMS, true))
            .content(frame("contentFrame5", &DEFAULT_ITEMS, &s[0], window, cx));
        let sample5 = match &s[0].header {
            Some(header) => sample5.header(header.clone()),
            None => sample5,
        };

        // nvSample6: Top.
        let sample6 = NavigationView::new("nvSample6")
            .header(s[1].header.clone().unwrap_or_default())
            .pane_display_mode(NavigationViewPaneDisplayMode::Top)
            .menu_items(TOP_ITEMS.iter().map(|e| item(e.content, None)))
            .selected(Some(s[1].selected.clone()))
            .on_selection_changed(on_selection(&entity, 1, &TOP_ITEMS, false))
            .content(frame("contentFrame6", &TOP_ITEMS, &s[1], window, cx));

        // nvSample2: Auto, switched to Top by an `AdaptiveTrigger` at
        // `MinWindowWidth="{x:Bind nvSample2.CompactModeThresholdWidth}"` (641).
        let wide = f32::from(window.viewport_size().width) >= 641.0;
        let sample2 = NavigationView::new("nvSample2")
            .pane_display_mode(if wide {
                NavigationViewPaneDisplayMode::Top
            } else {
                NavigationViewPaneDisplayMode::Auto
            })
            .menu_items(DEFAULT_ITEMS.iter().map(|e| item(e.content, None)))
            .selected(Some(s[2].selected.clone()))
            .on_selection_changed(on_selection(&entity, 2, &DEFAULT_ITEMS, false))
            .content(frame("contentFrame2", &DEFAULT_ITEMS, &s[2], window, cx));

        // nvSample7: tabs pattern.
        let sample7 = NavigationView::new("nvSample7")
            .back_button_visible(gpui_winui::NavigationViewBackButtonVisible::Collapsed)
            .pane_display_mode(NavigationViewPaneDisplayMode::Top)
            .selection_follows_focus(true)
            .menu_items(TAB_ITEMS.iter().map(|e| item(e.content, None)))
            .selected(Some(s[3].selected.clone()))
            .on_selection_changed(on_selection(&entity, 3, &TAB_ITEMS, false))
            .content(frame("contentFrame7", &TAB_ITEMS, &s[3], window, cx));

        // nvSample4: data binding with `MenuItemTemplateSelector`.
        const CATEGORIES: [Entry; 4] = [
            entry("Category 1", "SamplePage1"),
            entry("Category 2", "SamplePage1"),
            entry("Category 3", "SamplePage1"),
            entry("Category 4", "SamplePage1"),
        ];
        let category = |name: &'static str, glyph, tooltip: &'static str| {
            NavigationViewMenuItem::from(item(name, Some(glyph)).tool_tip(tooltip))
        };
        let index4 = 4;
        let page4 = entity.clone();
        let sample4 = NavigationView::new("nvSample4")
            .menu_items([
                category("Category 1", symbols::Home, "This is category 1"),
                category("Category 2", symbols::Keyboard, "This is category 2"),
                NavigationViewMenuItem::separator(),
                NavigationViewMenuItem::header("More categories"),
                category("Category 3", symbols::Library, "This is category 3"),
                category("Category 4", symbols::Mail, "This is category 4"),
            ])
            .selected(Some(s[4].selected.clone()))
            .on_selection_changed(move |event, _, cx| {
                let key = event.selected_key.clone();
                page4.update(cx, |page, cx| {
                    let sample = &mut page.samples[index4];
                    if !event.is_settings_selected {
                        let last = key.chars().last().unwrap_or('1');
                        sample.header = Some(format!("Sample Page {last}").into());
                    }
                    sample.navigate(key, NavigationTransition::Entrance, cx);
                    cx.notify();
                })
            })
            .content(frame("contentFrame4", &CATEGORIES, &s[4], window, cx));
        let sample4 = match &s[4].header {
            Some(header) => sample4.header(header.clone()),
            None => sample4,
        };

        // nvSample9: footer menu items.
        let sample9 = NavigationView::new("nvSample9")
            .header(s[5].header.clone().unwrap_or_default())
            .settings_visible(false)
            // panePositionLeft_Checked / panePositionTop_Checked.
            .pane_display_mode(if self.footer_top {
                NavigationViewPaneDisplayMode::Top
            } else {
                NavigationViewPaneDisplayMode::Left
            })
            .pane_open(!self.footer_top)
            .menu_items([
                item("Browse", Some(symbols::Library)),
                item("Track an Order", Some(symbols::Map)),
                item("Order History", Some(symbols::Tag)),
            ])
            .footer_menu_items([
                item("Account", Some(symbols::Contact)),
                item("Your Cart", Some(symbols::Shop)),
                item("Help", Some(symbols::Help)),
            ])
            .selected(Some(s[5].selected.clone()))
            .on_selection_changed(on_selection(&entity, 5, &FOOTER_SAMPLE, false))
            .content(frame("contentFrame9", &FOOTER_SAMPLE, &s[5], window, cx));

        // nvSample8: hierarchy.
        let sample8 = NavigationView::new("nvSample8")
            .pane_display_mode(match self.hierarchy_mode {
                1 => NavigationViewPaneDisplayMode::Top,
                2 => NavigationViewPaneDisplayMode::LeftCompact,
                _ => NavigationViewPaneDisplayMode::Left,
            })
            .pane_open(self.hierarchy_mode == 0)
            .menu_items([
                item("Home", Some(symbols::Home)).tool_tip("Home"),
                item("Account", Some(symbols::Contact))
                    .tool_tip("Account")
                    .children([
                        item("Mail", Some(symbols::Mail)).tool_tip("Mail").into(),
                        item("Calendar", Some(symbols::Calendar))
                            .tool_tip("Calendar")
                            .into(),
                    ]),
                item("Document options", Some(symbols::Page2))
                    .selects_on_invoked(false)
                    .tool_tip("Document options")
                    .children([
                        item("Create new", Some(symbols::NewFolder))
                            .tool_tip("Create new")
                            .into(),
                        item("Upload file", Some(symbols::OpenLocal))
                            .tool_tip("Upload file")
                            .into(),
                    ]),
            ])
            .selected(Some(s[6].selected.clone()))
            .on_selection_changed(on_selection(&entity, 6, &HIERARCHY, true))
            .content(frame("contentFrame8", &HIERARCHY, &s[6], window, cx));
        let sample8 = match &s[6].header {
            Some(header) => sample8.header(header.clone()),
            None => sample8,
        };

        // nvSample: API actions driven by the options.
        let o = &self.api;
        let mut api = NavigationView::new("nvSample")
            .expanded_mode_threshold_width(500.0)
            // Header and PaneTitle are bound TwoWay to headerText and paneText.
            .header(s[7].header.clone().unwrap_or_default())
            .always_show_header(o.always_show_header)
            .settings_visible(o.settings_visible)
            .back_button_visible(if o.back_visible {
                NavigationViewBackButtonVisible::Visible
            } else {
                NavigationViewBackButtonVisible::Collapsed
            })
            .back_enabled(o.back_enabled)
            .selection_follows_focus(o.selection_follows_focus)
            .pane_display_mode(if o.top {
                NavigationViewPaneDisplayMode::Top
            } else {
                NavigationViewPaneDisplayMode::Left
            })
            .pane_open(!o.top)
            .pane_title(o.pane_title.clone())
            .menu_items([
                NavigationViewMenuItem::from(item("Menu Item1", Some(symbols::Play))),
                NavigationViewMenuItem::header("Actions"),
                // suppressselectionCheck_Checked_Click: SelectsOnInvoked.
                item("Menu Item2", Some(symbols::Save))
                    .selects_on_invoked(!o.suppress_item2)
                    .into(),
                item("Menu Item3", Some(symbols::Refresh)).into(),
            ]);
        if o.auto_suggest_box {
            api = api.auto_suggest_box(
                gpui_winui::AutoSuggestBox::new("nvSampleSearch")
                    .accessibility_label("Search")
                    .query_icon(symbols::Find),
            );
        }
        if o.pane_custom_content {
            // PaneHyperlink: Margin="12,0".
            api = api.pane_custom_content(
                div()
                    .mx(px(12.0))
                    .child(HyperlinkButton::new("PaneHyperlink").content("More info")),
            );
        }
        if o.pane_footer {
            // FooterStackPanel: icon-only NavigationViewItems, vertical in Left mode and
            // horizontal in Top mode.
            api = api.footer_menu_items([
                NavigationViewItem::icon_only("download")
                    .icon(symbols::Download)
                    .accessibility_label("download")
                    .selects_on_invoked(false),
                NavigationViewItem::icon_only("favorite")
                    .icon(symbols::Favorite)
                    .accessibility_label("favorite")
                    .selects_on_invoked(false),
            ]);
        }
        let api = api
            .selected((!s[7].selected.is_empty()).then(|| s[7].selected.clone()))
            .on_selection_changed(on_selection(&entity, 7, &API_ITEMS, true))
            .content(frame("contentFrame", &API_ITEMS, &s[7], window, cx));

        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "navigation-view-1",
                    sample_definition!("NavigationView/NavigationviewDefaultPanedisplaymode.txt"),
                )
                .example(
                    div()
                        .w_full()
                        .child(description("If you have five or more equally important navigation categories that should prominently appear on larger window widths, consider using a left navigation pane."))
                        .child(host(sample5, 460.0)),
                )
                .source(include_str!("navigation_view.rs")),
            )
            .child(
                ControlExample::new(
                    "navigation-view-2",
                    sample_definition!("NavigationView/NavigationviewPanedisplaymodeTop.txt"),
                )
                .example(
                    div()
                        .w_full()
                        .child(description("If you have equally important navigation categories that should be de-emphasized relative to the content of your app, consider using a top navigation pane."))
                        .child(host(sample6, 460.0)),
                ),
            )
            .child(
                ControlExample::new(
                    "navigation-view-3",
                    sample_definition!("NavigationView/NavigationviewSwitchesPaneOrientation.txt"),
                )
                .example(
                    div()
                        .w_full()
                        .child(description("If you have equally important navigation categories and limited app content space, consider using a top navigation pane on larger window widths and a minimal left navigation pane on smaller window widths."))
                        .child(host(sample2, 460.0)),
                ),
            )
            .child(
                ControlExample::new(
                    "navigation-view-4",
                    sample_definition!("NavigationView/NavigationViewTyingSelectionFocusTabs.txt"),
                )
                .example(
                    div()
                        .w_full()
                        .child(description("For the tabs pattern, ensure that you unify selection and focus by setting the SelectionFollowsFocus property to Enabled. If using a Frame to swap out content, then navigating between items shouldn't be recorded into the Frame's navigation stack. Please see the C# in the sample below to understand how to do this."))
                        .child(host(sample7, 460.0)),
                ),
            )
            .child(
                ControlExample::new(
                    "navigation-view-5",
                    sample_definition!("NavigationView/NavigationViewDataBinding.txt"),
                )
                .example(
                    div()
                        .w_full()
                        .child(description("When data binding, use the MenuItemsSource property to bind to an observable collection of items, and do not set the MenuItems property. In addition, set the MenuItemTemplate property and use a NavigationViewItem as the data template. If you wish to bind to the header content as well, use data template selectors via the MenuItemTemplateSelector property. "))
                        .child(host(sample4, 460.0)),
                ),
            )
            .child(
                ControlExample::new(
                    "navigation-view-6",
                    sample_definition!("NavigationView/NavigationviewFooterMenuItems.txt"),
                )
                .example(
                    div()
                        .w_full()
                        .child(description("You can add clickable menu items to the footer of your NavigationView that participate in the same selection model as items in the main menu. In Top PaneDisplayMode, these items will appear aligned to the right of the NavigationView. In Left PaneDisplayMode, these items will appear aligned to the bottom of the NavigationView. "))
                        .child(host(sample9, 460.0)),
                )
                .options({
                    let page = entity.clone();
                    RadioButtons::new("nvSample9Position")
                        .header("Pane position:")
                        .items(["Left mode", "Top mode"])
                        .selected_index(Some(usize::from(self.footer_top)))
                        .on_change(move |index, _, cx| {
                            page.update(cx, |page, cx| {
                                page.footer_top = index == 1;
                                cx.notify();
                            })
                        })
                }),
            )
            .child(
                ControlExample::new(
                    "navigation-view-7",
                    sample_definition!("NavigationView/HierarchicalNavigationview.txt"),
                )
                .example(
                    div()
                        .w_full()
                        // The `RichTextBlock` paragraphs, each ending with a `LineBreak`.
                        .child(
                            div()
                                .mb(px(15.0))
                                .flex()
                                .flex_col()
                                .child("NavigationView supports hierarchy in Left, LeftCompact, and Top display modes.")
                                .child(div().child("\u{a0}"))
                                .child("In the example below, the \"Account\" tab navigates to its own page while \"Document options\" only opens up its subtree of items. This is done by setting the SelectsOnInvoked property to false on the Document options NavigationView Item.")
                                .child(div().child("\u{a0}"))
                                .child("In both Top and Left modes, clicking the arrows on NavigationViewItems will expand or collapse the subtree. Clicking or tapping elsewhere on the NavigationViewItem will collapse or expand the subtree.")
                                .child(div().child("\u{a0}"))
                                .child("Switch between the three pane display modes on the right."),
                        )
                        .child(host(sample8, 460.0)),
                )
                .options({
                    let mut options = div().flex().flex_col().child(option_label("PanePosition:"));
                    for (index, (id, content)) in [
                        ("nvSample8Left", "Left mode"),
                        ("nvSample8Top", "Top mode"),
                        ("nvSample8LeftCompact", "LeftCompact mode"),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let page = entity.clone();
                        options = options.child(
                            RadioButton::new(id)
                                .content(content)
                                .checked(self.hierarchy_mode == index)
                                .on_change(move |checked, _, cx| {
                                    if checked {
                                        page.update(cx, |page, cx| {
                                            page.hierarchy_mode = index;
                                            cx.notify();
                                        })
                                    }
                                }),
                        );
                    }
                    options
                }),
            )
            .child(
                ControlExample::new(
                    "navigation-view-8",
                    sample_definition!("NavigationView/NavigationViewApiAction.txt"),
                )
                .example(div().w_full().mt(px(12.0)).child(host(api, 540.0)))
                .options(self.api_options(&entity)),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::page_frame::SlideEffect;

    #[test]
    fn a_top_pane_slides_toward_the_selected_item() {
        let to = |from, to, top| recommended_transition(&TAB_ITEMS, from, to, top);
        let left = NavigationTransition::Slide(SlideEffect::FromLeft);
        let right = NavigationTransition::Slide(SlideEffect::FromRight);
        assert_eq!(to("Item1", "Item3", true), right);
        assert_eq!(to("Item3", "Item1", true), left);
        assert_eq!(to(gpui_winui::SETTINGS_ITEM_KEY, "Item4", true), left);
        assert_eq!(to("Item1", "Item3", false), NavigationTransition::Entrance);
    }
}
