//! Port of WinUI-Gallery `Samples/TabView/TabViewPage.xaml(.cs)`, with the sample
//! pages it hosts (`SampleSupport/SamplePages/SamplePage1..3.xaml`) and the
//! windowing sample (`TabViewWindowingSamplePage.xaml`).

use gpui::{
    AnyElement, AnyView, App, AppContext, Bounds, Context, ElementId, Entity, Hsla,
    InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Render, SharedString,
    StatefulInteractiveElement, Styled, TitlebarOptions, Window, WindowBounds, WindowOptions, div,
    img, px, rgb, size,
};
use gpui_winui::{
    Button, SystemBackdrop, TabView, TabViewCloseButtonOverlayMode, TabViewItem, TabViewWidthMode,
    WinUiRoot, active_theme,
    icons::Glyph,
    paint::hsla,
    text::{TextSpec, TypeRamp},
    theme::{Brush, ThemeVariant, keys, styles},
};

use crate::{catalog::GALLERY_ROOT, control_example::ControlExample, sample_definition};

/// `Symbol.Document` (the `Symbol` enum value is the glyph's code point).
const SYMBOL_DOCUMENT: Glyph = Glyph::new('\u{E160}');
/// `Symbol.Placeholder`.
const SYMBOL_PLACEHOLDER: Glyph = Glyph::new('\u{E18A}');
/// `Symbol.Home`.
const SYMBOL_HOME: Glyph = Glyph::new('\u{E10F}');
/// `Symbol.MusicInfo`.
const SYMBOL_MUSIC_INFO: Glyph = Glyph::new('\u{E142}');

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| TabViewPage::new()).into()
}

/// One tab of a sample: what `CreateNewTab` / `CreateNewMyData` produce, or a
/// `TabViewItem` declared in markup.
#[derive(Clone)]
struct Doc {
    key: u64,
    header: SharedString,
    icon: Icon,
    /// `SamplePage1..3`, if the tab has content.
    page: Option<usize>,
    closable: bool,
}

#[derive(Clone, Copy)]
enum Icon {
    Symbol(Glyph),
    Bitmap(&'static str),
}

/// The tab collection and selection of one `TabView`.
#[derive(Clone)]
struct Tabs {
    docs: Vec<Doc>,
    selected: Option<usize>,
    next_key: u64,
}

impl Tabs {
    fn new(docs: Vec<Doc>) -> Self {
        let next_key = docs.len() as u64;
        Self {
            selected: (!docs.is_empty()).then_some(0),
            docs,
            next_key,
        }
    }

    /// `TabView_Loaded`: three `CreateNewTab` documents.
    fn documents() -> Self {
        Self::new((0..3).map(|i| create_new_tab(i as u64, i)).collect())
    }

    fn add(&mut self, make: impl FnOnce(u64, usize) -> Doc) {
        let doc = make(self.next_key, self.docs.len());
        self.next_key += 1;
        self.docs.push(doc);
        if self.selected.is_none() {
            self.selected = Some(0);
        }
    }

