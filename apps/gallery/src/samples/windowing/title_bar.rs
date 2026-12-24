//! Port of WinUI-Gallery `Samples/TitleBar/TitleBarPage.xaml(.cs)` with the
//! sample windows it opens (`TitleBarWindow.xaml` and
//! `TitleBarDragRegionsWindow.xaml`).

use gpui::{
    AnyView, App, AppContext, Bounds, Context, InteractiveElement, IntoElement, ParentElement,
    Render, SharedString, StatefulInteractiveElement, Styled, TitlebarOptions, Window,
    WindowBounds, WindowOptions, div, img, px, size,
};
use gpui_winui::{
    AutoSuggestBox, Button, ButtonStyle, NavigationView, NavigationViewItem,
    NavigationViewPaneDisplayMode, SystemBackdrop, TextBox, TitleBar, TitleBarContentAlignment,
    ToggleSwitch, WinUiRoot, active_theme,
    paint::{BackgroundSizing, Chrome, hsla},
    text::{TextSpec, TypeRamp},
    theme::{Thickness, keys},
};

use crate::{
    catalog::GALLERY_ROOT,
    control_example::ControlExample,
    page_frame::{NavigationTransition, PageFrame},
    project::APP_TITLE_NAME,
    sample_definition, sample_pages, symbols,
};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| TitleBarPage {
        title: APP_TITLE_NAME.into(),
        subtitle: "Preview".into(),
        back_button: false,
        pane_toggle: false,
    })
    .into()
}

/// `TitleBox`, `SubtitleBox`, `BackButtonToggle`, and `PaneToggle`, bound to the
/// first example's `TitleBar`.
struct TitleBarPage {
    title: SharedString,
    subtitle: SharedString,
    back_button: bool,
    pane_toggle: bool,
}

/// `<AutoSuggestBox MaxWidth="580" HorizontalAlignment="Stretch" PlaceholderText="Search..." QueryIcon="Find" />`.
fn search_box(id: &'static str) -> impl IntoElement {
    div().w_full().child(TitleBar::interactive(
        AutoSuggestBox::new(id)
            .max_width(580.0)
            .placeholder("Search...")
            .query_icon(symbols::Find),
    ))
}

/// `<PersonPicture Width="30" Height="30" Initials="JD" />`.
fn person(id: &'static str) -> impl IntoElement {
    gpui_winui::PersonPicture::new(id).size(30.0).initials("JD")
}

fn gallery_icon() -> impl IntoElement {
    img(std::path::Path::new(GALLERY_ROOT).join("Assets/Tiles/GalleryIcon.ico")).size_full()
}

/// A `StackPanel MaxWidth="560" Spacing="12"` with a centered text and an accent button.
fn launcher(text: &'static str, on_click: fn(&mut App)) -> impl IntoElement {
    div().w_full().flex().flex_col().items_center().child(
        div()
            .max_w(px(560.0))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(12.0))
            .child(div().text_center().child(text))
            .child(
                Button::new(SharedString::from(text))
                    .style(ButtonStyle::Accent)
                    .content("Show window")
                    .on_click(move |_, _, cx| on_click(cx)),
            ),
    )
}

impl TitleBarPage {
    /// The first example's options: a `Width="240"` `StackPanel` with `Spacing="12"`.
    fn options(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let title = cx.entity();
        let subtitle = cx.entity();
        let back = cx.entity();
        let pane = cx.entity();
        div()
            .w(px(240.0))
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                TextBox::new("TitleBox")
                    .header("Title")
                    .text(self.title.clone())
                    .on_text_changed(move |text, _, cx| {
                        let text = text.clone();
                        title.update(cx, |page, cx| {
                            page.title = text;
                            cx.notify();
                        })
                    }),
            )
            .child(
                TextBox::new("SubtitleBox")
                    .header("Subtitle")
                    .text(self.subtitle.clone())
                    .on_text_changed(move |text, _, cx| {
                        let text = text.clone();
                        subtitle.update(cx, |page, cx| {
                            page.subtitle = text;
                            cx.notify();
                        })
                    }),
            )
            .child(
                ToggleSwitch::new("BackButtonToggle")
                    .header("IsBackButtonVisible")
                    .is_on(self.back_button)
                    .on_change(move |on, _, cx| {
                        back.update(cx, |page, cx| {
                            page.back_button = on;
                            cx.notify();
                        })
                    }),
            )
            .child(
                ToggleSwitch::new("PaneToggle")
                    .header("IsPaneToggleButtonVisible")
                    .is_on(self.pane_toggle)
                    .on_change(move |on, _, cx| {
                        pane.update(cx, |page, cx| {
                            page.pane_toggle = on;
                            cx.notify();
                        })
                    }),
            )
    }
}

