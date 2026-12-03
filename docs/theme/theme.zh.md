# 纯主题

[English](theme.md) | 中文

`gpui-winui-theme` 为应用提供零 GPUI 依赖的 `WinUiTheme` 与纯值 Fluent Design System 原语。应用可选择 `ThemeMode`（`Light`、`Dark` 或 `HighContrast`）、强调色、背景材质偏好、字体回退覆盖、密度模式（`Standard` 或 `Compact`）、布局方向以及界面声音策略。渲染层（`gpui-winui-foundation`）根据可用逻辑宽度计算响应式断点，并应用当前的文本缩放与减弱动效偏好。

<a id="color-system-and-accent-ramp"></a>

## 色彩体系与强调色

WinUI 3 按**语义用途与交互状态**而非原始色阶编号组织色彩，浅色与深色表面柔和分层，高饱和色仅用于强调色与系统状态信号。

| 角色分组 | 语义角色 | 用途 |
| --- | --- | --- |
| 文本填充 | `TextFillPrimary`、`TextFillSecondary`、`TextFillTertiary`、`TextFillDisabled` | 主文案、次级说明、占位/辅助文字与禁用标签。 |
| 强调文本填充 | `AccentTextFillPrimary`、`AccentTextFillSecondary`、`AccentTextFillTertiary`、`AccentTextFillDisabled` | 超链接、强调标题与活动文本链接（浅色使用 `AccentDark1`/`AccentDark2`，深色使用 `AccentLight2`/`AccentLight3` 以保证对比度）。 |
| 强调背景上文本 | `TextOnAccentFillPrimary`、`TextOnAccentFillSecondary`、`TextOnAccentFillDisabled`、`TextOnAccentFillSelectedText` | Accent 按钮、已勾选复选框与选中指示器上的文字和图标。 |
| 控件填充 | `ControlFillDefault`、`ControlFillSecondary`、`ControlFillTertiary`、`ControlFillInputActive`、`ControlFillDisabled`、`ControlFillTransparent` | 标准控件（`Button`、`TextBox`、`ComboBox`）的默认、悬停、按下、输入聚焦与禁用背景。 |
| 图像上控件填充 | `ControlOnImageFillDefault`、`ControlOnImageFillSecondary`、`ControlOnImageFillTertiary`、`ControlOnImageFillDisabled` | 叠加在照片或富媒体背景之上的交互控件填充。 |
| 柔和填充 | `SubtleFillTransparent`、`SubtleFillSecondary`、`SubtleFillTertiary`、`SubtleFillDisabled` | 无边框/柔和控件（`NavigationView` 导航项、`ListView` 列表项、`AppBarButton`、`MenuFlyout` 菜单项）。 |
| 控件备用填充 | `ControlAltFillTransparent`、`ControlAltFillSecondary`、`ControlAltFillTertiary`、`ControlAltFillQuarternary`、`ControlAltFillDisabled` | `CheckBox`、`RadioButton` 与 `ToggleSwitch` 未选中/关闭态背景。 |
| 控件强填充 | `ControlStrongFillDefault`、`ControlStrongFillDisabled` | 滚动条滑块、滑块/开关默认轮廓等高辨识度元素。 |
| 强调填充 | `AccentFillDefault`、`AccentFillSecondary`、`AccentFillTertiary`、`AccentFillDisabled`、`AccentFillSelectedTextBackground` | Accent 按钮、已勾选的 `CheckBox`/`ToggleSwitch`、`Slider` 激活轨道与 `NavigationView` 选中胶囊。 |
| 背景、材质与层填充 | `SolidBackgroundFillBase`、`SolidBackgroundFillBaseAlt`、`SolidBackgroundFillSecondary`、`SolidBackgroundFillTertiary`、`SolidBackgroundFillQuarternary`、`SolidBackgroundFillQuinary`、`SolidBackgroundFillSenary`、`LayerFillDefault`、`LayerFillAlt`、`LayerOnAcrylicFillDefault`、`LayerOnMicaBaseAltFillDefault`、`LayerOnMicaBaseAltFillSecondary`、`LayerOnMicaBaseAltFillTertiary`、`LayerOnMicaBaseAltFillTransparent`、`CardBackgroundFillDefault`、`CardBackgroundFillDefaultSolid`、`CardBackgroundFillSecondary`、`AcrylicBackgroundFillBase`、`AcrylicBackgroundFillDefault`、`AcrylicBackgroundFillBaseFallback`、`AcrylicBackgroundFillDefaultFallback`、`AcrylicInAppFillBase`、`AcrylicInAppFillDefault`、`AcrylicInAppFillBaseFallback`、`AcrylicInAppFillDefaultFallback`、`MicaBackgroundFillBase`、`MicaBackgroundFillBaseAlt`、`SmokeFillDefault` | 窗口底层画布、Mica 与桌面/应用内 Acrylic 着色与回退、嵌套内容层、半透明与纯色卡片以及模态对话框压暗遮罩。 |
| 描边与焦点 | `ControlStrokeDefault`、`ControlStrokeSecondary`、`ControlStrokeOnAccentDefault`、`ControlStrokeOnAccentSecondary`、`ControlStrokeForStrongFillWhenOnImage`、`ControlStrongStrokeDefault`、`SurfaceStrokeDefault`、`SurfaceStrokeFlyout`、`CardStrokeDefault`、`CardStrokeDefaultSolid`、`DividerStrokeDefault`、`FocusStrokeOuter`、`FocusStrokeInner` | 控件外框、图像上描边、高程渐变描边、半透明与纯色卡片/浮层边框、分割线与双层键盘焦点框。 |
| 系统状态 | `SystemFillSuccess`、`SystemFillCaution`、`SystemFillCritical`、`SystemFillAttention`、`SystemFillNeutral`、`SystemFillSolidNeutral` 及对应 `*Background` 配对 | `InfoBar`、`InfoBadge`、表单校验状态以及暂停/错误进度指示器。 |