    fn remove(&mut self, index: usize) {
        if index >= self.docs.len() {
            return;
        }
        self.docs.remove(index);
        self.selected =
            TabView::selected_index_after_removal(self.selected, index, self.docs.len());
    }
}

/// `TabViewPage.CreateNewTab`.
fn create_new_tab(key: u64, index: usize) -> Doc {
    Doc {
        key,
        header: format!("Document {index}").into(),
        icon: Icon::Symbol(SYMBOL_DOCUMENT),
        page: Some(index % 3),
        closable: true,
    }
}

/// `TabViewPage.CreateNewMyData`.
fn create_new_my_data(key: u64, index: usize) -> Doc {
    Doc {
        key,
        header: format!("MyData Doc {index}").into(),
        icon: Icon::Symbol(SYMBOL_PLACEHOLDER),
        page: Some(index % 3),
        closable: true,
    }
}

/// A `TabViewItem` declared in markup with a `SymbolIconSource` and a sample page.
fn markup(key: u64, header: &'static str, icon: Glyph, page: usize, closable: bool) -> Doc {
    Doc {
        key,
        header: header.into(),
        icon: Icon::Symbol(icon),
        page: Some(page),
        closable,
    }
}

struct TabViewPage {
    tab_view1: Tabs,
    markup: Tabs,
    items_source: Tabs,
    tab_view2: Tabs,
    custom: Tabs,
    tab_view3: Tabs,
    tab_view4: Tabs,
    color_icons: Tabs,
    accent: Tabs,
}

impl TabViewPage {
    fn new() -> Self {
        let widths = || {
            Tabs::new(vec![
                markup(0, "Home", SYMBOL_HOME, 0, false),
                markup(1, "Tab 2 Has Longer Text", SYMBOL_MUSIC_INFO, 1, false),
                markup(2, "Third Tab", SYMBOL_PLACEHOLDER, 2, false),
            ])
        };
        let mut tab_view4 = widths();
        for doc in &mut tab_view4.docs {
            doc.closable = true;
        }
        let bitmap = |key: u64, header: &'static str, path: &'static str| Doc {
            key,
            header: header.into(),
            icon: Icon::Bitmap(path),
            page: None,
            closable: false,
        };
        Self {
            tab_view1: Tabs::documents(),
            markup: Tabs::new(vec![
                markup(0, "Document 0", SYMBOL_PLACEHOLDER, 0, true),
                markup(1, "Document 1", SYMBOL_PLACEHOLDER, 1, true),
                markup(2, "Document 2", SYMBOL_PLACEHOLDER, 2, true),
            ]),
            items_source: Tabs::new((0..3).map(|i| create_new_my_data(i as u64, i)).collect()),
            tab_view2: Tabs::documents(),
            custom: Tabs::documents(),
            tab_view3: widths(),
            tab_view4,
            color_icons: Tabs::new(vec![
                bitmap(0, "CMD Prompt", "Assets/SampleMedia/cmd.png"),
                bitmap(1, "PowerShell", "Assets/SampleMedia/powershell.png"),
                bitmap(
                    2,
                    "Windows Subsystem for Linux",
                    "Assets/SampleMedia/linux.png",
                ),
            ]),
            accent: Tabs::documents(),
        }
    }
}

type Field = fn(&mut TabViewPage) -> &mut Tabs;

/// Builds a `TabView` over one of the page's tab collections. `add` is the
/// `AddTabButtonClick` handler's tab factory; `None` hides the add button.
fn tab_view(
    id: &'static str,
    tabs: &Tabs,
    field: Field,
    add: Option<fn(u64, usize) -> Doc>,
    page: &Entity<TabViewPage>,
    window: &mut Window,
    cx: &mut App,
) -> TabView {
    let items: Vec<TabViewItem> = tabs
        .docs
        .iter()
        .map(|doc| {
            let mut item = TabViewItem::new(SharedString::from(doc.key.to_string()))
                .header(doc.header.clone())
                .closable(doc.closable);
            item = match doc.icon {
                Icon::Symbol(glyph) => item.icon(glyph),
                Icon::Bitmap(path) => item.icon(
                    img(std::path::Path::new(GALLERY_ROOT).join(path))
                        .size_full()
                        .into_any_element(),
                ),
            };
            if let Some(n) = doc.page {
                item = item.content(sample_page(n, ElementId::from((id, doc.key)), window, cx));
            }
            item
        })
        .collect();
    let select = page.clone();
    let close = page.clone();
    let mut view = TabView::new(id)
        .items(items)
        .selected_index(tabs.selected)
        .on_selection_changed(move |index, _, cx| {
            select.update(cx, |page, cx| {
                field(page).selected = Some(index);
                cx.notify();
            })
        })
        .on_tab_close_requested(move |index, _, cx| {
            close.update(cx, |page, cx| {
                field(page).remove(index);
                cx.notify();
            })
        });
    match add {
        Some(make) => {
            let page = page.clone();
            view = view.on_add_tab_button_click(move |_, cx| {
                page.update(cx, |page, cx| {
                    field(page).add(make);
                    cx.notify();
                })
            });
        }
        None => view = view.add_tab_button_visible(false),
    }
    view
}

/// A sample hosted with `MinHeight="475" Margin="-12"`: it stretches across the
/// example presenter, over its padding.
fn stretched(view: TabView) -> impl IntoElement {
    view.self_stretch().m(px(-12.0)).min_h(px(475.0))
}

fn text_line(text: &'static str, bottom: f32) -> impl IntoElement {
    // `TextWrapping="WrapWholeWords"`.
    div().mb(px(bottom)).child(text)
}

impl Render for TabViewPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = cx.entity();
        let theme = active_theme(cx).clone();