impl Render for TitleBarPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = active_theme(cx).clone();
        let overlay = theme.corner_radius(keys::OVERLAY_CORNER_RADIUS);
        let card = Chrome {
            background: theme.brush(keys::CARD_BACKGROUND_FILL_COLOR_DEFAULT_BRUSH),
            background_sizing: BackgroundSizing::InnerBorderEdge,
            border_brush: theme.brush(keys::SURFACE_STROKE_COLOR_DEFAULT_BRUSH),
            border_thickness: Thickness::uniform(1.0),
            corner_radius: overlay,
        };
        let link = hsla(theme.color(keys::ACCENT_TEXT_FILL_COLOR_PRIMARY_BRUSH));
        div()
            .mt(px(12.0))
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .child("For full title bar customization without using the TitleBar control, see the ")
                    .child(div().text_color(link).child("AppWindowTitleBar"))
                    .child(" sample"),
            )
            .child(
                ControlExample::new(
                    "title-bar-1",
                    sample_definition!("TitleBar/TitlebarConfiguration.txt"),
                )
                .example(
                    div()
                        .w_full()
                        .relative()
                        .p(px(1.0))
                        .child(
                            gpui::canvas(
                                |_, _, _| {},
                                move |bounds, _, window, _| card.paint(bounds, window),
                            )
                            .absolute()
                            .inset_0()
                            .size_full(),
                        )
                        .child(
                            TitleBar::new("TitleBarControl")
                                .title(self.title.clone())
                                .subtitle(self.subtitle.clone())
                                .back_button_visible(self.back_button)
                                .pane_toggle_button_visible(self.pane_toggle)
                                .icon(gallery_icon())
                                .content_alignment(TitleBarContentAlignment::Stretch)
                                .content(search_box("TitleBarSearch"))
                                .right_header(person("TitleBarPerson")),
                        ),
                )
                .options(self.options(cx))
                .source(include_str!("title_bar.rs")),
            )
            .child(
                ControlExample::new(
                    "title-bar-2",
                    sample_definition!("TitleBar/TitlebarDragRegions.txt"),
                )
                .example(launcher(
                    "Drag regions can only be observed on a real window. Click the button below to open a sample window where you can toggle TitleBar.IsDragRegion on a status badge and call RecomputeDragRegions() after dynamic content changes.",
                    open_drag_regions_window,
                )),
            )
            .child(
                ControlExample::new(
                    "title-bar-3",
                    sample_definition!("TitleBar/EndEndTitlebarSample.txt"),
                )
                .example(launcher(
                    "Click the button below to see an end to end sample of a TitleBar in an new window, binding some of its properties to the NavigationView and navigation frame.",
                    open_title_bar_window,
                )),
            )
    }
}

/// Window options for `ExtendsContentIntoTitleBar = true`.
fn extended_window(title: &'static str, cx: &mut App) -> WindowOptions {
    let bounds = Bounds::centered(None, size(px(1000.0), px(700.0)), cx);
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        titlebar: Some(TitlebarOptions {
            title: Some(title.into()),
            appears_transparent: true,
            ..Default::default()
        }),
        ..Default::default()
    }
}

/// `CreateTitleBarWindowClick`: `TitleBarWindow`.
fn open_title_bar_window(cx: &mut App) {
    WinUiRoot::open_window(
        extended_window("TitleBarWindow", cx),
        SystemBackdrop::Mica,
        cx,
        |_, cx| cx.new(|_| TitleBarWindow::new()),
    )
    .detach();
}

