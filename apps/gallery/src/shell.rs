//! WinUI 3 Gallery application shell with Mica backdrop, sidebar navigation, and theme toolbar.
//!
//! Every interactive control in the shell carries both a unique accessible label (`aria_label`)
//! and a unique Windows UIA `AutomationId` (`gallery.shell.<id>`) so `agent-desktop` never hits
//! `AMBIGUOUS_TARGET`.

use gpui::{
    AnyView, Context, InteractiveElement, IntoElement, ParentElement as _, Render, Role,
    ScrollHandle, SharedString, StatefulInteractiveElement, Styled, Toggled, Window, div, point,
    px,
};
use gpui_base::LogicalStyledExt as _;
use gpui_winui::{
    AccentPalette, Argb, ColorRole, ControlColors, Density, Direction, Icon, IconName,
    MaterialBackdrop, ScrollBar, Surface, TextBlock, ThemeMode, WinUiTheme, current_winui_theme,
    resolve_color_role, set_winui_theme,
};

use crate::{StoryEntry, stories};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AccentPreset {
    Blue,
    Teal,
    Plum,
}

impl AccentPreset {
    fn palette(self) -> AccentPalette {
        match self {
            Self::Blue => AccentPalette::DEFAULT,
            Self::Teal => AccentPalette::from_seed(Argb::from_rgb(0x00, 0x82, 0x72)),
            Self::Plum => AccentPalette::from_seed(Argb::from_rgb(0x88, 0x17, 0x98)),
        }
    }
}

/// Top-level WinUI 3 Gallery shell view.
pub struct GalleryShell {
    active_story: StoryEntry,
    active_view: AnyView,
    sidebar_scroll: ScrollHandle,
    story_scroll: ScrollHandle,
    mode: ThemeMode,
    density: Density,
    direction: Direction,
    backdrop: MaterialBackdrop,
    accent: AccentPreset,
}

impl GalleryShell {
    /// Creates a new Gallery shell opened directly to `initial_story_id` (or `overview`).
    pub fn new(
        initial_story_id: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let active_story = stories::find_story(initial_story_id);
        let active_view = (active_story.build)(window, cx);
        let current = current_winui_theme(window, cx);
        Self {
            active_story,
            active_view,
            sidebar_scroll: ScrollHandle::new(),
            story_scroll: ScrollHandle::new(),
            mode: current.mode(),
            density: current.layout.density,
            direction: current.layout.direction,
            backdrop: current.backdrop,
            accent: AccentPreset::Blue,
        }
    }

    fn apply_theme(&self, cx: &mut Context<Self>) {
        let theme = WinUiTheme::with_accent(self.mode, self.accent.palette())
            .backdrop(self.backdrop)
            .density(self.density)
            .direction(self.direction);
        set_winui_theme(theme, cx);
        cx.notify();
    }

    fn select_story(&mut self, entry: StoryEntry, window: &mut Window, cx: &mut Context<Self>) {
        if self.active_story.meta.id == entry.meta.id {
            return;
        }
        self.active_story = entry;
        self.active_view = (entry.build)(window, cx);
        self.story_scroll.set_offset(point(px(0.0), px(0.0)));
        cx.notify();
    }

    #[allow(clippy::too_many_arguments)]
    fn toolbar_button(
        id: &'static str,
        a11y_id: &'static str,
        a11y_label: &'static str,
        visible_text: &'static str,
        active: bool,
        theme: &WinUiTheme,
        on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
    ) -> impl IntoElement {
        let colors = if active {
            ControlColors::accent(theme, false, false, false)
        } else {
            ControlColors::standard(theme, false, false, false)
        };
        let hover_colors = if active {
            ControlColors::accent(theme, true, false, false)
        } else {
            ControlColors::standard(theme, true, false, false)
        };
        let height = px(theme.layout.metrics().control_height);

        div()
            .id(id)
            .role(Role::Button)
            .aria_label(a11y_label)
            .accessibility_id(a11y_id)
            .aria_toggled(if active {
                Toggled::True
            } else {
                Toggled::False
            })
            .focusable()
            .cursor_pointer()
            .h(height)
            .px(px(10.0))
            .rounded(px(4.0))
            .bg(colors.background)
            .text_color(colors.foreground)
            .border(colors.border.stroke_width)
            .border_color(colors.border.top)
            .hover(move |s| {
                s.bg(hover_colors.background)
                    .text_color(hover_colors.foreground)
            })
            .flex()
            .items_center()
            .justify_center()
            .on_click(on_click)
            .child(visible_text)
    }

