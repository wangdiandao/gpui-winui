# 架构与依赖

[English](architecture.md) | 中文

GPUI WinUI 负责 WinUI 3 的 Token、主题、Fluent 材质、视觉状态、高程描边、布局策略与控件组合；GPUI Base 负责可复用的无样式行为、焦点管理、文本编辑、滚动、范围计算与浮层基础设施。上游版本配对见[设计依据](design-sources.zh.md#gpui-与-base)。

<a id="crate-dependency-direction"></a>

## Crate 依赖方向

箭头由调用方指向依赖。工作区严格分层，使纯主题数据可以脱离 GPUI 独立编译，渲染原语集中在 `foundation`，应用可通过门面按需裁剪编译范围。

| Crate | 依赖与职责 |
| --- | --- |
| `gpui-winui-theme` | 纯 Rust。维护 WinUI 3 Token、浅色/深色/高对比度语义色板、强调色阶梯派生、材质回退策略、Windows 排版阶梯、圆角与高程规格、Fluent 动效参数、响应式断点、`Standard`/`Compact` 密度度量与默认文案（`WinUiStrings`）。仅公开纯值类型。 |
| `gpui-winui-foundation` | → `theme`、`gpui-base` 以及同源 GPUI。提供 `WinUiRoot`、`ThemeScope`、统一的 WinUI→Base 主题投影（`project_base_theme` / `current_base_theme`）、方向性高程描边绘制、Fluent 双层焦点框、高程阴影投影、材质背景/表面封装（Mica/Acrylic/Smoke 及纯色回退）、动效适配、指针捕获守卫与 `test-support` 测试辅助。 |
| `gpui-winui-components` | → `foundation`，按需 → `theme`。提供 WinUI 3 核心展示原语及按功能分组的核心控件特性（`display`、`actions`、`selection`、`inputs`、`surfaces`、`feedback`、`overlays`、`navigation`；`default = ["full"]`）。 |
| `gpui-winui-extras` | → `components`（仅启用各组件族依赖的核心分组）、`foundation` 与 `theme`。承载可选桌面组件族（`collections`、`menus-toolbars`、`settings`、`date-time`、`color-picker`、`rich-text`、`window-chrome`），并将额外依赖（如 `jiff`）严格隔离在各自特性之后。 |
| `gpui-winui-icons` | 可选配套 crate，提供完整的 Fluent UI System Icons 目录（Regular 与 Filled 矢量轮廓），支持桌面内嵌与按需加载；应用将生成的 SVG 数据传给 `Icon::svg_data`。 |
| `gpui-winui` | → 公开实现 crate。作为下游唯一推荐门面，通过显式 `dep:` 特性转发使 `gpui-winui-components` 保持可选，确保精简构建（如仅启用 `window-chrome` 或纯 `theme`）不编译无关控件与图标资产。 |
| `gpui-winui-gallery` | → `gpui-winui` 门面。对标 WinUI 3 Gallery 的交互式展示应用及可复用 `gpui_winui_story` 库，排除在工作区默认构建成员之外。 |
| `xtask` | 独立于 GPUI。校验 Markdown 链接与双语配对，从 `tokens/winui.json` 生成 Rust Token 表与 `docs/theme/token-index.md`，并检查依赖图与公开重导出边界。 |

底层 `display` 与 `surfaces` 原语可被 `inputs`、`overlays` 与 `navigation` 复用：例如 `AutoSuggestBox` 与 `ComboBox` 将 `TextBox` 编辑契约与虚拟化 `Flyout` 列表组合；`NavigationView` 集成 `AutoSuggestBox`、`ScrollBar` 与 `ToolTip` 插槽；`CommandBar` 组合 `AppBarButton` 与 `MenuFlyout`。实现 crate 间保持单向无环共享，`gpui-winui` 始终作为应用入口。

<a id="state-and-theme"></a>

## 状态与主题

### 所有权边界

- **应用层**持有业务值、选中键、命令结果与稳定的元素标识。
- **`gpui-base`** 持有交互状态机、焦点句柄与焦点陷阱、支持输入法的文本编辑（`InputState` / `TextareaState`）、滑块范围运算（`SliderState`）、日历与时间草稿状态（`CalendarState` / `TimeFieldState`）、树展开状态（`TreeState`）、虚拟滚动（`VirtualListScrollHandle`）以及浮层定位与遮罩层（`Root`、`Popover`、`Dialog`）。
- **GPUI WinUI** 持有 `WinUiTheme`、`WinUiStrings`、Fluent 视觉状态（Rest、PointerOver、Pressed、Disabled、Selected、Focused）、方向性高程描边、材质表面绘制、指示器动画（如 `NavigationView` 选中胶囊滑动与 `ToggleSwitch` 滑块物理过渡）以及组合控件衔接逻辑。
- **受控契约**通过统一回调路径请求状态变更（`on_click`、`on_change`、`on_select`、`on_open_change`、`on_close_requested`），并在各控件规格中明确回调次序与同步重入边界。

### 主题、材质与本地化作用域

- `WinUiTheme` 作为唯一主题源，包含 `ThemeMode`（`Light`、`Dark`、`HighContrast`）、当前 `AccentPalette`（7 级 Windows 强调色阶梯）、`MaterialBackdrop` 偏好（`Mica`、`MicaAlt`、`Acrylic`、`Solid`）、`Typography`、`Geometry`、`Motion`、`LayoutPolicy`、`Density`（`Standard` 或 `Compact`）以及 `Direction`（`Ltr` 或 `Rtl`）。
- `WinUiStrings` 是纯值的内置控件标签与无障碍文案表（清除按钮、密码显示切换、返回按钮、导航面板切换、对话框默认关闭、InfoBar 关闭、窗口控制按钮、选择器标签等），以应用 `Global` 形式存取（`set_winui_strings` / `winui_strings`），并可通过 `ThemeScope::strings` 按子树覆盖，不引入第三方 i18n 宏依赖。显式的组件级标签设置器始终优先于 `WinUiStrings`。
- `project_base_theme` / `current_base_theme` 提供统一的 WinUI→Base 投影（色彩、排版、圆角、阴影、滚动条样式与分隔手柄）。应用级主题更新同步投影到 `gpui_base::Theme::global`；窗口级（`set_window_winui_theme`）与子树级（`ThemeScope`）覆盖在布局期局部解析，并透传至延迟浮层（`Flyout`、`MenuFlyout`、`ContentDialog`、`TeachingTip`、`ToolTip`）与绑定回调，不篡改 Base 全局状态。
- **高对比度优先。** 当 `ThemeMode::HighContrast` 激活时，半透明填充、Mica/Acrylic 模糊与细微高程描边确定性地切换为不透明的 `SystemColor*` 角色（Window、WindowText、Highlight、HighlightText、ButtonFace、ButtonText、GrayText、Hotlight）及清晰的 1–2 epx 高对比度边框，确保焦点与禁用边界清晰可辨。
- **Token 数据管线。** 受控数据文件 `tokens/winui.json` 作为 WinUI 3 色彩、排版、圆角、高程描边与时长常量的唯一数值源，由 `xtask` 生成 Rust 表与双语索引并提交入库供常规构建直接使用。

<a id="dependency-policy"></a>

## 依赖规则

按[设计依据](design-sources.zh.md#gpui-与-base)锁定 `gpui-base`、`gpui-pre` 与 `gpui-pre-platform`。引入新依赖前须记录用途、特性开关、许可证兼容性及替换边界。

| 依赖 | 用途与约束 | 封装与替换边界 |
| --- | --- | --- |
| `gpui-base =0.12.0` / `gpui-pre =0.3.15` / `gpui-pre-platform =0.3.15` | 固定 crates.io 来源并沿用上游平台特性配对（`font-kit`、`x11`、`wayland`、`runtime_shaders`）；`test-support` 仅用于测试。Apache-2.0。 | 由 `foundation` 封装；通过 `xtask` 校验单一 GPUI 核心与平台包身份。 |
| `jiff`（`default-features = false`） | 为 `date-time` 控件提供带边界检查的民用日历与时间运算（`jiff::civil::{Date, Time, Weekday}`），不引入 `chrono`。MIT / Unlicense。 | 仅在 `extras` 的 `date-time` 特性下启用；本地化显示由应用格式化器控制。 |
| `windows`（仅 Windows 目标） | Win32 指针捕获检查、Windows 强调色读取（`UISettings`/DWM）、高对比度/透明效果查询以及 GPUI 未直接暴露的 Mica/Acrylic 背景配置。MIT / Apache-2.0。 | 严格私有封装在 `foundation` 与 `window-chrome` 的 `#[cfg(target_os = "windows")]` 模块内。 |
| `fluentui-system-icons` 资源 | 内置控件图标与可选完整目录（`gpui-winui-icons`）使用 MIT 许可的 SVG 字形；绝不打包 Windows 专有系统字体。 | 通过锁定提交与 SHA-256 清单追踪；应用可通过 `Icon::svg_data` 或 `Icon::custom` 替换任意图标。 |

轻量值类型（`CheckboxState`、`MotionStatus`、`ReduceMotionPreference`、`CubicBezier`、`TooltipPlacement`、`LogicalEdges`）由 GPUI WinUI 自行定义并在内部适配 `gpui-base`，避免下游直接耦合上游值类型身份。公开的第三方重导出严格限制在以下显式白名单内：

| 刻意保留的公开边界 | 规划位置 | 原因 |
| --- | --- | --- |
| `gpui_base::input::{InputState, TextareaState, InputEvent, MaskPattern}` | `components::inputs`（`TextBoxState`、`MultiLineTextBoxState`、`TextBoxEvent`、`TextMaskPattern`） | Base 持有的文本编辑实体、输入法集成与结构化掩码。 |
| `gpui_base::slider::{SliderState, SliderEvent, SliderValue}` 与 `gpui_base::ValueMapping` | `components::selection` / `foundation::range` | Base 持有的滑块状态、步进与 UIA `RangeValue` 桥接。 |
| `gpui_base::calendar::{CalendarState, CalendarEvent, Matcher}` | `extras::date_time` | Base 持有的日历导航、禁用日期匹配器与选择状态迁移。 |
| `gpui_base::time_field::{TimeFieldState, TimeFieldEvent}` | `extras::date_time` | Base 持有的分段式时间编辑状态。 |
| `gpui_base::color_picker::{ColorPickerState, ColorPickerEvent}` | `extras::color_picker` | Base 持有的 HSLA/色谱交互状态。 |
| `gpui_base::tree::{TreeState, TreeEvent, TreeItem}` | `extras::collections` | Base 持有的树形展开与漫游焦点状态。 |
| `gpui_base::ScrollbarHandle` 与 `VirtualListScrollHandle` | `components::surfaces` / `extras::collections` | GPUI 与 Base 滚动容器实现的滚动句柄。 |
| `gpui_base::Root` 与 `gpui_base::Theme` | `foundation::WinUiRoot::open_window`、`foundation::current_base_theme`、`foundation::project_base_theme` | Base 窗口浮层根节点及局部 Base 主题投影。 |
| `gpui_base::TestSupportExt` 与 `gpui_base::test_support::{ElementSnapshot, TextSnapshot}` | `foundation::test`（`test-support` 特性） | 按需启用的无头 UI 测试观测 trait 与不可变无障碍快照。 |
| `jiff::civil::{Date, Time, Weekday}` | `extras::date_time`（`date-time` 特性） | 民用日历与时间值类型。 |

平台相关 crate（`windows`、`raw-window-handle`）始终完全私有封装于所属 crate 内部。

<a id="desktop-adapter-boundaries"></a>

## 桌面适配边界

| 机制 | 适配与边界 |
| --- | --- |
| 激活、指针捕获与焦点框 | `gpui-base` 管理按钮激活、焦点句柄与 Tab 顺序；组合层负责漫游焦点（`RadioButtons`、`NavigationView`、`MenuBar`、`CommandBar`、`TabView`、`ListView`、`TreeView`）。`foundation` 仅在键盘焦点可见时绘制 WinUI 3 标志性的**双层焦点框**（外层 2 epx `FocusStrokeColorOuter` + 内层 1 epx `FocusStrokeColorInner`），鼠标点击不显示。Windows 拖动期间，`foundation` 协同检查 Win32 捕获丢失，并与 `Escape` 和禁用态共同汇入取消路径。 |
| 文本、输入法与无障碍 | `gpui-base` 负责编辑状态、剪贴板、`PasswordBox` 掩码脱敏（`text_for_range` 输入法安全）、`validate`/`pattern` 过滤与 UIA 范围/值模式。`AutoSuggestBox` 与可编辑 `ComboBox` 在 Base `Input` + `Popup` 之上保留窄输入法键盘适配层，确保输入法组合期间回车/方向键不会误提交。单行文本使用同一份 shaped line 完成度量与绘制。 |
| 高程描边、阴影与 Fluent 材质 | WinUI 3 控件依赖**方向性 1 epx 渐变高程描边**（`ControlElevationBorderBrush`、`AccentControlElevationBorderBrush`、`TextControlElevationBorderBrush`，带底边高光或阴影强调）以及离散高程层级（`2`、`8`、`16`、`32`、`128`）的环境光+主光阴影。`foundation` 统一提供高程描边绘制器与多层阴影投影。对于 **Mica / Mica Alt / Acrylic**，在 Windows 窗口表面支持时对接原生 DWM 背景材质，当窗口失焦、系统关闭透明效果、开启高对比度或运行于 macOS/Linux 时，自动回退至 WinUI 官方着色纯色回退 Token（`SolidBackgroundFillColor*` / `AcrylicBackgroundFillColorDefaultFallback`）。 |
| 动效与零空转帧纪律 | `foundation` 将 WinUI 3 时长 Token（`83 ms`、`167 ms`、`250 ms`）与缓动曲线（`FastOutSlowIn`、`SlowOutFastIn`、`Linear`）映射到 `gpui-base::motion` 的键值化可重定向过渡与连续时钟（服务于不确定态 `ProgressBar` / `ProgressRing`）。中途打断平滑重定向无跳变；减弱动效（与 Windows 动画设置同步的 `ReduceMotionPreference`）立即落位；屏外、被裁剪或非活动控件自动暂停且不请求空转帧。 |
| 浮层、轻触关闭与 Smoke 遮罩 | `gpui-base` 的 `Popover`、`Popup` 与 `Dialog` 负责定位、裁剪、焦点陷阱与模态管理。组合层补充 WinUI 3 轻触关闭语义、`ContentDialog` 的 `SmokeFillColorDefault` 模态压暗、`Flyout`/`MenuFlyout`/`TeachingTip` 的 Acrylic/高程卡片外观、关闭回焦以及携带当前 `ThemeScope` 的延迟退场动画。 |
| 系统主题、强调色与密度同步 | 在 Windows 上，`foundation` 读取系统浅色/深色外观、高对比度状态、减弱动效、透明效果开关以及用户系统强调色，派生 7 级强调色阶梯（`Light3`..`Dark3`）并在不干扰窗口级覆盖的前提下更新主题。在 macOS/Linux 上通过 GPUI/`gpui-base` 同步系统深浅色与减弱动效，默认强调色采用 Windows 11 基准蓝（`#0078D4`）并允许应用覆盖。 |
| WinUI 3 `TitleBar` 与窗口框架 | 可选 `window-chrome` 特性实现与 Mica/Mica Alt 融合的 WinUI 3 `TitleBar`（返回按钮、应用图标、标题、副标题、居中或内联自定义区如搜索框及窗口控制按钮）。Windows 上由 GPUI 与 DWM 负责原生非客户区命中测试、拖拽缩放与贴靠布局；macOS 自动预留交通灯留白；Linux 按宿主合成器适配 CSD/SSD 控制路由。 |

### 图标管线

内置控件图标（箭头、勾选、返回、密码显隐、关闭、InfoBar 状态图标、窗口控制图标等）通过 GPUI 渲染内嵌的 MIT 许可 **Fluent UI System Icons** SVG，确保跨平台清晰一致且不依赖专有 Windows 系统字体。`Icon::new(IconName::...)` 自动继承父级插槽的字号与前景色，支持 `.filled(true)` 切换填充样式、`.mirror_in_rtl(true)` 显式启用方向性 RTL 镜像，默认仅作装饰并在设置 `.label(id, name)` 时暴露图像语义。Windows 应用亦可按需通过 `FontIcon` 引用本机已安装的 `Segoe Fluent Icons` 字形码位，或通过 `PathIcon` / `Icon::svg_data` 传入任意矢量图形。