struct TitleBarWindow {
    /// The `Frame` back stack: selected item keys.
    history: Vec<SharedString>,
    frame: PageFrame<SharedString>,
    pane_open: bool,
}

const WINDOW_ITEMS: [(&str, usize); 4] = [
    ("Menu Item1", 1),
    ("Menu Item2", 2),
    ("Menu Item3", 3),
    ("Menu Item4", 4),
];

impl TitleBarWindow {
    fn new() -> Self {
        Self {
            history: vec!["Menu Item1".into()],
            frame: PageFrame::new(),
            pane_open: true,
        }
    }
}

/// The number of the sample page for a menu item key.
fn page_number(key: &str) -> usize {
    WINDOW_ITEMS
        .iter()
        .find(|(k, _)| *k == key)
        .map_or(1, |(_, n)| *n)
}

impl Render for TitleBarWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let selected = self.history.last().cloned().unwrap_or_default();
        let number = page_number(&selected);
        let entity = cx.entity();
        let back = entity.clone();
        let toggle = entity.clone();
        let select = entity.clone();
        let pane = entity.clone();
        let icons = [
            symbols::Play,
            symbols::Save,
            symbols::Refresh,
            symbols::Download,
        ];
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(
                TitleBar::new("titleBar")
                    .window_title_bar(true)
                    .title(APP_TITLE_NAME)
                    .subtitle("TitleBar sample")
                    .icon(gallery_icon())
                    .content_alignment(TitleBarContentAlignment::Stretch)
                    .content(search_box("titleBarSearch"))
                    .content_is_drag_region(true)
                    .right_header(person("titleBarPerson"))
                    // `IsBackButtonVisible="{x:Bind navFrame.CanGoBack}"`.
                    .back_button_visible(self.history.len() > 1)
                    .pane_toggle_button_visible(true)
                    .on_back_requested(move |_, cx| {
                        back.update(cx, |this, cx| {
                            if let Some(from) = this.history.pop() {
                                this.frame
                                    .navigate(from, NavigationTransition::Entrance, true, cx);
                            }
                            cx.notify();
                        })
                    })
                    .on_pane_toggle_requested(move |_, cx| {
                        toggle.update(cx, |this, cx| {
                            this.pane_open = !this.pane_open;
                            cx.notify();
                        })
                    }),
            )
            .child(
                div().flex_1().min_h_0().child(
                    NavigationView::new("navView")
                        .pane_display_mode(NavigationViewPaneDisplayMode::Auto)
                        .back_button_visible(gpui_winui::NavigationViewBackButtonVisible::Collapsed)
                        .pane_toggle_button_visible(false)
                        .settings_visible(false)
                        .pane_open(self.pane_open)
                        .on_pane_open_change(move |open, _, cx| {
                            pane.update(cx, |this, cx| {
                                this.pane_open = open;
                                cx.notify();
                            })
                        })
                        .menu_items(
                            WINDOW_ITEMS.iter().zip(icons).map(|((key, _), icon)| {
                                NavigationViewItem::new(*key, *key).icon(icon)
                            }),
                        )
                        .header(SharedString::from(format!("Sample Page {number}")))
                        .selected(Some(selected.clone()))
                        .on_selection_changed(move |event, _, cx| {
                            let key = event.selected_key.clone();
                            select.update(cx, |this, cx| {
                                if let Some(from) = this.history.last().cloned() {
                                    this.frame.navigate(
                                        from,
                                        NavigationTransition::Entrance,
                                        false,
                                        cx,
                                    );
                                }
                                this.history.push(key);
                                cx.notify();
                            })
                        })
                        .content(self.frame.render(
                            &selected,
                            div().size_full(),
                            window,
                            cx,
                            |key, window, cx| {
                                let number = page_number(key);
                                sample_pages::sample_page(
                                    number,
                                    ("navFrame", number).into(),
                                    window,
                                    cx,
                                )
                                .into_any_element()
                            },
                        )),
                ),
            )
    }
}