        let tab_view1 = tab_view(
            "TabView1",
            &self.tab_view1,
            |p| &mut p.tab_view1,
            Some(create_new_tab),
            &page,
            window,
            cx,
        );
        let markup = tab_view(
            "TabViewMarkup",
            &self.markup,
            |p| &mut p.markup,
            Some(create_new_tab),
            &page,
            window,
            cx,
        );
        let items_source = tab_view(
            "TabViewItemsSourceSample",
            &self.items_source,
            |p| &mut p.items_source,
            Some(create_new_my_data),
            &page,
            window,
            cx,
        );
        let tab_view2 = tab_view(
            "TabView2",
            &self.tab_view2,
            |p| &mut p.tab_view2,
            Some(create_new_tab),
            &page,
            window,
            cx,
        );
        // `TabView.KeyboardAccelerators` of `TabView2`.
        let accelerators = {
            let page = page.clone();
            move |event: &KeyDownEvent, _: &mut Window, cx: &mut App| {
                let keystroke = &event.keystroke;
                let m = keystroke.modifiers;
                if !m.control || m.alt || m.shift || m.platform {
                    return;
                }
                let key = keystroke.key.as_str();
                page.update(cx, |page, cx| {
                    let tabs = &mut page.tab_view2;
                    match key {
                        // `NewTabKeyboardAccelerator_Invoked`.
                        "t" => tabs.add(create_new_tab),
                        // `CloseSelectedTabKeyboardAccelerator_Invoked`.
                        "w" => {
                            if let Some(index) = tabs.selected
                                && tabs.docs.get(index).is_some_and(|d| d.closable)
                            {
                                tabs.remove(index);
                            }
                        }
                        // `NavigateToNumberedTabKeyboardAccelerator_Invoked`.
                        "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" => {
                            let n: usize = key.parse().unwrap_or(1);
                            let target = if n == 9 {
                                tabs.docs.len().wrapping_sub(1)
                            } else {
                                n - 1
                            };
                            if target < tabs.docs.len() {
                                tabs.selected = Some(target);
                            }
                        }
                        _ => return,
                    }
                    cx.stop_propagation();
                    cx.notify();
                });
            }
        };