### 强调色阶梯（`AccentPalette`）

Windows 从单一主强调色（`Accent`，默认 Windows 11 基准蓝 `#0078D4`）派生 7 级强调色阶梯：

- 浅色阶梯：`AccentLight1`、`AccentLight2`、`AccentLight3`
- 基准色：`Accent`
- 深色阶梯：`AccentDark1`、`AccentDark2`、`AccentDark3`

浅色模式将主要交互强调填充映射为 `AccentDark1`（静止）、90% 不透明 `AccentDark1`（悬停）与 80% 不透明 `AccentDark1`（按下）；深色模式则映射为 `AccentLight2` 及其 90%/80% 变体，确保与 `TextOnAccentFillPrimary` 满足 WCAG AA 对比度要求。启用 `system-accent` 特性后，可从任意种子色或 Windows 系统强调色动态派生该 7 级阶梯。

### 高对比度模式

当 `ThemeMode::HighContrast` 启用（或同步自 Windows 高对比度主题，如水生、沙漠、黄昏、夜空）时，所有语义角色确定性地解析为不透明的 `SystemColor` 角色对（`Window`、`WindowText`、`Highlight`、`HighlightText`、`ButtonFace`、`ButtonText`、`GrayText`、`Hotlight`），关闭半透明效果并在柔和控件与卡片上恢复清晰边框。

<a id="materials-and-layering"></a>

## 材质与分层

WinUI 3 明确区分**基础背景材质**（常驻应用窗口）、**瞬态材质**（轻触关闭浮层）与**阻断遮罩**：

| 材质 | 适用表面 | Windows 活动窗口行为 | 失焦 / 关闭透明 / 高对比度 / 非 Windows 回退 |
| --- | --- | --- | --- |
| `Mica` | 主应用窗口背景（`TitleBar`、`NavigationView` 侧栏）。 | 支持时通过 DWM 启用原生 Windows 11 Mica 壁纸着色不透明背景（`MicaBackgroundFillBase`）。 | `SolidBackgroundFillBase`（浅色 `#F3F3F3` / 深色 `#202020`；高对比度 `SystemColorWindow`）。 |
| `MicaAlt` | 标签页窗口（标题栏内嵌 `TabView`），需强化标题栏与内容区层级。 | 支持时通过 DWM 启用原生 Windows 11 Mica Alt 背景（`MicaBackgroundFillBaseAlt`）。 | `SolidBackgroundFillBaseAlt`（浅色 `#DADADA` / 深色 `#0A0A0A`；高对比度 `SystemColorWindow`）。 |
| `Acrylic`（`AcrylicKind::Desktop` / `AcrylicKind::InApp`） | 瞬态浮层（`Flyout`、`MenuFlyout`、`ComboBox` 下拉列表、`AutoSuggestBox` 建议列表、`TeachingTip`、`ToolTip`）与半透明窗格（`SplitView`、`NavigationView` 浮层）。 | 区分**桌面 Acrylic**（`AcrylicBackgroundFillDefault` / `AcrylicBackgroundFillBase`）与**应用内 Acrylic**（`AcrylicInAppFillDefault` / `AcrylicInAppFillBase`），配亮度/着色混合与 `SurfaceStrokeFlyout` 边框。 | `AcrylicBackgroundFillDefaultFallback` / `AcrylicBackgroundFillBaseFallback` 或 `AcrylicInAppFillDefaultFallback` / `AcrylicInAppFillBaseFallback` 不透明表面配 `SurfaceStrokeFlyout`。 |
| `Smoke` | `ContentDialog` 背后的模态遮罩。 | 浅色与深色模式一致的半透明深色遮罩（`SmokeFillDefault`，`#4D000000`）。 | 浅/深色保留；高对比度下采用高对比边界阻断提示。 |