/// `CreateTitleBarDragRegionsWindowClick`: `TitleBarDragRegionsWindow`.
fn open_drag_regions_window(cx: &mut App) {
    WinUiRoot::open_window(
        extended_window("TitleBar drag regions sample", cx),
        SystemBackdrop::Mica,
        cx,
        |_, cx| {
            cx.new(|_| DragRegionsWindow {
                extra: false,
                status: SharedString::default(),
            })
        },
    )
    .detach();
}

struct DragRegionsWindow {
    extra: bool,
    status: SharedString,
}

impl Render for DragRegionsWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = active_theme(cx).clone();
        let subtitle = TextSpec::ramp(&theme, TypeRamp::Subtitle);
        let strong = TextSpec::ramp(&theme, TypeRamp::BodyStrong);
        let secondary = hsla(theme.color(keys::TEXT_FILL_COLOR_SECONDARY_BRUSH));
        let entity = cx.entity();
        let set_status = |text: &'static str| {
            let entity = entity.clone();
            move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
                entity.update(cx, |this, cx| {
                    this.status = text.into();
                    cx.notify();
                })
            }
        };
        let toggle = entity.clone();
        let mut right = div().flex().flex_row().items_center().gap(px(8.0));
        if self.extra {
            right = right.child(Button::new("extra").content("Extra"));
        }
        right = right.child(
            Button::new("StatusBadge")
                .style(ButtonStyle::Accent)
                .content("Status")
                .on_click(set_status("Status badge clicked")),
        );
        let heading = |spec: &TextSpec, text: &'static str| {
            div()
                .font(spec.font())
                .text_size(spec.size)
                .line_height(spec.line_height(window))
                .child(text)
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(
                TitleBar::new("titleBar")
                    .window_title_bar(true)
                    .title("Drag regions")
                    .subtitle("Try dragging the window")
                    .icon(gallery_icon())
                    .content_alignment(TitleBarContentAlignment::Stretch)
                    .content(
                        div()
                            .w_full()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .child(div().flex_1().child(search_box("dragSearch")))
                            .child(TitleBar::interactive(right)),
                    )
                    .content_is_drag_region(true),
            )
            .child(
                div()
                    .id("scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px(px(32.0))
                    .py(px(24.0))
                    .child(
                        div()
                            .max_w(px(640.0))
                            .flex()
                            .flex_col()
                            .gap(px(16.0))
                            .child(heading(&subtitle, "Custom drag regions"))
                            .child("Try dragging the window from different parts of the title bar. Interactive controls (like the search box) are automatically excluded from the drag region by the new default behavior in Windows App SDK 2.1.")
                            .child(heading(&strong, "Status badge: TitleBar.IsDragRegion"))
                            .child(
                                div()
                                    .text_color(secondary)
                                    .child("Pick a value for the badge in the title bar."),
                            )
                            .child(heading(&strong, "Dynamic content"))
                            .child(div().text_color(secondary).child("When you add or remove elements in TitleBar.Content at runtime, call RecomputeDragRegions() to refresh."))
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .gap(px(8.0))
                                    .child(
                                        Button::new("toggle-extra")
                                            .content("Toggle extra title bar button")
                                            .on_click(move |_, _, cx| {
                                                toggle.update(cx, |this, cx| {
                                                    this.extra = !this.extra;
                                                    this.status = if this.extra {
                                                        "Added a Button to TitleBar.Content. Call RecomputeDragRegions() to refresh drag regions."
                                                    } else {
                                                        "Removed the Button. Call RecomputeDragRegions() to refresh drag regions."
                                                    }
                                                    .into();
                                                    cx.notify();
                                                })
                                            }),
                                    )
                                    .child(
                                        Button::new("recompute")
                                            .content("RecomputeDragRegions()")
                                            .on_click(set_status("RecomputeDragRegions() called.")),
                                    ),
                            )
                            .child(div().text_color(secondary).child(self.status.clone())),
                    ),
            )
    }
}
