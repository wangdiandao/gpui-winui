# 设计依据

[English](design-sources.md) | 中文

本文档定义 GPUI WinUI 所遵循的权威 WinUI 3（Fluent Design System）设计规范、源码参考、冲突裁决顺序以及上游 GPUI/`gpui-base` 基线版本。升级基线时请遵循[贡献指南](../CONTRIBUTING.zh.md#设计规范)。

<a id="source-precedence"></a>

## 采用顺序

当不同参考来源存在差异或未明确桌面端细节时，按以下优先级裁决：

1. [WinUI 3 与 Windows App SDK 文档](https://learn.microsoft.com/en-us/windows/apps/winui/winui3/)及 [Windows 应用设计指南](https://learn.microsoft.com/en-us/windows/apps/design/)定义控件名称、解剖结构、变体、视觉层次与交互语义。
2. [microsoft/microsoft-ui-xaml](https://github.com/microsoft/microsoft-ui-xaml)作为规范化实现参考，提供 XAML 主题资源字典（`Common_themeresources_any.xaml`、`Compact.xaml`）、数值 Token、控件默认模板、视觉状态组与键盘处理逻辑。
3. [microsoft/WinUI-Gallery](https://github.com/microsoft/WinUI-Gallery)与 [CommunityToolkit/Windows](https://github.com/CommunityToolkit/Windows)补充交互展示模式以及 Windows 11 桌面惯例（如 `SettingsCard` 与 `SettingsExpander`）。
4. 锁定的 GPUI（`gpui-pre`）与 GPUI Kit `gpui-base` 定义渲染、事件、焦点、输入法与平台边界。所有经确认的 GPUI 或跨平台桌面适配及其原因，均记录在所属规格文档中。
5. [microsoft/fluentui-system-icons](https://github.com/microsoft/fluentui-system-icons)与 [Segoe Fluent Icons 指南](https://learn.microsoft.com/en-us/windows/apps/design/style/segoe-fluent-icons-font)规范图标隐喻、线条一致性与 RTL 镜像规则。

<a id="winui-3-specification"></a>

## WinUI 3 规范

| 领域 | 覆盖范围 | 官方入口 |
| --- | --- | --- |
| WinUI 3 总览 | 框架定位、Fluent Design System 体系与 Windows App SDK UI 层。 | [WinUI 3](https://learn.microsoft.com/en-us/windows/apps/winui/winui3/) |
| 色彩与主题 | 浅色、深色与高对比度主题；语义填充、文本、描边与系统状态画刷；Windows 系统强调色阶梯。 | [Windows 应用色彩](https://learn.microsoft.com/en-us/windows/apps/design/style/color) · [XAML 主题资源](https://learn.microsoft.com/en-us/windows/apps/design/style/xaml-theme-resources) |
| 材质与分层 | Mica、Mica Alt、Acrylic（桌面与内嵌）、Smoke 模态遮罩以及失焦/降低透明度时的纯色回退。 | [Windows 11 材质](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/materials) · [分层与高程](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/layering) |
| 排版 | Windows 排版阶梯（`Caption` 至 `Display`）、`Segoe UI Variable` 光学校正与字重原则、有效像素缩放与可读层级。 | [Windows 排版](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/typography) |
| 几何与圆角 | `ControlCornerRadius`（4 epx）、`OverlayCornerRadius`（8 epx）、胶囊圆角、4 epx 网格对齐与嵌套圆角几何。 | [几何](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/geometry) · [圆角](https://learn.microsoft.com/en-us/windows/apps/design/style/rounded-corner) |
| 高程与阴影 | 深度层级（Layer 1、Control 2、Card 8、Tooltip 16、Flyout 32、Dialog/Window 128）与方向性高程描边（`ControlElevationBorderBrush`）。 | [高程](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/layering) |
| 动效 | Fluent 时长 Token（`83 ms`、`167 ms`、`250 ms`）、入场/退场三次贝塞尔曲线、页面切换与减弱动效规则。 | [Windows 动效](https://learn.microsoft.com/en-us/windows/apps/design/motion/index) · [时序与缓动](https://learn.microsoft.com/en-us/windows/apps/design/motion/timing-and-easing) |
| 控件与模式 | 涵盖基础输入、文本、状态与信息、对话框与浮出控件、导航、集合、菜单与工具栏、布局、日期时间及窗口控件的完整 WinUI 3 控件分类。 | [Windows 应用控件](https://learn.microsoft.com/en-us/windows/apps/design/controls/) |
| 布局与密度 | 响应式断点（`≤ 640`、`641–1007`、`≥ 1008` epx）、`Standard` 与 `Compact` 密度以及 RTL 双向镜像。 | [屏幕尺寸与断点](https://learn.microsoft.com/en-us/windows/apps/design/layout/screen-sizes-and-breakpoints-for-responsive-design) · [紧凑尺寸](https://learn.microsoft.com/en-us/windows/apps/design/style/compact-sizing) |
| 图标体系 | Fluent UI System Icons SVG 目录（Regular/Filled）与 Segoe Fluent Icons 1 epx 单线视觉规范。 | [Windows 应用图标](https://learn.microsoft.com/en-us/windows/apps/design/style/icons) · [Segoe Fluent Icons](https://learn.microsoft.com/en-us/windows/apps/design/style/segoe-fluent-icons-font) |
| 标题栏与窗口 | WinUI 3 自定义 `TitleBar` 结构、Mica 背景延展、拖动区、窗口控制按钮与贴靠布局。 | [标题栏设计](https://learn.microsoft.com/en-us/windows/apps/design/basics/titlebar-design) |
| 无障碍 | 双层键盘焦点框（高对比度外描边与内描边）、UI Automation 模式、访问键、高对比度主题与减弱动效。 | [无障碍概览](https://learn.microsoft.com/en-us/windows/apps/design/accessibility/accessibility-overview) · [高对比度主题](https://learn.microsoft.com/en-us/windows/apps/design/accessibility/high-contrast-themes) |

<a id="source-code-and-resource-references"></a>

## 源码与资源参考

| 参考来源 | 覆盖内容 | 上游位置 |
| --- | --- | --- |
| WinUI 主题资源字典 | 浅色、深色与高对比度画刷、排版、圆角、高程描边及时长常量。 | [`microsoft/microsoft-ui-xaml` · `Common_themeresources_any.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/main/controls/dev/CommonStyles/Common_themeresources_any.xaml) |
| WinUI 紧凑密度字典 | 面向键鼠高信息密度界面的控件高度、内边距与字号覆盖。 | [`microsoft/microsoft-ui-xaml` · `DensityStyles/Compact.xaml`](https://github.com/microsoft/microsoft-ui-xaml/tree/main/controls/dev/CommonStyles) |
| WinUI 控件模板 | 各控件的 `VisualStateManager` 状态迁移、指针/焦点/禁用状态与局部度量。 | [`microsoft/microsoft-ui-xaml` · `controls/dev/`](https://github.com/microsoft/microsoft-ui-xaml/tree/main/controls/dev) |
| WinUI 3 Gallery | 交互式控件目录、Windows 11 布局范式与实时视觉对照参考。 | [`microsoft/WinUI-Gallery`](https://github.com/microsoft/WinUI-Gallery) |
| Windows Community Toolkit | `SettingsCard` 与 `SettingsExpander` 等桌面设置页控件模式。 | [`CommunityToolkit/Windows`](https://github.com/CommunityToolkit/Windows) |
| Fluent UI System Icons | Fluent 20×20 Regular/Filled 视觉语言参考；`crates/icons` 内嵌自研洁净室 Rust SVG 路径（Apache-2.0）并附带官方 `Segoe Fluent Icons` 与 WinUI 3 `Symbol` 码位映射，不打包专有 Windows 系统字体。 | [`microsoft/fluentui-system-icons`](https://github.com/microsoft/fluentui-system-icons) |

将数值表写入 `tokens/winui.json` 或原样引入第三方上游图标 SVG 文件时，需在 Token 数据文件与资源清单中精确登记上游提交哈希与文件 SHA-256 校验和。直接编写于 `crates/icons/src/svg/` 的洁净室几何 SVG 不复制上游二进制/矢量文件，其来源说明记录在 `crates/icons/src/lib.rs` 中。

<a id="gpui-and-base"></a>

## GPUI 与 Base

GPUI WinUI 锚定 [GPUI Kit v0.12.0][kit-release]（提交 [`7fa360ad951364126c9d76b4842e2765b054c19f`][kit]）确立的精确依赖配对，确保 Cargo 在整个工作区内解析出单一的 GPUI 核心与平台包身份：

| Cargo 包 | 精确版本 | 上游来源 |
| --- | --- | --- |
| `gpui-base` | `=0.12.0` | [GPUI Kit v0.12.0][kit-release] |
| `gpui-pre`（Rust 导入名 `gpui`） | `=0.3.15` | Zed 提交 [`a36d4850f3c087bfef8a3552e2e15d72d97efdf4`][zed] |
| `gpui-pre-platform`（Rust 导入名 `gpui_platform`） | `=0.3.15` | Zed 提交 [`a36d4850f3c087bfef8a3552e2e15d72d97efdf4`][zed] |

在该基线版本中，`gpui_base::Theme` 作为应用 `Global` 维护，`gpui-base` 提供涵盖 `Button`、`Checkbox`、`Radio`、`RadioGroup`、`Switch`、`Toggle`、`ToggleGroup`、`Slider`、`Input`、`Textarea`、`NumberInput`、`Select`、`Combobox`、`Popover`、`Popup`、`Dialog`、`AlertDialog`、`Sheet`、`Tooltip`、`Tabs`、`Accordion`、`Collapsible`、`Calendar`、`DatePicker`、`TimeField`、`ColorPicker`、`Table`、`Tree`、`VirtualList`、`Scrollbar`、`ResizablePanelGroup`、`SelectableText`、`TextView`、`Root`、`ReduceMotionPreference` 与 `test_support` 的无样式行为原语。

[kit-release]: https://github.com/longbridge/gpui-kit/releases/tag/v0.12.0
[kit]: https://github.com/longbridge/gpui-kit/tree/7fa360ad951364126c9d76b4842e2765b054c19f
[zed]: https://github.com/zed-industries/zed/commit/a36d4850f3c087bfef8a3552e2e15d72d97efdf4
