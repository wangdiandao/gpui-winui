//! Port of WinUI-Gallery `Samples/SystemBackdrops/SystemBackdropsPage.xaml` and
//! its windows `SampleSupport/SamplePages/SampleBuiltInSystemBackdropsWindow.xaml`
//! and `SampleSystemBackdropsWindow.xaml`. Each "Show window" button opens a
//! window whose backdrop and theme can be changed. Backdrops GPUI cannot apply
//! report themselves unsupported, and the windows fall back as upstream does.

use gpui::{
    AnyView, App, AppContext, Context, Hsla, IntoElement, ParentElement, Render, SharedString,
    Styled, TitlebarOptions, Window, WindowOptions, div, px,
};
use gpui_winui::{
    Button, ComboBox, Inline, RequestedTheme, Run, SystemBackdrop, TextBlock, TextWrapping,
    ThemeScope, WinUiRoot, active_theme, paint::hsla, theme::keys,
};

use crate::{control_example::ControlExample, resources::named, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| SystemBackdropsPage).into()
}

struct SystemBackdropsPage;

/// Builds inlines from text where `\n` is a `LineBreak` and `*…*` is a
/// `FontWeight="Bold"` run.
fn inlines(text: &str) -> Vec<Inline> {
    let mut result = Vec::new();
    for (index, line) in text.split('\n').enumerate() {
        if index > 0 {
            result.push(Inline::LineBreak);
        }
        for (part, segment) in line.split('*').enumerate() {
            if segment.is_empty() {
                continue;
            }
            result.push(if part % 2 == 1 {
                Run::new(segment.to_owned())
                    .font_weight(gpui::FontWeight::BOLD.0)
                    .into()
            } else {
                Inline::text(segment.to_owned())
            });
        }
    }
    result
}

const BACKDROP_TYPES: &str = "A window can use one of the following system backdrops:\n1. *Mica* — An opaque material that samples the desktop wallpaper once to tint the window background. Best for main app windows.\n2. *Mica Alt* — A variant of Mica with stronger tinting. Recommended for apps with a tabbed title bar.\n3. *Desktop Acrylic (Base)* — A semi-transparent material that shows a blurred view of the content behind the window.\n4. *Desktop Acrylic (Thin)* — A lighter variant of Desktop Acrylic with more transparency.\n\n*Mica vs. Acrylic:* Mica is opaque and renders the desktop wallpaper within the window background. Desktop Acrylic is semi-transparent and reveals a blurred view of what is behind the window in real-time. Mica is more performant because it captures the wallpaper only once, while Acrylic updates continuously.\n\nThere are three backdrop types in the API:\n• *SystemBackdrop* — The base class of every backdrop type.\n• *MicaBackdrop* — Applies the Mica material. Set the Kind property to switch between Base and Alt.\n• *DesktopAcrylicBackdrop* — Applies the Desktop Acrylic material (Base type only).\n\nAll Mica variants require Windows 11 build 22000 or later. In-app acrylic (AcrylicBrush) is a separate XAML brush used within UI elements, not a window backdrop.";

const MICA_CONTROLLER: &str = "MicaController provides a customizable way to apply the Mica material. You can modify: FallbackColor, Kind, LuminosityOpacity, TintColor, and TintOpacity.\n\nThere are 2 kinds of Mica:\n1. *Base* — The default, lighter appearance.\n2. *Alt* — A darker appearance with stronger tinting of the desktop wallpaper.\n";

const ACRYLIC_CONTROLLER: &str = "DesktopAcrylicController provides a customizable way to apply the Desktop Acrylic material. It supports the same customization properties as MicaController.\n\nThere are 2 kinds of Desktop Acrylic:\n1. *Base* — The default, darker appearance with less transparency.\n2. *Thin* — A lighter appearance with more transparency.\n\nNote: DesktopAcrylicBackdrop always uses the Base kind. To use the Thin kind, you must use DesktopAcrylicController directly.";

/// `BackdropType` of the sample windows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BackdropType {
    None,
    Mica,
    MicaAlt,
    Acrylic,
    AcrylicThin,
}

