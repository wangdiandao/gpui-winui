# GPUI WinUI

[English](README.md) | 中文

基于 GPUI Kit 中 `gpui-base` 的 WinUI 3（Fluent Design System）风格 GPUI 控件库。本项目面向 Rust 原生桌面应用，构建 Windows 11 语义色彩、材质层次、排版阶梯、圆角几何、阴影与高程描边以及 Fluent 动效，并由 `gpui-base` 提供可复用的输入、焦点、无障碍语义、滚动和窗口基础设施。

> 设计来源：[WinUI 3 与 Windows App SDK](https://learn.microsoft.com/en-us/windows/apps/winui/winui3/) 及 [Windows 应用设计指南](https://learn.microsoft.com/en-us/windows/apps/design/)。

## 设计概览

GPUI WinUI 将纯 Rust 主题与 Token、GPUI/`gpui-base` 渲染适配层、核心 WinUI 3 控件以及可选桌面组件族清晰分层：

- **主题与材质体系。** 语义化的浅色（Light）、深色（Dark）和高对比度（High Contrast）调色板，系统强调色阶梯（`AccentLight1`–`AccentLight3`、`Accent`、`AccentDark1`–`AccentDark3`），带跨平台纯色回退的 Mica / Mica Alt / Acrylic / Smoke 材质表面，Windows 排版阶梯（优先 `Segoe UI Variable`，并内置 CJK 与跨平台字体回退），`ControlCornerRadius` / `OverlayCornerRadius` 圆角体系，方向性高程描边与阴影，Fluent 时序/缓动动效，以及 `Standard` / `Compact` 密度模式。
- **受控且可访问的架构。** 应用持有业务数据与稳定标识；`gpui-base` 负责文本编辑、焦点遍历、滚动、范围计算和浮层基础设施；GPUI WinUI 负责 WinUI 3 视觉呈现、Fluent 交互状态、材质绘制与组合控件行为。
- **贴合 Windows 11 原生体验并兼顾跨平台。** 以 Windows 11 x64（MSVC、DirectX、UI Automation、讲述人、系统强调色、Mica/Acrylic 背景材质、贴靠布局）为首要设计目标，同时在 macOS 和 Linux 上提供一致的 GPUI 渲染与符合宿主习惯的标题栏适配。

## 组件族与特性

公开门面 crate `gpui-winui` 默认启用核心 WinUI 3 控件组（`full`），并将专用组件族与主题扩展组织为按需启用的 Cargo 特性：

- **基础输入与选择（`actions`、`selection`）。** `Button`（Standard、Accent、Subtle）、`HyperlinkButton`、`RepeatButton`、`ToggleButton`、`DropDownButton`、`SplitButton`、`ToggleSplitButton`、`CheckBox`、`RadioButton`、`RadioButtons`、`ToggleSwitch`、`Slider`、`RatingControl` 与 `ComboBox`。
- **文本与数值输入（`inputs`）。** `TextBlock`、`TextBox`、`PasswordBox`、`AutoSuggestBox` 与 `NumberBox`。
- **表面、状态与反馈（`display`、`surfaces`、`feedback`）。** `Icon`（`FontIcon` / `SymbolIcon` / `PathIcon`）、`PersonPicture`、`InfoBadge`、`InfoBar`、`ProgressBar`、`ProgressRing`、`ToolTip`、`Surface` / `Card` / `Border`、`Divider`、`Expander`、`SplitView` 与 `ScrollBar`。
- **对话框、浮出控件与导航（`overlays`、`navigation`）。** `ContentDialog`、`Flyout`、`MenuFlyout`、`TeachingTip`、`NavigationView`、`BreadcrumbBar`、`TabView` 与 `SelectorBar` / `Pivot`。

按需启用的可选组件与主题特性设计如下：

| 特性 | 覆盖范围 |
| --- | --- |
| `collections` | `ListView`、`GridView`、`TreeView`、`DataGrid`、`FlipView`、`PipsPager`、`SwipeControl` 与 `RefreshContainer` |
| `menus-toolbars` | `MenuBar`、`CommandBar`、`CommandBarFlyout`、`AppBarButton`、`AppBarToggleButton` 与 `AppBarSeparator` |
| `settings` | Windows 11 `SettingsCard` 与 `SettingsExpander` 设置页控件 |
| `date-time` | `CalendarView`、`CalendarDatePicker`、`DatePicker` 与 `TimePicker` |
| `color-picker` | WinUI 3 `ColorPicker` 色谱、通道滑块与数值输入 |
| `rich-text` | 可选中的 `RichTextBlock` 以及结构化 Markdown/HTML 富文本视图 |
| `window-chrome` | 支持 Mica/Mica Alt 融合与窗口控制按钮的 WinUI 3 `TitleBar` 及跨平台标题栏适配 |
| `system-accent` | 系统强调色阶梯派生与操作系统外观/强调色同步 |
| `serde` | `WinUiTheme` 与主题覆盖数据的序列化 |

控件结构、变体、状态、键盘交互契约与 `gpui-base` 映射见[组件规格](docs/component.zh.md)。

## 使用模型

应用启动时通过 `gpui_winui::init` 安装主题、初始化 `gpui-base` 并注册组件按键绑定，再通过 `WinUiRoot::open_window` 打开窗口：

```rust
use gpui_winui::{Button, ButtonStyle};

let save = Button::new("save", "Save")
    .style(ButtonStyle::Accent)
    .on_click(|_, _| println!("Save requested"));
```

初始化流程、`ThemeScope`、`WinUiStrings`、Fluent 图标集成、精简特性切片和无头 UI 测试设计见[下游集成设计](docs/integration.zh.md)。

## 项目文档

- [文档索引](docs/index.zh.md)
- [设计依据](docs/design-sources.zh.md)
- [架构与依赖](docs/architecture.zh.md)
- [纯主题](docs/theme/theme.zh.md)
- [Token 分类与索引](docs/theme/token-index.zh.md)
- [组件规格](docs/component.zh.md)
- [下游集成设计](docs/integration.zh.md)
- [开发规范](docs/development.zh.md)
- [贡献指南](CONTRIBUTING.zh.md)

## 许可证

项目原创代码和文档采用 [Apache-2.0](LICENSE)。引用的规范、上游库与图标资源说明见[第三方声明](THIRD_PARTY_NOTICES.zh.md)。