        // `BaseTextBlockStyle` for the strip header and footer.
        let base = theme.style(styles::BASE_TEXT_BLOCK_STYLE);
        let base_size = base
            .and_then(|s| s.get("FontSize"))
            .and_then(|v| v.double())
            .unwrap_or(14.0) as f32;
        let base_weight = base
            .and_then(|s| s.get("FontWeight"))
            .and_then(|v| v.font_weight())
            .map_or(600.0, |w| f32::from(w.0));
        let base_text = TextSpec::new("XamlAutoFontFamily", base_size, base_weight);
        let base_line = base_text.line_height(window);
        let base_block = |text: &'static str| {
            div()
                .font(base_text.font())
                .text_size(base_text.size)
                .line_height(base_line)
                .child(text)
        };
        let custom = tab_view(
            "TabViewCustom",
            &self.custom,
            |p| &mut p.custom,
            Some(create_new_tab),
            &page,
            window,
            cx,
        )
        .width_mode(TabViewWidthMode::SizeToContent)
        // `Margin="8,6" VerticalAlignment="Center"`.
        .tab_strip_header(
            div()
                .flex()
                .items_center()
                .mx(px(8.0))
                .my(px(6.0))
                .child(base_block("TabStripHeader Content")),
        )
        // `Margin="6" HorizontalAlignment="Right" VerticalAlignment="Center"`.
        .tab_strip_footer(
            div()
                .flex_1()
                .flex()
                .items_center()
                .justify_end()
                .child(div().m(px(6.0)).child(base_block("TabStripFooter Content"))),
        );

        let tab_view3 = tab_view(
            "TabView3",
            &self.tab_view3,
            |p| &mut p.tab_view3,
            None,
            &page,
            window,
            cx,
        )
        .width_mode(TabViewWidthMode::SizeToContent);
        let tab_view4 = tab_view(
            "TabView4",
            &self.tab_view4,
            |p| &mut p.tab_view4,
            None,
            &page,
            window,
            cx,
        )
        // The options ComboBox starts at "Always" (`SelectedIndex="1"`).
        .close_button_overlay_mode(TabViewCloseButtonOverlayMode::Always);
        let color_icons = tab_view(
            "TabViewColorIcons",
            &self.color_icons,
            |p| &mut p.color_icons,
            None,
            &page,
            window,
            cx,
        )
        .width_mode(TabViewWidthMode::SizeToContent)
        .min_w(px(490.0));
        // `TabViewBackground` overridden with `SystemAccentColorLight2` / `Dark2`.
        let accent_background = Brush::Solid(theme.color(match theme.variant() {
            ThemeVariant::Light => keys::SYSTEM_ACCENT_COLOR_LIGHT2,
            _ => keys::SYSTEM_ACCENT_COLOR_DARK2,
        }));
        let accent = tab_view(
            "TabViewAccent",
            &self.accent,
            |p| &mut p.accent,
            Some(create_new_tab),
            &page,
            window,
            cx,
        )
        .tab_strip_background(accent_background);

        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "tabview-1",
                    sample_definition!("TabView/TabviewSupportAddingClosing.txt"),
                )
                .example(stretched(tab_view1))
                .source(include_str!("tab_view.rs")),
            )
            .child(
                ControlExample::new(
                    "tabview-2",
                    sample_definition!("TabView/TabviewTabviewitemsDefinedMarkup.txt"),
                )
                .example(stretched(markup)),
            )
            .child(
                ControlExample::new(
                    "tabview-3",
                    sample_definition!("TabView/TabviewBoundCollectionMydata.txt"),
                )
                .example(stretched(items_source)),
            )
            .child(
                ControlExample::new(
                    "tabview-4",
                    sample_definition!("TabView/TabviewKeyboardingSupport.txt"),
                )
                .example(
                    div()
                        .id("TabView2Host")
                        .self_stretch()
                        .flex()
                        .flex_col()
                        .on_key_down(accelerators)
                        .child(text_line("- Ctrl+T opens a new tab", 0.0))
                        .child(text_line("- Ctrl+W closes the selected tab", 0.0))
                        .child(text_line("- Ctrl+1 to Ctrl+8 selects that number tab", 0.0))
                        .child(text_line(
                            "- Ctrl+9 selects the last tab (regardless of the number of tabs)",
                            24.0,
                        ))
                        .child(stretched(tab_view2)),
                ),
            )
            .child(
                ControlExample::new(
                    "tabview-5",
                    sample_definition!("TabView/TabViewYouPutCustomContent.txt"),
                )
                .example(
                    div()
                        .self_stretch()
                        .flex()
                        .flex_col()
                        .child(text_line(
                            "You can put any content in the TabStripHeader and TabStripFooter areas",
                            12.0,
                        ))
                        .child(text_line(
                            "If your TabView is used inside the app's titlebar area, use the TabStripFooter to specify a custom drag region",
                            12.0,
                        ))
                        .child(text_line(
                            "See TabViewWindowingSamplePage.xaml and *.cs files to see the complete code",
                            24.0,
                        ))
                        .child(stretched(custom)),
                ),
            )
            .child(
                ControlExample::new(
                    "tabview-6",
                    sample_definition!("TabView/TabViewTabWidthsEitherBe.txt"),
                )
                .example(stretched(tab_view3)),
            )
            .child(
                ControlExample::new(
                    "tabview-7",
                    sample_definition!("TabView/TabViewCloseButtonBePersistent.txt"),
                )
                .example(stretched(tab_view4)),
            )
            .child(
                ControlExample::new(
                    "tabview-8",
                    sample_definition!("TabView/TabviewColorTabIcons.txt"),
                )
                .example(
                    div()
                        .self_stretch()
                        .flex()
                        .flex_col()
                        .child(text_line(
                            "Use BitmapIcon.ShowAsMonochrome=\"False\" to display full color icons in the TabViewItem",
                            12.0,
                        ))
                        .child(color_icons),
                ),
            )
            .child(
                ControlExample::new(
                    "tabview-9",
                    sample_definition!("TabView/TabviewAccentColoredTabstrip.txt"),
                )
                .example(stretched(accent)),
            )
            .child(
                ControlExample::new(
                    "LaunchExample",
                    sample_definition!("TabView/CompleteTabviewWindowingSample.txt"),
                )
                .example(
                    Button::new("TabViewWindowingButton")
                        .content("Click here to launch the sample")
                        .on_click(|_, _, cx| open_windowing_sample(cx)),
                ),
            )
    }
}