内容区域通过 `LayerFillDefault`、`LayerOnMicaBaseAltFill*`、`LayerOnAcrylicFillDefault` 或 `CardBackgroundFillDefault` / `CardBackgroundFillDefaultSolid` 叠加 1 epx `CardStrokeDefault` / `CardStrokeDefaultSolid` 在基础材质之上形成轻盈层级，避免过度依赖厚重阴影。

<a id="typography"></a>

## 排版体系

GPUI WinUI 以有效像素（`epx`）忠实建模官方 **Windows 排版阶梯（Type Ramp）**：

| `TypeRole` | WinUI XAML 样式 | 字号 / 行高（`epx`） | 字重 | 主要用途 |
| --- | --- | --- | --- | --- |
| `Caption` | `CaptionTextBlockStyle` | `12 / 16` | Regular (400) | 辅助说明、提示、徽章、时间戳 |
| `Body` | `BodyTextBlockStyle` | `14 / 20` | Regular (400) | 默认控件标签与正文 |
| `BodyStrong` | `BodyStrongTextBlockStyle` | `14 / 20` | SemiBold (600) | 强调标签、表头、卡片标题 |
| `BodyLarge` | `BodyLargeTextBlockStyle` | `18 / 24` | Regular (400) | 导语段落与大号正文 |
| `BodyLargeStrong` | `BodyLargeStrongTextBlockStyle` | `18 / 24` | SemiBold (600) | 强调导语 |
| `Subtitle` | `SubtitleTextBlockStyle` | `20 / 28` | SemiBold (600) | 分区标题与 `ContentDialog` 标题 |
| `Title` | `TitleTextBlockStyle` | `28 / 36` | SemiBold (600) | 页面标题（`NavigationView` 页首） |
| `TitleLarge` | `TitleLargeTextBlockStyle` | `40 / 52` | SemiBold (600) | 大标题分区页首 |
| `Display` | `DisplayTextBlockStyle` | `68 / 92` | SemiBold (600) | 主视觉大数字或展示型标题 |

- **字体回退链：** 优先 `Segoe UI Variable`（在 Windows 11 上启用光学校正），依次回退至 `Segoe UI`、`Microsoft YaHei UI`、`SF Pro Text`、`PingFang SC`、`Noto Sans` 与 `Noto Sans CJK SC`。等宽字体优先 `Cascadia Mono`、`Consolas`、`SF Mono` 与 `Noto Sans Mono`。字体列表以 `Arc<str>` / `Arc<[Arc<str>]>` 共享存储，避免主题克隆产生堆分配。
- **文本缩放：** `Typography::with_text_scale` 默认 `1.0`，限制在 `1.0..=2.0` 范围内，`NaN` 回退为 `1.0`，并按比例缩放字号与行高。

<a id="geometry-and-corner-radius"></a>

## 几何与圆角

WinUI 3 以 **4 epx 空间网格**为基准，核心圆角体系如下：

| Token | 默认值 | 适用范围 |
| --- | --- | --- |
| `CornerRadiusRole::None` | `0 epx` | 贴边窗格、锐角边缘、分割线 |
| `CornerRadiusRole::Control`（`ControlCornerRadius`） | `4 epx` | 页内控件（`Button`、`TextBox`、`ComboBox`、`CheckBox`、`NavigationView` 项、`ListView` 项、`SettingsCard`、`Expander`） |
| `CornerRadiusRole::Overlay`（`OverlayCornerRadius`） | `8 epx` | 浮层容器与顶层卡片（`Flyout`、`MenuFlyout`、`ContentDialog`、`TeachingTip`、`Card`、`TabView` 标签顶角） |
| `CornerRadiusRole::Pill` | 短边一半 | `ToggleSwitch` 轨道与滑块、`Slider` 滑块、`InfoBadge`、`PersonPicture`、`NavigationView` 选中胶囊 |

