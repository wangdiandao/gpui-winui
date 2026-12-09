# 集成

[English](integration.md) | 中文

<a id="dependencies"></a>

## 依赖

应用依赖 `gpui-winui` 以及[设计来源](design-sources.zh.md#gpui-与-base)中列出的精确 GPUI 包版本，使 Cargo 只解析出一份 GPUI。

默认的 `full` 特性启用全部控件分组。只需部分控件的应用可关闭默认特性，并启用所用的[功能分组](component.zh.md#功能分组)。

<a id="theme"></a>

## 主题

`gpui_winui::theme` 重导出 `gpui-winui-theme`。`Theme` 为一个变体解析资源，见[主题](theme/theme.zh.md)。

<a id="application-setup"></a>

## 应用初始化

先调用一次 `gpui_winui::init`，再用 `WinUiRoot::open_window` 打开窗口：

```rust
use gpui::{AppContext, WindowOptions};
use gpui_winui::{SystemBackdrop, WinUiRoot};

# struct MyView;
# impl gpui::Render for MyView {
#     fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::Context<Self>) -> impl gpui::IntoElement { gpui::div() }
# }
fn open(cx: &mut gpui::App) {
    gpui_winui::init(cx);
    WinUiRoot::open_window(WindowOptions::default(), SystemBackdrop::Mica, cx, |_, cx| cx.new(|_| MyView))
        .detach();
}
```

- `init` 初始化 `gpui-base` 并安装主题。主题跟随系统的浅色或深色设置、强调色与 Windows 对比度主题；`set_requested_theme` 与 `set_density` 可覆盖变体与密度。
- `open_window` 用 `gpui-base` 的根包裹视图，由它承载弹出层与对话框。平台支持时窗口使用指定的系统背景材质（Mica 需要 Windows 11 22H2 或更高版本），否则使用 `SolidBackgroundFillColorBase` 画刷。
- 窗口根设置默认文本样式：Body 字号的 Segoe UI Variable，颜色为 `TextFillColorPrimaryBrush`。