/// XAML named colors used by the sample pages.
fn named(color: u32) -> Hsla {
    rgb(color).into()
}
/// `Colors.DarkGray`.
const DARK_GRAY: u32 = 0xA9A9A9;
/// `Colors.LightGray`.
const LIGHT_GRAY: u32 = 0xD3D3D3;
/// `Colors.Gray`.
const GRAY: u32 = 0x808080;
/// `TileHeight` in the sample pages' resources.
const TILE_HEIGHT: f32 = 150.0;
const LOREM: &str = "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui officia deserunt mollit anim id est laborum.";

/// `SamplePage1`, `SamplePage2`, or `SamplePage3` (by `index % 3`) in its `ScrollViewer`.
fn sample_page(index: usize, id: ElementId, window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = active_theme(cx).clone();
    let accent = hsla(theme.color(keys::SYSTEM_ACCENT_COLOR));
    let tile = |color: Hsla, margin: f32| {
        div()
            .flex_1()
            .min_h(px(TILE_HEIGHT))
            .m(px(margin))
            .bg(color)
    };
    let content = match index % 3 {
        0 => div()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .flex_row()
                    // `SourceElement`: MinWidth="250", spans rows 1 and 2.
                    .child(div().flex_none().min_w(px(250.0)).m(px(5.0)).bg(accent))
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .flex()
                                    .child(tile(named(DARK_GRAY), 6.0))
                                    .child(tile(named(LIGHT_GRAY), 6.0)),
                            )
                            .child(
                                div()
                                    .flex()
                                    .child(tile(named(LIGHT_GRAY), 6.0))
                                    .child(tile(named(DARK_GRAY), 6.0)),
                            ),
                    ),
            )
            .child(div().mx(px(6.0)).my(px(12.0)).child(LOREM)),
        1 => {
            let title = TextSpec::ramp(&theme, TypeRamp::Title);
            div()
                .flex()
                .flex_row()
                .items_start()
                // `DestinationElement`: 150x200, Margin="12".
                .child(
                    div()
                        .flex_none()
                        .w(px(150.0))
                        .h(px(200.0))
                        .m(px(12.0))
                        .bg(accent),
                )
                .child(
                    div()
                        .flex_1()
                        .min_h(px(200.0))
                        .m(px(12.0))
                        .child(
                            div()
                                .mb(px(12.0))
                                .font(title.font())
                                .text_size(title.size)
                                .line_height(title.line_height(window))
                                .child("Lorem ipsum dolor sit amet, consectetur adipiscing elit"),
                        )
                        .child(LOREM),
                )
        }
        _ => div()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .flex_row()
                    // Column 0 is `2*`, columns 1 and 2 are `*`.
                    .child(tile(named(LIGHT_GRAY), 5.0).flex_grow(2.0))
                    .child(
                        div()
                            .flex_1()
                            .flex_grow(2.0)
                            .flex()
                            .flex_row()
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .child(tile(named(DARK_GRAY), 5.0))
                                    .child(tile(named(GRAY), 5.0)),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .child(tile(named(LIGHT_GRAY), 5.0))
                                    .child(tile(named(DARK_GRAY), 5.0)),
                            ),
                    ),
            )
            .child(div().m(px(5.0)).child(LOREM)),
    };
    div()
        .id(id)
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .child(content)
        .into_any_element()
}