`CornerShape` 以逻辑顺序（`top_start`、`top_end`、`bottom_end`、`bottom_start`）描述四角，在 RTL 窗口中自动镜像，在相邻圆角之和超出边长时按比例缩放，并提供 `CornerShape::nested(inset)` 以计算同心嵌套内圆角（`max(0, outer - inset)`）。`LogicalEdges` 以非负 `start`、`end`、`top`、`bottom` 描述内边距并按文本方向解析。`Spacing` 提供类型化的 4 epx 网格常量（`XS` `4` 至 `XXXL` `32`）、`Spacing::grid(units)` 与 `Spacing::snap(value)`。

<a id="elevation-and-shadows"></a>

## 高程与阴影

WinUI 3 将**方向性 1 epx 高程描边**与**离散 Z 轴阴影**结合使用：

### 方向性高程描边

交互控件在静止态不使用单调纯色边框，而采用模拟自顶向下光照的垂直渐变描边（`ElevationBorderSpec`）：

- **`ControlElevationBorder`**：浅色模式在底边强调 `ControlStrokeSecondary`（其余边为 `ControlStrokeDefault`）；深色模式在顶边呈现柔和的 `ControlStrokeSecondary` 高光并过渡到 `ControlStrokeDefault`。
- **`AccentControlElevationBorder`**：为 Accent 按钮在底边强调 `ControlStrokeOnAccentSecondary`，其余边使用 `ControlStrokeOnAccentDefault`。
- **`TextControlElevationBorder`**：在底边施加更清晰的基线描边（静止态 `ControlStrongStrokeDefault`，聚焦态切换为 2 epx `AccentFillDefault`），使 `TextBox`、`PasswordBox`、`NumberBox` 与 `AutoSuggestBox` 在视觉上与普通按钮清晰区分。
- 按下或禁用态时，方向性高光收敛为均匀的单像素描边。

### 高程层级

| `ElevationLevel` | WinUI 深度值 | 描边 | 典型表面 |
| --- | --- | --- | --- |
| `Layer` | `1` | `1 epx` | 基础内容层、按下态控件 |
| `Control` | `2` | `1 epx` | 静止/悬停按钮、输入框、复选框 |
| `Card` | `8` | `1 epx` | 抬升卡片、`SettingsCard`、`Expander` |
| `Tooltip` | `16` | `1 epx` | `ToolTip` |
| `Flyout` | `32` | `1 epx` | `Flyout`、`MenuFlyout`、`ComboBox` 下拉、`TeachingTip`、`CommandBarFlyout` |
| `Dialog` | `128` | `1 epx` | `ContentDialog`、模态浮窗 |

阴影在 GPUI 中映射为经过校准的双层（主光 + 环境光）投影，并针对浅色和深色模式分别调优不透明度。

<a id="motion"></a>

## 动效体系

WinUI 3 动效强调即时响应、克制与指向明确：

| Token | WinUI XAML 资源 | 时长 | 典型场景 |
| --- | --- | --- | --- |
| `MotionDuration::Faster` | `ControlFasterAnimationDuration` | `83 ms` | 按下/释放的填充与描边变化、焦点过渡 |
| `MotionDuration::Fast` | `ControlFastAnimationDuration` | `167 ms` | `ToggleSwitch` 滑块移动、`CheckBox`/`RadioButton` 勾选、`ToolTip`/`Flyout` 显现、`NavigationView` 指示器滑动 |
| `MotionDuration::Normal` | `ControlNormalAnimationDuration` | `250 ms` | `Expander` 展开、`NavigationView` 面板开合、`ContentDialog` 缩放淡入、页面切换 |
| `MotionDuration::Slow` | `ControlSlowAnimationDuration` | `367 ms` | 连通动画与较长距离的点对点过渡 |
| `MotionDuration::Slower` | `ThemeTransitionSlowDuration` | `500 ms` | 主视觉或全视图强调过渡 |