    fn action_button(
        id: &'static str,
        a11y_id: &'static str,
        a11y_label: &'static str,
        visible_text: &'static str,
        theme: &WinUiTheme,
        on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
    ) -> impl IntoElement {
        let colors = ControlColors::standard(theme, false, false, false);
        let hover_colors = ControlColors::standard(theme, true, false, false);
        let height = px(theme.layout.metrics().control_height);

        div()
            .id(id)
            .role(Role::Button)
            .aria_label(a11y_label)
            .accessibility_id(a11y_id)
            .focusable()
            .cursor_pointer()
            .h(height)
            .px(px(10.0))
            .rounded(px(4.0))
            .bg(colors.background)
            .text_color(colors.foreground)
            .border(colors.border.stroke_width)
            .border_color(colors.border.top)
            .hover(move |s| {
                s.bg(hover_colors.background)
                    .text_color(hover_colors.foreground)
            })
            .flex()
            .items_center()
            .justify_center()
            .on_click(on_click)
            .child(visible_text)
    }
}

impl Render for GalleryShell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let divider = resolve_color_role(ColorRole::DividerStrokeDefault, &theme);
        let accent_pill = resolve_color_role(ColorRole::AccentFillDefault, &theme);
        let nav_height = px(theme.layout.metrics().nav_item_height);
        let active_id = self.active_story.meta.id;

        let sidebar = div()
            .relative()
            .w(px(248.0))
            .h_full()
            .flex_shrink_0()
            .border_e(px(1.0), cx)
            .border_color(divider)
            .child(
                div()
                    .id("gallery-sidebar")
                    .role(Role::TabList)
                    .aria_label("Gallery Stories")
                    .accessibility_id("gallery.shell.sidebar")
                    .size_full()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.sidebar_scroll)
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .p(px(12.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .flex_shrink_0()
                            .gap(px(8.0))
                            .px(px(8.0))
                            .py(px(6.0))
                            .child(
                                Icon::new(IconName::Home)
                                    .size(px(20.0))
                                    .color_spec(ColorRole::AccentTextFillPrimary),
                            )
                            .child(TextBlock::body_strong("WinUI 3 Gallery")),
                    )
                    .children(stories::all_stories().iter().copied().map(|entry| {
                        let is_selected = entry.meta.id == active_id;
                        let is_hc = theme.mode() == ThemeMode::HighContrast;
                        let bg = if is_selected {
                            resolve_color_role(ColorRole::SubtleFillSecondary, &theme)
                        } else {
                            resolve_color_role(ColorRole::SubtleFillTransparent, &theme)
                        };
                        let hover_bg = resolve_color_role(ColorRole::SubtleFillSecondary, &theme);
                        let fg_role = if is_selected && is_hc {
                            ColorRole::TextOnAccentFillPrimary
                        } else {
                            ColorRole::TextFillPrimary
                        };
                        let fg = resolve_color_role(fg_role, &theme);
                        let hover_fg = resolve_color_role(
                            if is_hc {
                                ColorRole::TextOnAccentFillPrimary
                            } else {
                                ColorRole::TextFillPrimary
                            },
                            &theme,
                        );
                        let pill_color = if is_selected {
                            if is_hc {
                                resolve_color_role(ColorRole::TextOnAccentFillPrimary, &theme)
                            } else {
                                accent_pill
                            }
                        } else {
                            gpui::transparent_black()
                        };
                        let border_color = if is_hc && is_selected {
                            resolve_color_role(ColorRole::ControlStrokeDefault, &theme)
                        } else {
                            gpui::transparent_black()
                        };
                        let nav_id = SharedString::from(format!("gallery-nav-{}", entry.meta.id));
                        let nav_a11y_id =
                            SharedString::from(format!("gallery.shell.nav.{}", entry.meta.id));
                        let nav_label =
                            SharedString::from(format!("Navigate: {}", entry.meta.title));

                        div()
                            .id(nav_id)
                            .role(Role::Tab)
                            .aria_label(nav_label)
                            .accessibility_id(nav_a11y_id)
                            .aria_selected(is_selected)
                            .focusable()
                            .cursor_pointer()
                            .flex_shrink_0()
                            .h(nav_height)
                            .px(px(8.0))
                            .rounded(px(4.0))
                            .border_1()
                            .border_color(border_color)
                            .bg(bg)
                            .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
                            .flex_row_dir(cx)
                            .items_center()
                            .gap(px(10.0))
                            .text_color(fg)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.select_story(entry, window, cx);
                            }))
                            .child(div().w(px(3.0)).h(px(16.0)).rounded(px(2.0)).bg(pill_color))
                            .child(
                                Icon::new(entry.meta.icon)
                                    .filled(is_selected)
                                    .size(px(16.0))
                                    .color_spec(fg_role),
                            )
                            .child(TextBlock::body(entry.meta.title).color(fg_role))
                    })),
            )
            .child(ScrollBar::vertical(&self.sidebar_scroll).id("gallery-sidebar-scrollbar"));

        let toolbar = div()
            .id("gallery-toolbar")
            .w_full()
            .flex_row_dir(cx)
            .flex_wrap()
            .items_center()
            .gap(px(8.0))
            .px(px(20.0))
            .py(px(10.0))
            .border_b_1()
            .border_color(divider)
            .child(Self::toolbar_button(
                "shell-theme-light",
                "gallery.shell.theme.light",
                "Theme Light",
                "Light",
                self.mode == ThemeMode::Light,
                &theme,
                cx.listener(|this, _, _, cx| {
                    this.mode = ThemeMode::Light;
                    this.apply_theme(cx);
                }),
            ))
            .child(Self::toolbar_button(
                "shell-theme-dark",
                "gallery.shell.theme.dark",
                "Theme Dark",
                "Dark",
                self.mode == ThemeMode::Dark,
                &theme,
                cx.listener(|this, _, _, cx| {
                    this.mode = ThemeMode::Dark;
                    this.apply_theme(cx);
                }),
            ))
            .child(Self::toolbar_button(
                "shell-theme-hc",
                "gallery.shell.theme.high-contrast",
                "Theme High Contrast",
                "High Contrast",
                self.mode == ThemeMode::HighContrast,
                &theme,
                cx.listener(|this, _, _, cx| {
                    this.mode = ThemeMode::HighContrast;
                    this.apply_theme(cx);
                }),
            ))
            .child(Self::toolbar_button(
                "shell-density",
                "gallery.shell.density",
                "Toggle Compact Density",
                if self.density == Density::Compact {
                    "Compact"
                } else {
                    "Standard"
                },
                self.density == Density::Compact,
                &theme,
                cx.listener(|this, _, _, cx| {
                    this.density = match this.density {
                        Density::Standard => Density::Compact,
                        Density::Compact => Density::Standard,
                    };
                    this.apply_theme(cx);
                }),
            ))
            .child(Self::toolbar_button(
                "shell-direction",
                "gallery.shell.direction",
                "Toggle Right to Left",
                if self.direction == Direction::Rtl {
                    "RTL"
                } else {
                    "LTR"
                },
                self.direction == Direction::Rtl,
                &theme,
                cx.listener(|this, _, _, cx| {
                    this.direction = match this.direction {
                        Direction::Ltr => Direction::Rtl,
                        Direction::Rtl => Direction::Ltr,
                    };
                    this.apply_theme(cx);
                }),
            ))
            .child(Self::toolbar_button(
                "shell-backdrop",
                "gallery.shell.backdrop",
                "Toggle Mica Backdrop",
                if self.backdrop == MaterialBackdrop::Mica {
                    "Mica"
                } else {
                    "Solid"
                },
                self.backdrop == MaterialBackdrop::Mica,
                &theme,
                cx.listener(|this, _, _, cx| {
                    this.backdrop = match this.backdrop {
                        MaterialBackdrop::Mica => MaterialBackdrop::Solid,
                        _ => MaterialBackdrop::Mica,
                    };
                    this.apply_theme(cx);
                }),
            ))
            .child(Self::toolbar_button(
                "shell-accent-blue",
                "gallery.shell.accent.blue",
                "Accent Blue",
                "Blue",
                self.accent == AccentPreset::Blue,
                &theme,
                cx.listener(|this, _, _, cx| {
                    this.accent = AccentPreset::Blue;
                    this.apply_theme(cx);
                }),
            ))
            .child(Self::toolbar_button(
                "shell-accent-teal",
                "gallery.shell.accent.teal",
                "Accent Teal",
                "Teal",
                self.accent == AccentPreset::Teal,
                &theme,
                cx.listener(|this, _, _, cx| {
                    this.accent = AccentPreset::Teal;
                    this.apply_theme(cx);
                }),
            ))
            .child(Self::toolbar_button(
                "shell-accent-plum",
                "gallery.shell.accent.plum",
                "Accent Plum",
                "Plum",
                self.accent == AccentPreset::Plum,
                &theme,
                cx.listener(|this, _, _, cx| {
                    this.accent = AccentPreset::Plum;
                    this.apply_theme(cx);
                }),
            ))
            .child(Self::action_button(
                "shell-scroll-down",
                "gallery.shell.scroll-down",
                "Scroll Down",
                "Scroll Down",
                &theme,
                cx.listener(|this, _, _, cx| {
                    let current = this.story_scroll.offset();
                    let max_y = this.story_scroll.max_offset().y.max(px(0.0));
                    let next_y = (current.y - px(420.0)).max(-max_y).min(px(0.0));
                    this.story_scroll.set_offset(point(current.x, next_y));
                    cx.notify();
                }),
            ))
            .child(Self::action_button(
                "shell-scroll-top",
                "gallery.shell.scroll-top",
                "Scroll Top",
                "Scroll Top",
                &theme,
                cx.listener(|this, _, _, cx| {
                    this.story_scroll.set_offset(point(px(0.0), px(0.0)));
                    cx.notify();
                }),
            ));

        let main_pane = div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .child(toolbar)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .child(
                        div()
                            .id("gallery-story-scroll")
                            .size_full()
                            .min_h_0()
                            .overflow_y_scroll()
                            .track_scroll(&self.story_scroll)
                            .p(px(24.0))
                            .child(
                                Surface::layer().padding(px(24.0)).child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap(px(16.0))
                                        .child(
                                            div()
                                                .flex()
                                                .flex_col()
                                                .gap(px(4.0))
                                                .child(TextBlock::title(
                                                    self.active_story.meta.title,
                                                ))
                                                .child(
                                                    TextBlock::caption(
                                                        self.active_story.meta.description,
                                                    )
                                                    .wrap(true),
                                                ),
                                        )
                                        .child(self.active_view.clone()),
                                ),
                            ),
                    )
                    .child(ScrollBar::vertical(&self.story_scroll).id("gallery-story-scrollbar")),
            );

        Surface::window_backdrop().child(
            div()
                .size_full()
                .flex_row_dir(cx)
                .child(sidebar)
                .child(main_pane),
        )
    }
}