impl BackdropType {
    fn name(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Mica => "Mica",
            Self::MicaAlt => "MicaAlt",
            Self::Acrylic => "Acrylic",
            Self::AcrylicThin => "AcrylicThin",
        }
    }

    fn system_backdrop(self) -> SystemBackdrop {
        match self {
            Self::None => SystemBackdrop::None,
            Self::Mica => SystemBackdrop::Mica,
            Self::MicaAlt => SystemBackdrop::MicaAlt,
            // DesktopAcrylicKind.Thin is a controller setting on the same material.
            Self::Acrylic | Self::AcrylicThin => SystemBackdrop::DesktopAcrylic,
        }
    }
}

/// `SampleBuiltInSystemBackdropsWindow` (`controller: false`, the `SystemBackdrop`
/// property) or `SampleSystemBackdropsWindow` (`controller: true`, the
/// `MicaController`/`DesktopAcrylicController` APIs).
struct BackdropWindow {
    controller: bool,
    allowed: Vec<BackdropType>,
    selected: usize,
    current: BackdropType,
    status: String,
    theme: usize,
}

impl BackdropWindow {
    fn open(controller: bool, allowed: Vec<BackdropType>, cx: &mut App) {
        let options = WindowOptions {
            titlebar: Some(TitlebarOptions {
                title: Some("SystemBackdrop sample window".into()),
                ..Default::default()
            }),
            ..Default::default()
        };
        WinUiRoot::open_window(options, SystemBackdrop::None, cx, move |window, cx| {
            cx.new(|cx| {
                let mut this = Self {
                    controller,
                    allowed,
                    selected: 0,
                    current: BackdropType::None,
                    status: String::new(),
                    theme: 0,
                };
                // backdropComboBox.SelectedIndex = 0 applies the first backdrop.
                let first = this.allowed[0];
                this.set_backdrop(first, window, cx);
                this
            })
        })
        .detach();
    }

    /// `SetBackdrop`: tries the requested backdrop, then its fallbacks.
    fn set_backdrop(&mut self, mut kind: BackdropType, window: &mut Window, cx: &mut App) {
        self.current = BackdropType::None;
        self.status.clear();
        let mut backdrop = SystemBackdrop::None;
        for mica in [BackdropType::Mica, BackdropType::MicaAlt] {
            if kind == mica {
                if mica.system_backdrop().is_supported() {
                    self.current = kind;
                    backdrop = mica.system_backdrop();
                } else {
                    kind = BackdropType::Acrylic;
                    self.status.push_str(&format!(
                        "  {} isn't supported. Trying Acrylic.",
                        mica.name()
                    ));
                }
            }
        }
        for (acrylic, message) in [
            (
                BackdropType::Acrylic,
                if self.controller {
                    "Acrylic Base"
                } else {
                    "Acrylic"
                },
            ),
            (BackdropType::AcrylicThin, "Acrylic Thin"),
        ] {
            if kind == acrylic {
                if acrylic.system_backdrop().is_supported() {
                    self.current = kind;
                    backdrop = acrylic.system_backdrop();
                } else {
                    self.status.push_str(&format!(
                        "  {message} isn't supported. Switching to default color."
                    ));
                }
            }
        }
        WinUiRoot::set_backdrop(backdrop, window, cx);
    }

    fn requested_theme(&self) -> RequestedTheme {
        match self.theme {
            1 => RequestedTheme::Light,
            2 => RequestedTheme::Dark,
            _ => RequestedTheme::Default,
        }
    }

    /// `SetNoneBackdropBackground`.
    fn background(&self) -> Option<Hsla> {
        if self.current != BackdropType::None {
            return None;
        }
        match self.theme {
            1 => Some(hsla(named("White").representative_color())),
            2 => Some(hsla(named("Black").representative_color())),
            _ => None,
        }
    }
}