| `EasingCurve` | 三次贝塞尔曲线 | 用途 |
| --- | --- | --- |
| `FastOutSlowIn`（`DECELERATE`） | `cubic-bezier(0.0, 0.0, 0.0, 1.0)` | 浮层出现、面板展开、页面进入 |
| `SlowOutFastIn`（`ACCELERATE`） | `cubic-bezier(1.0, 0.0, 1.0, 1.0)` | 浮层关闭、对话框退场、内容收起 |
| `PointToPoint` | `cubic-bezier(0.55, 0.55, 0.0, 1.0)` | 已有元素平滑位移（选中胶囊、列表重排） |
| `Gravity` | `cubic-bezier(0.5, 0.0, 1.0, 1.0)` | 重力连通动画起飞曲线 |
| `Linear`（线性） | `cubic-bezier(0.0, 0.0, 1.0, 1.0)` | 透明度渐隐与连续循环进度动画 |

页面切换建模 WinUI 3 的四种语义过渡（`DrillIn`、`Entrance`、`Slide`、`Suppress`），`ThemeTransitionKind` 建模五种 XAML 主题过渡（`Entrance`、`Content`、`Popup`、`Reposition`、`AddDelete`）。`SpringSpec` 提供纯值阻尼弹簧参数（`stiffness`、`damping`、`mass`）及 `SNAPPY`、`DEFAULT`、`GENTLE` 预设，支持物理微交互。启用 `ReduceMotionPreference` 时，所有状态、主题与页面过渡均立即落位到目标终态。

<a id="layout-and-density"></a>

## 布局与密度

### 响应式断点

窗口宽度分级遵循官方 Windows 响应式布局断点（单位为逻辑 `epx`）：

| `WindowWidthClass` | 宽度范围（`epx`） | `NavigationView` 典型自适应模式 |
| --- | --- | --- |
| `Small` | `≤ 640` | `LeftMinimal`（侧栏折叠至菜单按钮，展开时为浮层） |
| `Medium` | `641..=1007` | `LeftCompact`（48 epx 图标窄轨，展开时为浮层） |
| `Large` | `≥ 1008` | `Left`（320 epx 展开内联侧栏） |

### 密度模式（`Standard` 与 `Compact`）

WinUI 3 提供两种官方尺寸密度：

- **`Density::Standard`**（默认）：Windows 11 兼顾触控与键鼠的均衡尺寸（标准 `Button`/`TextBox`/`ComboBox` 高 32 epx、最小宽 64 epx，`NavigationView`/`ListView` 行高 40 epx，`TreeView` 行高 32 epx，菜单项高 36 epx，展开面板标题高 48 epx，复选框/单选框/滑块拇指 20 epx，开关轨道 40×20 epx，项间距 8 epx）。
- **`Density::Compact`**：对应 WinUI `DensityStyles/Compact.xaml`，面向高信息密度的键鼠桌面工具（输入/按钮/树节点高 24 epx、最小宽 48 epx，列表/导航行高 32 epx，菜单项高 28 epx，展开面板标题高 36 epx，复选框/单选框/滑块拇指 16 epx，开关轨道 36×18 epx，项间距 4 epx，收紧纵向留白的同时保持 14 epx 正文可读性与焦点框清晰度）。

`Density` 可在 `WinUiTheme` 上全局设置，也可通过 `ThemeScope::density` 针对局部子树覆盖。

<a id="sound-policy"></a>

## 声音策略

WinUI 3 定义了 `ElementSoundPlayer`（`ElementSoundPlayerState`：`Off`、`Auto`、`On`；`ElementSpatialAudioMode`：`Off`、`Auto`、`On`；`ElementSoundKind`：`Focus`、`Invoke`、`Show`、`Hide`、`MovePrevious`、`MoveNext`、`GoBack`）用于可选交互音效与 Xbox/10 英尺空间音频。

在 `gpui-winui-theme` 中，`SoundSettings` 将这些纯值策略挂载于 `WinUiTheme::sound`，并携带归一化音量 `volume`（`0.0..=1.0`，默认 `1.0`）。**跨平台桌面适配：** 遵循 WinUI 3 的 Windows PC 规范（键鼠桌面默认静音，空间音频仅面向客厅 10 英尺场景），`SoundSettings::default()` 默认将 `state` 设为 `ElementSoundPlayerState::Off`、`spatial_audio_mode` 设为 `ElementSpatialAudioMode::Off`。在桌面端 `Off` 与 `Auto` 均保持静音，除非应用显式切换为 `ElementSoundPlayerState::On` 并在渲染/应用层接入音频后端。

<a id="token-data"></a>

## Token 数据

`tokens/winui.json` 规划为 WinUI 3 色彩、排版、圆角、高程描边、阴影与时长常量的唯一数值源，并与上游 `microsoft-ui-xaml` XAML 资源键一一对应。Schema、分层规则与 Rust 命名约定见[Token 分类与索引](token-index.zh.md)。
