# 集成

[English](integration.md) | 中文

本页说明如何从空的 Cargo 项目得到一个带有 WinUI 按钮的窗口。

<a id="prerequisites"></a>

## 前提条件

Rust 1.100 或更高版本，以及各平台的构建工具：

- **Windows：**MSVC 工具链，需要 Visual Studio 生成工具的“使用 C++ 的桌面开发”工作负载与 Windows SDK。Windows 11 是参考平台。
- **macOS：**Xcode 命令行工具（`xcode-select --install`）。下文的 `runtime_shaders` 特性在应用启动时编译 Metal 着色器，因此不需要完整的 Xcode。
- **Linux：**Vulkan 驱动，以及 GPUI 所链接库的开发包。在 Ubuntu 24.04 上：

```sh
sudo apt-get install clang pkg-config libfontconfig-dev libwayland-dev libxkbcommon-x11-dev libx11-xcb-dev libssl-dev libzstd-dev libasound2-dev libvulkan1 mesa-vulkan-drivers
```

<a id="dependencies"></a>

## 依赖

用 `cargo new my-app` 创建项目，并将其 `Cargo.toml` 设为：

```toml
[package]
name = "my-app"
version = "0.1.0"
edition = "2024"

[dependencies]
gpui = { package = "gpui-pre", version = "=0.3.16" }
gpui_platform = { package = "gpui-pre-platform", version = "=0.3.16", features = ["font-kit", "x11", "wayland", "runtime_shaders"] }
gpui-winui = "0.1.0"

[profile.dev]
opt-level = 1
```

- `gpui-pre` 与 `gpui-pre-platform` 是 GPUI 在 crates.io 上的包，`package` 键将它们以 `gpui` 与 `gpui_platform` 之名导入。请保持[设计来源](design-sources.zh.md#gpui-与-base)中列出的精确版本：换用其他版本时，Cargo 会报告冲突，或构建出类型不匹配的第二份 GPUI。
- `gpui-pre-platform` 的这些特性在每个平台上都可以启用。`font-kit` 在 macOS 上渲染文本，`runtime_shaders` 作用于 macOS，`x11` 与 `wayland` 选择 Linux 窗口系统。
- `opt-level = 1` 使调试构建保持流畅：未优化的 GPUI 绘制一帧的时间约为两倍。

默认的 `full` 特性启用全部控件分组。只需部分控件的应用可关闭默认特性，并启用所用的[功能分组](component.zh.md#功能分组)：

```toml
gpui-winui = { version = "0.1.0", default-features = false, features = ["basic-input", "text"] }
```

<a id="application-setup"></a>

## 应用初始化

替换 `src/main.rs`，然后用 `cargo run` 启动应用：

```rust
use gpui::{
    App, AppContext, Bounds, Context, IntoElement, ParentElement, Render, Styled, Window,
    WindowBounds, WindowOptions, div, px, size,
};
use gpui_winui::{Button, ButtonStyle, SystemBackdrop, WinUiRoot};

struct Counter {
    count: usize,
}

impl Render for Counter {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(12.0))
            .child(format!("Clicked {} times", self.count))
            .child(
                Button::new("click-me")
                    .style(ButtonStyle::Accent)
                    .content("Click me")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.count += 1;
                        cx.notify();
                    })),
            )
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        gpui_winui::init(cx);
        let bounds = Bounds::centered(None, size(px(480.0), px(320.0)), cx);
        WinUiRoot::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            SystemBackdrop::Mica,
            cx,
            |_, cx| cx.new(|_| Counter { count: 0 }),
        )
        .detach();
        cx.activate(true);
    });
}
```

- `gpui_winui::init` 初始化 `gpui-base` 并安装主题，在打开窗口前调用一次。主题跟随系统的浅色或深色设置，在 Windows 上还跟随强调色与对比度主题；`set_requested_theme`、`set_density` 与 `set_accent_colors` 可覆盖变体、密度与强调色。
- `WinUiRoot::open_window` 用 `gpui-base` 的根包裹视图，由它承载弹出层与对话框，每个窗口都应由它打开。平台支持时窗口使用指定的系统背景材质（Mica 需要 Windows 11 22H2 或更高版本），否则使用 `SolidBackgroundFillColorBaseBrush` 画刷。
- 窗口根设置默认文本样式：Body 字号的 Segoe UI Variable，颜色为 `TextFillColorPrimaryBrush`。
- 控件是受控的：控件通过回调报告变化，由视图保存新值、调用 `cx.notify()`，并在渲染时将该值传回控件。
- 在 Windows 与 Linux 上，关闭最后一个窗口会退出应用。在 macOS 上应用会与其他 macOS 应用一样继续运行；调用 `cx.set_quit_mode(QuitMode::LastWindowClosed)` 可使其同样退出。

Windows 发布构建会打开控制台窗口，除非 `src/main.rs` 以 `#![windows_subsystem = "windows"]` 开头。

[Gallery](../apps/gallery/) 展示每个控件及其示例的 Rust 源码。在本仓库的检出中用 `cargo gallery` 运行。

<a id="fonts-and-icons"></a>

## 字体与图标

GPUI WinUI 按名称引用 Windows 系统字体；字体许可不允许随附，因此不包含这些字体。

- **文本**依次使用 Segoe UI Variable 与 Segoe UI。两者均未安装时（例如 macOS 与 Linux），GPUI 使用系统字体。
- **图标**是 Segoe Fluent Icons（随 Windows 11 提供）或 Segoe MDL2 Assets（随 Windows 10 提供）的字形。macOS 与 Linux 没有这两种字体，字形图标在这些平台上显示为空白或占位符。动画图标、`PathIcon` 与图像图标的绘制不依赖字体，在所有平台上都能显示。

<a id="theme"></a>

## 主题

`gpui_winui::active_theme(cx)` 返回当前使用的 `Theme`；`gpui_winui::theme` 重导出 `gpui-winui-theme`，其中包含资源键与值类型，见[主题](theme/theme.zh.md)。
