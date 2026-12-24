# GPUI WinUI

[English](README.md) | 中文

<img src="https://raw.githubusercontent.com/wangdiandao/gpui-winui/main/assets/icon/gpui-winui.svg?sanitize=true" width="96" height="96" alt="GPUI WinUI 图标">

[![crates.io](https://img.shields.io/crates/v/gpui-winui)](https://crates.io/crates/gpui-winui)
[![docs.rs](https://img.shields.io/docsrs/gpui-winui)](https://docs.rs/gpui-winui)
[![CI](https://github.com/wangdiandao/gpui-winui/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/wangdiandao/gpui-winui/actions/workflows/ci.yml)

面向 Rust [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui) 原生桌面应用的 WinUI 3 控件库。

[官网](https://wangdiandao.github.io/gpui-winui/zh-CN/) | [快速开始](https://wangdiandao.github.io/gpui-winui/zh-CN/docs/integration/) | [控件](https://wangdiandao.github.io/gpui-winui/zh-CN/controls/) | [API 参考](https://docs.rs/gpui-winui)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/wangdiandao/gpui-winui/main/website/public/gallery/home-dark.webp">
  <img src="https://raw.githubusercontent.com/wangdiandao/gpui-winui/main/website/public/gallery/home-light.webp" alt="GPUI WinUI Gallery">
</picture>

<a id="what-you-get"></a>

## 特点

- **WinUI 3 控件。**13 组共 80 多个控件，从按钮、文本框到 `NavigationView`、`TabView`、`TableView` 与 `CalendarView`。每个控件都移植自对应的 WinUI 模板，部件、视觉状态与动画保持一致。
- **WinUI 主题资源。**颜色、尺寸、圆角与时长由 [microsoft-ui-xaml](https://github.com/microsoft/microsoft-ui-xaml) 的资源字典生成，覆盖浅色、深色与高对比度。
- **系统集成。**主题跟随系统的明暗设置、强调色与 Windows 对比度主题；窗口在支持的系统上使用 Mica。
- **键盘、输入法与无障碍。**文本输入、焦点与滚动基于 [GPUI Kit](https://github.com/longbridge/gpui-kit) 的 `gpui-base`，控件提供与 WinUI 对应控件一致的角色与状态。

<a id="get-started"></a>

## 快速开始

GPUI WinUI 需要 Rust 1.100 或更高版本。应用必须使用相同的 GPUI 版本，因此需要锁定：

```toml
[dependencies]
gpui = { package = "gpui-pre", version = "=0.3.16" }
gpui_platform = { package = "gpui-pre-platform", version = "=0.3.16", features = ["font-kit", "x11", "wayland", "runtime_shaders"] }
gpui-winui = "0.1.0"
```

初始化一次主题，然后用 `WinUiRoot` 打开窗口：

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

平台要求、主题与密度参见[集成指南](https://github.com/wangdiandao/gpui-winui/blob/main/docs/integration.zh.md)。

<a id="try-the-gallery"></a>

## Gallery 应用

Gallery 移植自 [WinUI 3 Gallery](https://github.com/microsoft/WinUI-Gallery)，展示每个控件及其 Rust 源码：

```sh
git clone https://github.com/wangdiandao/gpui-winui
cd gpui-winui
cargo gallery
```

<a id="controls"></a>

## 控件

所有分组默认启用。若只需部分控件，请设置 `default-features = false` 并启用所需分组。

| Feature | 包含的控件 |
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

完整列表见[控件指南](https://github.com/wangdiandao/gpui-winui/blob/main/docs/component.zh.md)。

<a id="platforms"></a>

## 平台

Windows 11 是主要平台，每个控件都在该平台与 WinUI 3 Gallery 对照。macOS 与 Linux 在 CI 中构建并测试。Mica、Segoe 字体与对比度主题仅 Windows 提供；其他系统使用纯色背景与系统已有字体。

<a id="versions"></a>

## 版本

GPUI WinUI 尚处早期。1.0 之前，次版本可能更改 API；参见[变更日志](https://github.com/wangdiandao/gpui-winui/blob/main/CHANGELOG.md)与[版本规则](https://github.com/wangdiandao/gpui-winui/blob/main/docs/release.zh.md)。

<a id="contributing"></a>

## 贡献

请阅读[贡献指南](https://github.com/wangdiandao/gpui-winui/blob/main/CONTRIBUTING.zh.md)与[文档索引](https://github.com/wangdiandao/gpui-winui/blob/main/docs/index.zh.md)。

<a id="license"></a>

## 许可证

[Apache-2.0](https://github.com/wangdiandao/gpui-winui/blob/main/LICENSE)。部分内容源自采用 MIT 许可证的 Microsoft 项目，参见[第三方声明](https://github.com/wangdiandao/gpui-winui/blob/main/THIRD_PARTY_NOTICES.zh.md)。本项目与 Microsoft 无关联，也未获其认可。
