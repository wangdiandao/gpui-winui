# 下游集成设计

[English](integration.md) | 中文

本文档说明下游 Rust 应用如何接入 `gpui-winui` 门面、配置 WinUI 3 主题与本地化文案、使用 Fluent 图标、按需裁剪 Cargo 特性以及编写无头 UI 测试。

<a id="application-setup-and-initialization"></a>

## 应用接入与初始化

下游应用通过 `gpui-winui` 接入，并与工作区保持精确一致的 GPUI 包版本配对（`gpui-pre = "=0.3.15"`、`gpui-pre-platform = "=0.3.15"`；直接使用 Base 原语时同步锁定 `gpui-base = "=0.12.0"`），以确保 Cargo 解析出统一的 `App`、`Window` 与 `Entity` 类型身份。见[设计依据](design-sources.zh.md#gpui-与-base)。

```rust
use gpui::{AppContext, Context, IntoElement, QuitMode, Render, Window, WindowOptions};
use gpui_winui::{Button, ButtonStyle, WinUiRoot, WinUiTheme};

struct Demo;

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        Button::new("save", "Save")
            .style(ButtonStyle::Accent)
            .on_click(|_, _| println!("Save requested"))
    }
}

fn main() {
    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx| {
            gpui_winui::init(WinUiTheme::default(), cx);
            WinUiRoot::open_window(WindowOptions::default(), cx, |_, cx| cx.new(|_| Demo))
                .expect("open WinUI window");
        });
}
```

- `gpui_winui::init(theme, cx)` 安装应用级 `WinUiTheme`、投影至 `gpui_base::Theme::global`、初始化 `gpui-base`、读取系统减弱动效与无障碍偏好，并为已启用的控件特性注册按键绑定。
- `WinUiRoot::open_window` 使用 `gpui_base::Root` 包装窗口根视图，使 `Flyout`、`MenuFlyout`、`ContentDialog`、`TeachingTip`、`ToolTip` 与焦点陷阱共享统一的窗口浮层宿主。
- 实体状态（`TextBoxState`、`MultiLineTextBoxState`、`SliderState`、`CalendarState`、`TimeFieldState`、`TreeState`）须在视图或模型中跨帧持久持有。

<a id="theme-scopes-and-os-synchronization"></a>

## 主题作用域与系统同步

- **应用级与窗口级主题：** `set_winui_theme(theme, cx)` 更新应用主题并投影至 `gpui_base::Theme::global`，不影响带独立覆盖的窗口；`set_window_winui_theme(theme, window, cx)` 为单个窗口设置独立主题。
- **子树作用域：** `ThemeScope::new(child).theme(theme).density(Density::Compact).direction(Direction::Rtl).strings(strings)` 可对局部子树按需覆盖主题、密度、方向与默认文案。延迟浮层（`Flyout`、`MenuFlyout`、`ContentDialog`、`TeachingTip`、`ToolTip`）自动继承触发处的 `ThemeScope` 而不篡改全局 Base 状态。独立使用的 `gpui-base` 控件可通过 `foundation::current_base_theme(window, cx)` 读取匹配的局部样式。
- **系统外观、高对比度、强调色与减弱动效同步：** `observe_system_theme(window, cx, ...)` 监听系统浅/深色切换、Windows 高对比度、减弱动效开关以及（启用 `system-accent` 时）Windows 系统强调色变更，仅在解析结果变化时重建并投影主题。
- **内置文案（`WinUiStrings`）：** 清除按钮、密码显示切换、导航面板切换、返回按钮、InfoBar 关闭、对话框默认关闭与窗口控制按钮等内置标签默认读取 `WinUiStrings`（支持 `set_winui_strings(strings, cx)` 全局覆盖或 `ThemeScope::strings(...)` 局部覆盖）；显式的组件级标签设置器始终优先。

<a id="fluent-iconography"></a>

## Fluent 图标集成

- **内置控件图标：** `Icon::new(IconName::...)` 渲染内置的 MIT 许可 Fluent UI System Icons SVG，无需注册字体或外部资源。图标自动继承插槽字号与前景色，支持 `.filled(true)` 切换填充样式、`.mirror_in_rtl(true)` 显式启用方向性 RTL 镜像，默认仅作装饰，设置 `.label(id, name)` 时暴露图像语义。
- **完整图标目录（`gpui-winui-icons`）：** 需要更大范围 Fluent UI System Icons 目录的应用可引入配套 crate `gpui-winui-icons`，将解析出的 SVG 字节传入 `Icon::svg_data(...)` 并在视图状态中缓存复用。
- **Windows 系统字形字体（`FontIcon`）：** 面向 Windows 11 的应用可通过 `FontIcon::new('\u{E713}')` 按码位引用系统自带的 `Segoe Fluent Icons` 字体，而无需随应用打包微软专有字体。

<a id="minimal-feature-slices"></a>

## 按需特性裁剪

`gpui-winui` 门面默认启用 `full`（全部核心 WinUI 3 分组：`display`、`actions`、`selection`、`inputs`、`surfaces`、`feedback`、`overlays`、`navigation`）。应用可关闭 `default-features = false`，仅启用所需核心分组或可选组件族（`collections`、`menus-toolbars`、`settings`、`date-time`、`color-picker`、`rich-text`、`window-chrome`、`system-accent`、`serde`）。每个可选组件族仅拉起其依赖的核心分组，独立特性（如 `window-chrome` 或纯主题接入）不会编译无关组件。

<a id="platform-support"></a>

## 平台支持

| 目标平台 | 设计定位与行为 |
| --- | --- |
| Windows 11 x64（MSVC、DirectX） | 首要目标平台：原生 Mica/Mica Alt 背景融合、Windows 系统强调色与高对比度同步、微软拼音/CJK 输入法、UI Automation 与讲述人、Win32 指针捕获守卫以及 `TitleBar` 原生贴靠布局。 |
| macOS ARM64 | 一致的 WinUI 3 GPUI 渲染与官方纯色材质回退、macOS 深浅色与减弱动效同步、通过 GPUI 桥接 VoiceOver，以及 `TitleBar` 自动预留交通灯留白。 |
| Linux x64（X11 / Wayland） | 一致的 WinUI 3 GPUI 渲染与纯色材质回退、系统外观与减弱动效同步，以及 `TitleBar` 按合成器适配 CSD/SSD 控制路由。 |

<a id="headless-ui-testing"></a>

## 无头 UI 测试

在 `[dev-dependencies]` 下启用 `test-support` 特性即可使用 `gpui_winui::test`，该测试辅助完全构建在 GPUI 与 `gpui-base` 公共接口之上（`TestWindowExt`、`TestQueryExt`、`TestEventExt`、`TestInput`、`TestAppContextExt::wait_for`、`ElementSnapshot` 与 `TestSupportExt`），生产构建零开销。测试通过 `WinUiRoot::open_window` 打开窗口、驱动指针/键盘/输入法交互，并同时断言无障碍快照与应用状态，覆盖浅色、深色、高对比度、`Compact` 密度、RTL 与减弱动效场景。见[测试规范](development.zh.md#测试规范)。