impl Render for BackdropWindow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let page = entity.clone();
        let backdrops = ComboBox::new("backdropComboBox")
            .header("Current backdrop ")
            .items(self.allowed.iter().map(|kind| kind.name()))
            .selected_index(Some(self.selected))
            .on_selection_changed(move |index, window, cx| {
                page.update(cx, |this, cx| {
                    this.selected = index.unwrap_or(0);
                    let kind = this.allowed[this.selected];
                    this.set_backdrop(kind, window, cx);
                    cx.notify();
                })
            });
        let page = entity;
        let themes = ComboBox::new("themeComboBox")
            .header("Window theme ")
            .items(["Use system setting", "Light", "Dark"])
            .selected_index(Some(self.theme))
            .on_selection_changed(move |index, _, cx| {
                page.update(cx, |this, cx| {
                    this.theme = index.unwrap_or(0);
                    cx.notify();
                })
            });
        let status: SharedString = self.status.clone().into();
        let background = self.background();
        let content = ThemeScope::new(WindowContent {
            status,
            background,
            backdrops: backdrops.into_any_element(),
            themes: themes.into_any_element(),
        })
        .requested_theme(self.requested_theme());
        div().size_full().child(content)
    }
}

/// The window content, rendered inside the window's requested theme.
#[derive(IntoElement)]
struct WindowContent {
    status: SharedString,
    background: Option<Hsla>,
    backdrops: gpui::AnyElement,
    themes: gpui::AnyElement,
}

impl gpui::RenderOnce for WindowContent {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = active_theme(cx);
        let mut root = div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .text_color(hsla(theme.color(keys::TEXT_FILL_COLOR_PRIMARY_BRUSH)));
        if let Some(background) = self.background {
            root = root.bg(background);
        }
        // Row 0 (32 px) is the title bar; row 1 centers the StackPanel (Spacing="20").
        root.child(
            div()
                .flex()
                .flex_col()
                .items_stretch()
                .gap(px(20.0))
                .child(div().flex().justify_center().child(self.status))
                .child(self.backdrops)
                .child(self.themes),
        )
    }
}

fn example(id: &'static str, text: &str, on_click: fn(&mut App)) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .child(TextBlock::inlines(inlines(text)).wrapping(TextWrapping::WrapWholeWords))
        .child(
            div().mt(px(10.0)).flex().child(
                Button::new(id)
                    .content("Show window")
                    .on_click(move |_, _, cx| on_click(cx)),
            ),
        )
}

impl Render for SystemBackdropsPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "backdrop-types",
                    sample_definition!("SystemBackdrops/SystemBackdropsBackdropTypes.txt"),
                )
                .example(example("createBuiltInWindow", BACKDROP_TYPES, |cx| {
                    // createBuiltInWindow_Click, then SetBackdrop(BackdropType.Mica).
                    BackdropWindow::open(
                        false,
                        vec![
                            BackdropType::Mica,
                            BackdropType::MicaAlt,
                            BackdropType::Acrylic,
                            BackdropType::None,
                        ],
                        cx,
                    )
                }))
                .source(include_str!("system_backdrops.rs")),
            )
            .child(
                ControlExample::new(
                    "mica-controller",
                    sample_definition!("SystemBackdrops/SystemBackdropsMicacontroller.txt"),
                )
                .example(example("createCustomMicaWindow", MICA_CONTROLLER, |cx| {
                    BackdropWindow::open(
                        true,
                        vec![
                            BackdropType::Mica,
                            BackdropType::MicaAlt,
                            BackdropType::None,
                        ],
                        cx,
                    )
                }))
                .source(include_str!("system_backdrops.rs")),
            )
            .child(
                ControlExample::new(
                    "acrylic-controller",
                    sample_definition!(
                        "SystemBackdrops/SystemBackdropsDesktopacryliccontroller.txt"
                    ),
                )
                .example(example(
                    "createCustomDesktopAcrylicWindow",
                    ACRYLIC_CONTROLLER,
                    |cx| {
                        BackdropWindow::open(
                            true,
                            vec![
                                BackdropType::Acrylic,
                                BackdropType::AcrylicThin,
                                BackdropType::None,
                            ],
                            cx,
                        )
                    },
                ))
                .source(include_str!("system_backdrops.rs")),
            )
    }
}