/// `TabViewWindowingButton_Click`: a new window hosting `TabViewWindowingSamplePage`
/// with `LoadDemoData`.
fn open_windowing_sample(cx: &mut App) {
    let bounds = Bounds::centered(None, size(px(800.0), px(600.0)), cx);
    WinUiRoot::open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some("WinUI Gallery".into()),
                ..Default::default()
            }),
            ..Default::default()
        },
        SystemBackdrop::None,
        cx,
        |_, cx| cx.new(|_| WindowingSample::new()),
    )
    .detach();
}

/// `TabViewWindowingSamplePage`.
struct WindowingSample {
    tabs: Vec<u64>,
    selected: Option<usize>,
    next: u64,
}

impl WindowingSample {
    fn new() -> Self {
        Self {
            tabs: vec![0, 1, 2],
            selected: Some(0),
            next: 3,
        }
    }
}

impl Render for WindowingSample {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = active_theme(cx).clone();
        let title = TextSpec::ramp(&theme, TypeRamp::Title);
        let subtitle = TextSpec::ramp(&theme, TypeRamp::Subtitle);
        let block = |spec: &TextSpec, text: SharedString, window: &Window| {
            div()
                .font(spec.font())
                .text_size(spec.size)
                .line_height(spec.line_height(window))
                .child(text)
        };
        let items: Vec<TabViewItem> = self
            .tabs
            .iter()
            .map(|&n| {
                // `TabContentSampleControl` with `DataContext="Page {i}"`.
                TabViewItem::new(SharedString::from(n.to_string()))
                    .header(format!("Item {n}"))
                    .icon(SYMBOL_PLACEHOLDER)
                    .content(
                        div()
                            .p(px(12.0))
                            .child(block(&title, format!("Page {n}").into(), window))
                            .child(block(
                                &subtitle,
                                "Drag the Tab outside of the window to spawn a new window.".into(),
                                window,
                            ))
                            .child("Notice that the state of the Tab is maintained in the new window. For example, if you toggle the ToggleSwitch ON, it will remain ON in the new window."),
                    )
            })
            .collect();
        let entity = cx.entity();
        let (select, close, add) = (entity.clone(), entity.clone(), entity);
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(hsla(
                theme.color(keys::APPLICATION_PAGE_BACKGROUND_THEME_BRUSH),
            ))
            .child(
                TabView::new("Tabs")
                    .flex_1()
                    .items(items)
                    .selected_index(self.selected)
                    .on_selection_changed(move |index, _, cx| {
                        select.update(cx, |this, cx| {
                            this.selected = Some(index);
                            cx.notify();
                        })
                    })
                    .on_tab_close_requested(move |index, _, cx| {
                        close.update(cx, |this, cx| {
                            this.tabs.remove(index);
                            this.selected = TabView::selected_index_after_removal(
                                this.selected,
                                index,
                                this.tabs.len(),
                            );
                            cx.notify();
                        })
                    })
                    .on_add_tab_button_click(move |_, cx| {
                        add.update(cx, |this, cx| {
                            this.tabs.push(this.next);
                            this.next += 1;
                            this.selected.get_or_insert(0);
                            cx.notify();
                        })
                    }),
            )
    }
}
