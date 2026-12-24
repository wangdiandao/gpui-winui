# GPUI WinUI

English | [中文](README.zh.md)

<img src="https://raw.githubusercontent.com/wangdiandao/gpui-winui/main/assets/icon/gpui-winui.svg?sanitize=true" width="96" height="96" alt="GPUI WinUI icon">

[![crates.io](https://img.shields.io/crates/v/gpui-winui)](https://crates.io/crates/gpui-winui)
[![docs.rs](https://img.shields.io/docsrs/gpui-winui)](https://docs.rs/gpui-winui)
[![CI](https://github.com/wangdiandao/gpui-winui/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/wangdiandao/gpui-winui/actions/workflows/ci.yml)

WinUI 3 controls for native desktop apps written in Rust with [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui).

[Website](https://wangdiandao.github.io/gpui-winui/) | [Get started](https://wangdiandao.github.io/gpui-winui/docs/integration/) | [Controls](https://wangdiandao.github.io/gpui-winui/controls/) | [API reference](https://docs.rs/gpui-winui)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/wangdiandao/gpui-winui/main/website/public/gallery/home-dark.webp">
  <img src="https://raw.githubusercontent.com/wangdiandao/gpui-winui/main/website/public/gallery/home-light.webp" alt="GPUI WinUI Gallery">
</picture>

<a id="特点"></a>

## What you get

- **WinUI 3 controls.** More than 80 controls in 13 groups, from buttons and text boxes to `NavigationView`, `TabView`, `TableView`, and `CalendarView`. Each is ported from its WinUI template with the same parts, visual states, and animations.
- **WinUI theme resources.** Colors, sizes, corner radii, and timings are generated from the [microsoft-ui-xaml](https://github.com/microsoft/microsoft-ui-xaml) resource dictionaries for Light, Dark, and High Contrast.
- **System integration.** The theme follows the light or dark setting, the accent color, and Windows contrast themes. Windows use Mica where the system supports it.
- **Keyboard, input methods, and accessibility.** Text input, focus, and scrolling build on [GPUI Kit](https://github.com/longbridge/gpui-kit)'s `gpui-base`, and controls expose the roles and states of their WinUI counterparts.

<a id="快速开始"></a>

## Get started

GPUI WinUI needs Rust 1.100 or later. Your app must use the same GPUI version, so pin it:

```toml
[dependencies]
gpui = { package = "gpui-pre", version = "=0.3.16" }
gpui_platform = { package = "gpui-pre-platform", version = "=0.3.16", features = ["font-kit", "x11", "wayland", "runtime_shaders"] }
gpui-winui = "0.1.0"
```

Install the theme once, then open windows with `WinUiRoot`:

```rust,no_run
use gpui::*;
use gpui_winui::{Button, ButtonStyle, SystemBackdrop, WinUiRoot};

struct Hello;

impl Render for Hello {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(
                Button::new("hello")
                    .style(ButtonStyle::Accent)
                    .content("Hello, WinUI")
                    .on_click(|_, _, _| println!("Clicked")),
            )
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        gpui_winui::init(cx);
        WinUiRoot::open_window(
            WindowOptions::default(),
            SystemBackdrop::Mica,
            cx,
            |_, cx| cx.new(|_| Hello),
        )
        .detach();
    });
}
```

See [Integration](https://github.com/wangdiandao/gpui-winui/blob/main/docs/integration.md) for platform requirements, themes, and density.

<a id="gallery-应用"></a>

## Try the Gallery

The Gallery is a port of the [WinUI 3 Gallery](https://github.com/microsoft/WinUI-Gallery) and shows every control with its Rust source:

```sh
git clone https://github.com/wangdiandao/gpui-winui
cd gpui-winui
cargo gallery
```

<a id="控件"></a>

## Controls

All groups are on by default. To build fewer controls, set `default-features = false` and enable the groups you need.

| Feature | Controls include |
| --- | --- |
| `basic-input` | Button, CheckBox, ComboBox, ColorPicker, RadioButtons, Slider, ToggleSwitch |
| `text` | TextBox, PasswordBox, NumberBox, AutoSuggestBox, RichEditBox |
| `collections` | ListView, GridView, ItemsView, TreeView, TableView, FlipView |
| `date-time` | CalendarView, CalendarDatePicker, DatePicker, TimePicker |
| `dialogs-flyouts` | ContentDialog, Flyout, MenuFlyout, Popup, TeachingTip |
| `menus-toolbars` | CommandBar, CommandBarFlyout, MenuBar, AppBarButton, SwipeControl |
| `navigation` | NavigationView, TabView, BreadcrumbBar, SelectorBar, Pivot |
| `status-info` | InfoBar, InfoBadge, ProgressBar, ProgressRing, ToolTip |
| `scrolling` | ScrollView, AnnotatedScrollBar, PipsPager, SemanticZoom |
| `layout` | Expander, Grid, SplitView, StackPanel, WrapPanel, Viewbox |
| `media` | Image, PersonPicture |
| `styles` | AcrylicBrush, AnimatedIcon, IconElement, Shape, ThemeShadow |
| `windowing` | TitleBar, AppWindowTitleBar |

The [controls guide](https://github.com/wangdiandao/gpui-winui/blob/main/docs/component.md) has the full list.

<a id="平台"></a>

## Platforms

Windows 11 is the main platform, and every control is compared with the WinUI 3 Gallery there. macOS and Linux are built and tested in CI. Mica, the Segoe fonts, and contrast themes exist only on Windows; other systems use solid backgrounds and the fonts they have.

<a id="版本"></a>

## Versions

GPUI WinUI is new. Before 1.0, a minor release may change the API; see the [changelog](https://github.com/wangdiandao/gpui-winui/blob/main/CHANGELOG.md) and the [version policy](https://github.com/wangdiandao/gpui-winui/blob/main/docs/release.md).

<a id="贡献"></a>

## Contributing

Read [Contributing](https://github.com/wangdiandao/gpui-winui/blob/main/CONTRIBUTING.md) and the [documentation index](https://github.com/wangdiandao/gpui-winui/blob/main/docs/index.md).

<a id="许可证"></a>

## License

[Apache-2.0](https://github.com/wangdiandao/gpui-winui/blob/main/LICENSE). Parts are derived from MIT-licensed Microsoft projects; see the [third-party notices](https://github.com/wangdiandao/gpui-winui/blob/main/THIRD_PARTY_NOTICES.md). This project is not affiliated with or endorsed by Microsoft.
