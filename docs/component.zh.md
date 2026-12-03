# 组件规格

[English](component.md) | 中文

本文档规范 `gpui-winui` 的 WinUI 3 控件目录、视觉变体、状态契约、键盘与无障碍行为、`gpui-base` 底层原语映射及 Cargo 特性分组。所有控件语义遵循[锁定的 WinUI 3 规范](design-sources.zh.md#winui-3-规范)。

<a id="shared-control-contracts"></a>

## 通用控件契约

GPUI WinUI 中的所有交互控件遵循以下统一基线：

- **受控状态所有权：** 业务状态（`checked`、`selected`、`value`、`open`、`active_key`）由调用方持有，控件通过类型化回调（`on_click`、`on_change`、`on_select`、`on_open_change`、`on_close_requested`）请求变更。
- **Fluent 视觉状态：** 控件将 `gpui-base` 交互状态映射为 `Rest`、`PointerOver`、`Pressed`、`Disabled`、`Selected` 与 `KeyboardFocused`，禁用态一律压制悬停与按下样式。
- **键盘焦点视觉：** 仅键盘焦点可见时，在控件外廓（`ControlCornerRadius` + 2 epx）绘制 WinUI 3 双层焦点描边（`FocusStrokeOuter` + `FocusStrokeInner`）；鼠标点击不留焦点框。
- **密度与 RTL：** 控件尺寸自动响应当前 `WinUiTheme` / `ThemeScope` 的 `Density::Standard` 与 `Density::Compact`；水平插槽、箭头方向与键盘方向键遍历在 RTL 窗口中自动镜像。
- **焦点与状态观测：** 交互控件支持 `.track_focus(&focus)` 绑定调用方持有的 `FocusHandle`，并支持 `.interaction_source(&source)` 进行被动状态观测。

<a id="basic-input-and-selection"></a>

## 基础输入与选择

核心特性分组：`actions` 与 `selection`。

| 组件 | 变体、结构与行为 | `gpui-base` 原语 | WinUI 3 参考 |
| --- | --- | --- | --- |
| `Button`、`HyperlinkButton` | `Standard`（带 `ControlElevationBorder`）、`Accent`（`AccentFillDefault` + `AccentControlElevationBorder`）与 `Subtle`（静止透明、悬停 `SubtleFillSecondary`）。支持前置/后置图标、自定义 `.content(element)`、保持静止宽度的受控 `.loading(bool)` 忙碌态，以及采用强调色文本样式的 `HyperlinkButton`。 | `gpui_base::Button`、`gpui_base::Link` | [Buttons](https://learn.microsoft.com/en-us/windows/apps/design/controls/buttons) · [Hyperlinks](https://learn.microsoft.com/en-us/windows/apps/design/controls/hyperlinks) |
| `RepeatButton` | 按下即触发 `on_click`，持续按住指针或 Space/Enter 超过 `delay`（默认 250 ms）后按 `interval`（默认 50 ms）重复触发；松开、移出、捕获丢失或按 `Escape` 立即取消。 | `gpui_base::Button` | [Buttons](https://learn.microsoft.com/en-us/windows/apps/design/controls/buttons) |
| `ToggleButton` | 受控布尔开关按钮，在 Standard 静止态与 Accent 选中态之间切换。 | `gpui_base::Toggle` | [Buttons](https://learn.microsoft.com/en-us/windows/apps/design/controls/buttons) |
| `DropDownButton` | 带有后置向下箭头的 Standard/Accent/Subtle 按钮，点击弹出锚定的 `MenuFlyout` 或 `Flyout`。 | `gpui_base::Button` + `Popover` | [Drop-down button](https://learn.microsoft.com/en-us/windows/apps/design/controls/buttons#create-a-drop-down-button) |
| `SplitButton`、`ToggleSplitButton` | 共享 `ControlCornerRadius` 外壳内由主操作段、1 epx 纵向分割线与次级下拉箭头段组成；两段各自拥有独立的激活回调与无障碍名称。 | `gpui_base::Button` / `Toggle` + `Popover` | [SplitButton](https://learn.microsoft.com/en-us/windows/apps/design/controls/buttons#create-a-split-button) |
| `CheckBox` | 二态（`Unchecked` / `Checked`）与三态（`Indeterminate`）复选框（`20 × 20 epx` 选框、4 epx 圆角），支持可选标签槽与带动画勾选/短横线的 `AccentFillDefault` 选中填充。 | `gpui_base::Checkbox` | [Check box](https://learn.microsoft.com/en-us/windows/apps/design/controls/checkbox) |
| `RadioButton`、`RadioButtons` | 带内圆点缩放动画的 `20 × 20 epx` 圆形单选框；`RadioButtons` 提供可选标题、多列换行布局、单一漫游 Tab 停靠点（`Up`/`Down`/`Left`/`Right`/`Home`/`End`）并跳过禁用项。 | `gpui_base::Radio`、`RadioGroup` | [Radio button](https://learn.microsoft.com/en-us/windows/apps/design/controls/radio-button) |
| `ToggleSwitch` | 胶囊轨道（`40 × 20 epx`）与随交互形变的圆点滑块（静止 `12 epx` → 悬停 `14 epx` → 按下微拉长），支持可选标题与本地化开/关状态文案（`WinUiStrings`）。 | `gpui_base::Switch` | [Toggle switch](https://learn.microsoft.com/en-us/windows/apps/design/controls/toggles) |
| `Slider` | 水平或垂直连续/步进滑块：`4 epx` 圆角轨道、`AccentFillDefault` 激活段、带扩展内圆点的 `20 × 20 epx` 圆形滑块、可选标题、刻度线（`TopLeft`/`BottomRight`/`Outside`/`Inline`）及实时数值 `ToolTip`；支持 `Home`/`End`/`PageUp`/`PageDown` 与 `Escape` 拖拽取消。 | `gpui_base::slider::SliderState` | [Slider](https://learn.microsoft.com/en-us/windows/apps/design/controls/slider) |
| `RatingControl` | 1–N 星级评分控件，支持可清空的整数/半星/小数评分、占位评分展示、说明文字槽、悬停预览及左右方向键步进。 | 自定义 + `gpui_base::FocusableExt` | [Rating control](https://learn.microsoft.com/en-us/windows/apps/design/controls/rating) |
| `ComboBox` | 不可编辑选择框与可编辑下拉框，提供可选标题、占位提示、Acrylic 下拉 `Flyout`、选中项强调胶囊、支持输入法的键盘过滤及关闭回焦。 | `gpui_base::Select` / `Input` + `Popup` | [ComboBox](https://learn.microsoft.com/en-us/windows/apps/design/controls/combo-box) |

<a id="text-and-numeric-inputs"></a>

## 文本与数值输入

核心特性分组：`inputs`。

| 组件 | 变体、结构与行为 | `gpui-base` 原语 | WinUI 3 参考 |
| --- | --- | --- | --- |
| `TextBlock` | 主题化只读文本，提供全部 9 档 Windows `TypeRole` 快捷构造（`caption` 至 `display`）、颜色覆盖、自动换行、截断（`CharacterEllipsis` / `WordEllipsis`）、`max_lines` 以及可选中变体。 | GPUI 文本 + `gpui_base::SelectableText` | [TextBlock](https://learn.microsoft.com/en-us/windows/apps/design/controls/text-block) |
| `TextBox` | 单行与多行（`accepts_return`）文本输入框，采用 `TextControlElevationBorder`（底边 1 epx 强描边，聚焦强化为 2 epx `AccentFillDefault`），提供可选标题、占位提示、说明/校验信息、聚焦且非空时的内联清除（`×`）按钮、前置/后置槽及完整输入法/剪贴板集成。 | `gpui_base::input::{InputState, TextareaState}` | [TextBox](https://learn.microsoft.com/en-us/windows/apps/design/controls/text-box) |
| `PasswordBox` | 复用 `gpui-base` 固定圆点脱敏掩码（`text_for_range` 输入法安全），支持 `PasswordRevealMode`（`Peek` 按住显示按钮、`Hidden`、`Visible`）、可选标题与占位符。 | `gpui_base::input::InputState` | [PasswordBox](https://learn.microsoft.com/en-us/windows/apps/design/controls/password-box) |
| `AutoSuggestBox` | 带可选搜索图标按钮与虚拟化建议下拉列表（`VirtualList`）的输入框，在输入法组合期间拦截回车/方向键避免误提交，提供 `TextChanged` / `SuggestionChosen` / `QuerySubmitted` 回调与稳定建议 ID。 | `gpui_base::input::InputState` + `Popup` + `VirtualList` | [AutoSuggestBox](https://learn.microsoft.com/en-us/windows/apps/design/controls/auto-suggest-box) |
| `NumberBox` | 数值输入框，支持 `SpinButtonPlacementMode`（`Hidden`、`Inline`、`Compact`）、`small_change` / `large_change`、上下界钳制、循环步进、滚轮及 Up/Down/PageUp/PageDown 调整，以及应用自定义格式化/解析器。 | `gpui_base::NumberInput` | [NumberBox](https://learn.microsoft.com/en-us/windows/apps/design/controls/number-box) |

<a id="layout-panels"></a>

## 布局面板

核心特性分组：`layout`。

| 组件 | 变体、结构与行为 | `gpui-base` 原语 | WinUI 3 参考 |
| --- | --- | --- | --- |
| `StackPanel` | 线性纵向或横向布局容器，支持 `spacing`（默认 `0`，适配 4 epx 网格）、RTL 感知的横向流向与 `LogicalEdges` 内边距，以及可选背景、边框画刷/厚度与圆角。 | GPUI Flex + `gpui_base::StyledExt` | [StackPanel](https://learn.microsoft.com/en-us/windows/apps/design/layout/layout-panels#stackpanel) |
| `Grid` | 二维轨道网格，支持 `RowDefinition` / `ColumnDefinition` 与 `GridLength`（`Auto`、`Px`、`Star`）、最小/最大轨道约束、`row_spacing` / `column_spacing`、`GridItem`（`row`、`column`、`row_span`、`column_span`）及 RTL 列镜像。 | 自定义 GPUI `Element` | [Grid](https://learn.microsoft.com/en-us/windows/apps/design/layout/layout-panels#grid) |
| `WrapPanel`、`UniformGrid` | `WrapPanel` 按水平或垂直方向排布并在超出空间时自动折行/换列，支持 `horizontal_spacing`、`vertical_spacing` 与可选统一 `item_width` / `item_height`；`UniformGrid` 将子元素排布为等宽等高的 `rows × columns` 网格并支持 `first_column` 首行偏移与间距。 | GPUI Flex / 自定义 `Grid` | [Layout panels](https://learn.microsoft.com/en-us/windows/apps/design/layout/layout-panels) |
| `Canvas` | 绝对坐标定位容器（`CanvasItem` 支持 `left`、`top` 与 `z_index` 叠放顺序），支持可选的 RTL 水平坐标镜像（`rtl_aware`）。 | GPUI 绝对定位 | [Canvas](https://learn.microsoft.com/en-us/windows/apps/design/layout/layout-panels#canvas) |
| `TwoPaneView` | 自适应双窗格布局，依据 `min_wide_mode_width` / `min_tall_mode_height`（默认 `641 epx`）、`pane_priority` 与 `GridLength` 窗格长度在 `SinglePane`、`Wide`（`LeftRight`/`RightLeft`/`SinglePane`）与 `Tall`（`TopBottom`/`BottomTop`/`SinglePane`）之间切换。 | 自定义 GPUI `Element` | [TwoPaneView](https://learn.microsoft.com/en-us/windows/apps/design/controls/two-pane-view) |
| `GridSplitter` | 可交互 Fluent 拖拽分割条（`Vertical` / `Horizontal`），提供悬停/拖拽手柄胶囊（`ControlStrongFillDefault` → `AccentFillDefault`）、指针拖拽与 `Escape` 取消、方向键 / `Shift`+方向键调整、双击重置、双层 `FocusVisual` 与 `Role::Splitter` 无障碍语义。 | 自定义 GPUI 元素 + `DragCapture` | [Layout panels](https://learn.microsoft.com/en-us/windows/apps/design/layout/layout-panels) |
| `RelativePanel` | 基于约束的相对布局，支持相对面板边缘对齐（`align_*_with_panel`）以及相对兄弟元素定位与对齐（`right_of`、`left_of`、`above`、`below`、`align_*_with`），通过拓扑排序两阶段布局求解并支持 RTL 镜像。 | 自定义 GPUI `Element` | [RelativePanel](https://learn.microsoft.com/en-us/windows/apps/design/layout/layout-panels#relativepanel) |
| `VariableSizedWrapGrid` | 磁贴打包网格，支持 `item_width`、`item_height`、`maximum_rows_or_columns`、`Orientation`、间距与单项 `row_span` / `column_span` 二维占位排布。 | 自定义 GPUI `Element` | [VariableSizedWrapGrid](https://learn.microsoft.com/en-us/windows/apps/design/layout/layout-panels) |
| `Viewbox` | 缩放容器，支持 WinUI 3 `Stretch`（`None`、`Fill`、`Uniform`、`UniformToFill`）与 `StretchDirection`（`UpOnly`、`DownOnly`、`Both`）。**GPUI 适配边界：** GPUI 不提供任意子树的 2D 仿射变换矩阵；`Viewbox` 按 WinUI 3 规则精确计算缩放后的目标布局尺寸并在自身边界内对子元素进行布局与裁剪（适合响应式容器、图标与矢量路径），而非对固定像素字体或边框执行 GPU 矩阵缩放。 | 自定义 GPUI `Element` | [Viewbox](https://learn.microsoft.com/en-us/windows/windows-app-sdk/api/winrt/microsoft.ui.xaml.controls.viewbox) |

<a id="surfaces-status-and-feedback"></a>

## 表面、状态与反馈

核心特性分组：`display`、`surfaces` 与 `feedback`。

| 组件 | 变体、结构与行为 | `gpui-base` 原语 | WinUI 3 参考 |
| --- | --- | --- | --- |
| `Icon`、`FontIcon`、`SymbolIcon`、`BitmapIcon`、`PathIcon` | `Icon::new(IconName::...)` 渲染内置 20×20 Fluent SVG（Regular/Filled、继承插槽尺寸与颜色、方向性图标自动 RTL 镜像，并支持自定义 `Icon::svg_data`）；`FontIcon` 渲染系统字体字形码位（如 Windows 上的 `Segoe Fluent Icons`），通过 `SegoeGlyph::mirrored_rtl` 与镜像 SVG 回退实现 RTL 镜像；`SymbolIcon` 将 WinUI 3 `Symbol` 映射为跨平台 Fluent SVG 或可选 `use_system_font(true)`；`BitmapIcon` 渲染 `ImageSource` 位图并支持 `show_as_monochrome`（默认 `true`，受 GPUI `PolychromeSprite` 着色器边界约束映射为 `StyledImage::grayscale`）；`PathIcon` 绘制自定义 GPUI 路径。 | GPUI SVG / 文本 / 图像 / 路径 | [Icons](https://learn.microsoft.com/en-us/windows/apps/design/style/icons) |
| `PersonPicture` | 圆形用户/联系人头像（`24`–`96 epx`），支持 `ObjectFit::Cover` 图片、自动首字母缩写回退、默认人像剪影、可选状态/计数 `InfoBadge` 以及 `Role::Image` 无障碍名称。 | `gpui_base::Avatar` | [PersonPicture](https://learn.microsoft.com/en-us/windows/apps/design/controls/person-picture) |
| `InfoBadge` | 锚定式或独立式通知徽章，支持 `Dot`、`Icon` 与 `Value(i32)` 形态，覆盖 `Attention`、`Informational`、`Success`、`Caution` 与 `Critical` 五种语义样式。 | 纯 GPUI 元素 | [InfoBadge](https://learn.microsoft.com/en-us/windows/apps/design/controls/info-badge) |
| `InfoBar` | 内联或悬浮状态提示条，支持 `InfoBarSeverity`（`Informational`、`Success`、`Warning`、`Error`）、状态图标、标题、正文、可选操作按钮/链接槽、关闭按钮（`on_close`）以及 `Role::Status` / `Role::Alert` 实时语义。 | `gpui_base::Button`（关闭/操作） | [InfoBar](https://learn.microsoft.com/en-us/windows/apps/design/controls/infobar) |
| `ProgressBar`、`ProgressRing` | 支持确定态（`0.0..=1.0`）、不确定态循环动画、`Paused`（警告色）与 `Error`（错误色）状态；不确定动画遵守减弱动效并在屏外或非活动窗口自动暂停。 | `gpui_base::Progress` | [Progress controls](https://learn.microsoft.com/en-us/windows/apps/design/controls/progress-controls) |
| `ToolTip` | 高程层级 16（`ElevationLevel::Tooltip`）浮层，`ControlCornerRadius`（4 epx）配 `SurfaceStrokeFlyout`，支持悬停与键盘聚焦延时触发、逻辑方位与纯文本或富内容。 | `gpui_base::Tooltip` | [ToolTip](https://learn.microsoft.com/en-us/windows/apps/design/controls/tooltips) |
| `Surface`、`Card`、`Border`、`Divider` | `Surface` / `Card` 层容器（`LayerFillDefault`、`CardBackgroundFillDefault`、`CardStrokeDefault`、`OverlayCornerRadius`/`ControlCornerRadius`，支持可选点击/选中交互）；`Border` 结构边框；1 epx 水平/垂直 `Divider`（`DividerStrokeDefault`）。 | `gpui_base::StyledExt` | [Layering](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/layering) |
| `Expander` | 可折叠标题卡片与展开内容区（`ExpandDirection::Down` / `Up`），包含旋转指示箭头、250 ms 平滑展开动画与 `expanded` 无障碍状态。 | `gpui_base::Collapsible` | [Expander](https://learn.microsoft.com/en-us/windows/apps/design/controls/expander) |
| `SplitView` | 双窗格容器（`Pane` + `Content`），支持 `Inline`、`Overlay`、`CompactInline` 与 `CompactOverlay` 四种展示模式以及逻辑 `Start`/`End` 侧边定位。 | `gpui_base::StyledExt` + 浮层遮罩 | [SplitView](https://learn.microsoft.com/en-us/windows/apps/design/controls/split-view) |
| `ScrollBar`、`ScrollViewer` | WinUI 3 自动隐藏细条指示器（`2 epx`），指针悬停平滑展开为 `12 epx` 可交互轨道、圆角滑块与可选步进箭头按钮。 | `gpui_base::Scrollbar` | [ScrollViewer](https://learn.microsoft.com/en-us/windows/apps/design/controls/scroll-controls) |
| `ScrollView` | 现代 WinUI 3 滚动与缩放视口，支持 `ZoomMode`（`Disabled`/`Enabled`）、`min_zoom_factor`/`max_zoom_factor`/`zoom_factor`（`on_zoom_changed`）、`ScrollingContentOrientation`（`Vertical`/`Horizontal`/`Both`/`None`）、独立的 `ScrollingScrollBarVisibility`（`Auto`/`Visible`/`Hidden`）、`ScrollSnapPoint` 吸附点以及 `Ctrl+Wheel`/`Ctrl++`/`Ctrl+-`/`Ctrl+0` 缩放控制。**GPUI 适配边界：** GPUI 不提供任意子树的 2D 仿射变换矩阵；`ScrollView` 严格执行 WinUI 3 缩放钳制与手势，并将解析后的 `zoom_factor` 传递给响应式 `.content_builder(...)` 与文本缩放，而非对固定像素子树进行光栅缩放。 | `gpui_base::Scrollbar` + GPUI `ScrollHandle` | [ScrollView](https://learn.microsoft.com/en-us/windows/apps/design/controls/scroll-controls) |
| `AnnotatedScrollBar` | WinUI 3 分区标注纵向滚动轨道（含 `content` 与 `scroll_offset` 的 `AnnotatedScrollBarLabel`）、悬停/拖拽交互式 `DetailLabel` 提示胶囊、点击/拖拽跳转与 `on_scroll_requested(offset)` 回调、带 `FocusVisual` 的键盘导航、RTL 边缘镜像以及 `Role::ScrollBar` 无障碍语义。 | 自定义 GPUI 元素 + `ScrollHandle` | [AnnotatedScrollBar](https://learn.microsoft.com/en-us/windows/apps/design/controls/annotated-scrollbar) |

<a id="media-and-animations"></a>

## 媒体与动效

核心特性分组：`media`。

| 组件 | 变体、结构与行为 | `gpui-base` 原语 | WinUI 3 参考 |
| --- | --- | --- | --- |
| `Image` | WinUI 3 图像展示控件，支持 `ImageStretch`（`None`、`Fill`、`Uniform`、`UniformToFill`）、`CornerRadiusRole` 或自定义圆角、受控加载占位与失败回退态、`alt_text`（`Role::Image`）以及可选的 `on_image_opened` / `on_image_failed` 钩子。 | GPUI `img` | [Image](https://learn.microsoft.com/en-us/windows/apps/design/controls/images-imagebrushes) |
| `AnimatedIcon` | 状态驱动的 Fluent 动效图标（`AnimatedIconState`：`Normal`、`PointerOver`、`Pressed`、`Fallback`），内置程序化 GPUI 矢量路径关键帧源（`AnimatedIconSource`：`ChevronDownSmall`、`GlobalNavigationButton`、`Back`、`Search`、`Settings`、`CheckMark` 及自定义 Trait/闭包），支持 RTL 镜像并严格遵守 `theme.motion.reduced_motion` 立即收敛。 | GPUI `canvas` + `PathBuilder` + `animate_with_status` | [AnimatedIcon](https://learn.microsoft.com/en-us/windows/apps/design/controls/animated-icon) |
| `ParallaxView` | 绑定 GPUI `ScrollHandle` 的视差容器（`vertical_shift`、`horizontal_shift`、`vertical_source_start_offset`/`end_offset`、`horizontal_source_start_offset`/`end_offset`、`is_horizontal_shift_clamped`、`is_vertical_shift_clamped`），根据滚动位置计算平滑偏移，并在 `theme.motion.reduced_motion` 为 `true` 时完全禁用视差位移。 | GPUI `ScrollHandle` + 裁剪容器 | [ParallaxView](https://learn.microsoft.com/en-us/windows/apps/design/motion/parallax) |
| `AnimatedVisualPlayer` | 程序化矢量动画播放器（`AnimatedVisualSource` Trait 提供 `duration` 与 `render_frame(progress)`），支持 `play(from, to, looped)`、`pause`、`resume`、`stop`、`set_progress`、`playback_rate`、`auto_play`、可见性门控帧推进，并在开启 `theme.motion.reduced_motion` 时静态渲染回退帧。 | GPUI `canvas` + `is_bounds_visible` | [AnimatedVisualPlayer](https://learn.microsoft.com/en-us/windows/windows-app-sdk/api/winrt/microsoft.ui.xaml.controls.animatedvisualplayer) |

<a id="backend-bound-and-excluded-winui-3-controls"></a>

### 后端绑定与排除的控件边界

以下 WinUI 3 控件依赖外部平台解码器、地图瓦片引擎、跨容器文本流式溢出或嵌入式浏览器引擎，超出纯 GPUI 控件库范围：

- **`MediaPlayerElement`（后端绑定 / 超出范围）：** GPUI 不内置原生音视频解码管线或硬件视频帧纹理表面。应用需自行接入解码与帧渲染后端，并可搭配 `gpui-winui-extras` 中纯 UI 的 `MediaTransportControls` 播放控制条。
- **`MapControl`（后端绑定 / 超出范围）：** GPUI 不内置瓦片地图加载或地理矢量渲染引擎；应用需在 GPUI 容器或画布中自行集成地图后端。
- **`RichTextBlockOverflow`（超出范围）：** GPUI 在单个元素内独立完成文本排版，不暴露跨分离容器的链式文本溢出分栏机制。
- **`WebView2`（明确排除）：** 嵌入操作系统 WebView2 / Chromium 宿主不在 `gpui-winui` 范围之内。

<a id="dialogs-and-flyouts"></a>

## 对话框与浮出控件

核心特性分组：`overlays`。

| 组件 | 变体、结构与行为 | `gpui-base` 原语 | WinUI 3 参考 |
| --- | --- | --- | --- |
| `ContentDialog` | 居中于 `SmokeFillDefault` 遮罩之上的模态对话框（`ElevationLevel::Dialog` 128、`OverlayCornerRadius` 8 epx），包含 `Subtitle` 标题、可滚动正文及最多三个底部操作按钮（`Primary`、`Secondary`、`Close`），支持 `ContentDialogButton` 默认高亮（`Accent` 样式）、焦点陷阱、`Enter`/`Escape` 路由与关闭回焦。 | `gpui_base::Dialog` / `AlertDialog` + `FocusTrapElement` | [ContentDialog](https://learn.microsoft.com/en-us/windows/apps/design/controls/dialogs-and-flyouts/dialogs) |
| `Flyout` | 轻触关闭的 Acrylic/高程瞬态浮层（`ElevationLevel::Flyout` 32、`OverlayCornerRadius` 8 epx），锚定目标并自动视口翻转，支持 `Escape` 关闭与 `ThemeScope` 继承。 | `gpui_base::Popover` | [Flyout](https://learn.microsoft.com/en-us/windows/apps/design/controls/dialogs-and-flyouts/flyouts) |
| `MenuFlyout` | 上下文与命令菜单，支持 `MenuFlyoutItem`、`ToggleMenuFlyoutItem`、`RadioMenuFlyoutItem`、`MenuFlyoutSubItem`（级联子菜单）、`MenuFlyoutSeparator`、前置图标、后置快捷键提示（如 `Ctrl+S`）及方向键/Home/End 漫游导航。 | `gpui_base::Popover` + `Popup` | [Menus and context menus](https://learn.microsoft.com/en-us/windows/apps/design/controls/menus) |
| `TeachingTip` | 目标指向式（带方向尾针）或非指向式引导浮层，支持顶部视觉区（hero content）、图标、标题、副标题、操作/关闭按钮以及 `is_light_dismiss_enabled` 开关。 | `gpui_base::Popover` / `Popup` | [TeachingTip](https://learn.microsoft.com/en-us/windows/apps/design/controls/dialogs-and-flyouts/teaching-tip) |

<a id="navigation"></a>

## 导航控件

核心特性分组：`navigation`。

| 组件 | 变体、结构与行为 | `gpui-base` 原语 | WinUI 3 参考 |
| --- | --- | --- | --- |
| `NavigationView` | 自适应应用壳层，支持 `Auto`、`Left`、`LeftCompact`、`LeftMinimal` 与 `Top` 五种面板模式（`641` / `1008 epx` 断点）。内置可选返回按钮、面板切换按钮、`AutoSuggestBox` 搜索槽、可展开层级 `NavigationViewItem`、`NavigationViewItemHeader`、`NavigationViewItemSeparator`、页脚项（如 Settings）、`InfoBadge`、紧凑模式 `ToolTip` 以及 WinUI 3 标志性的纵向/横向滑动强调色选中胶囊（`3 × 16 epx` / `16 × 3 epx`）。 | `gpui_base::FocusTrapElement`、`Popover`、`Tooltip`、`Scrollbar` | [NavigationView](https://learn.microsoft.com/en-us/windows/apps/design/controls/navigationview) |
| `BreadcrumbBar` | 以逻辑右向箭头分隔的层级面包屑；空间不足时自动将前导层级折叠入省略号（`...`）`MenuFlyout` 并保持当前项可见。 | `gpui_base::Button` + `Popover` | [BreadcrumbBar](https://learn.microsoft.com/en-us/windows/apps/design/controls/breadcrumbbar) |
| `TabView` | 专为与 `MicaAlt` `TitleBar` 融合设计的文档标签栏，支持 `TabWidthMode`（`Equal`、`SizeToContent`、`Compact`）、每标签图标/标题/关闭按钮、新建（`+`）按钮、溢出滚动按钮、首尾自定义槽以及 `Ctrl+Tab` / `Ctrl+W` 快捷键。 | `gpui_base::Tabs` | [TabView](https://learn.microsoft.com/en-us/windows/apps/design/controls/tab-view) |
| `SelectorBar`、`Pivot` | 轻量级横向分段切换器（带底部滑动强调色胶囊的 `SelectorBar`）与标签页分区切换器（`Pivot`），支持 Left/Right/Home/End 漫游焦点。 | `gpui_base::Tabs` | [SelectorBar](https://learn.microsoft.com/en-us/windows/apps/design/controls/selectorbar) |

<a id="optional-component-families"></a>

## 可选组件族

可选组件族位于 `gpui-winui-extras`，通过 `gpui-winui` 门面按需启用：

| 特性 | 包含组件 | 设计摘要与 `gpui-base` 依托 |
| --- | --- | --- |
| `collections` | `ListView`、`GridView`、`ListBox`、`ItemsRepeater`、`ItemsView`、`TreeView`、`DataGrid`、`FlipView`、`PipsPager`、`SwipeControl`、`RefreshContainer`、`RefreshVisualizer`、`SemanticZoom` | `ListView` 与 `GridView` 基于 `gpui_base::VirtualList` 提供单选/多选/扩展选择、WinUI 选中胶囊、多选复选框覆盖层及 `GridView` 二维键盘漫游焦点；`ListBox` 提供经典带边框内联选择列表（`Single`/`Multiple`/`Extended`）；`ItemsRepeater` 提供无选择态、布局无关的虚拟化数据重复器（`StackLayout`、`UniformGridLayout`、`LinedFlowLayout`），`ItemsView` 在其上统一整合 `ItemsViewSelectionMode`、漫游焦点、选中胶囊/复选框及激活与选择回调；`TreeView` 虚拟化展平后的 `gpui_base::Tree` 节点并提供层级展开箭头、三态父子联动勾选与漫游焦点；`DataGrid` 组合 `gpui_base::Table` + `VirtualList` 支持列排序、列宽拖拽调整、多选与自定义单元格渲染；`FlipView` + `PipsPager` 与 `SwipeControl` 提供遵守减弱动效的平滑滑动过渡；`RefreshContainer` 集成 `RefreshVisualizer` 圆形下拉进度环；`SemanticZoom` 支持 `ZoomedInView` / `ZoomedOutView` 缩放透明过渡及 `Ctrl+-`/`Ctrl++` 快捷键切换。 |
| `menus-toolbars` | `MenuBar`、`CommandBar`、`CommandBarFlyout`、`AppBarButton`、`AppBarToggleButton`、`AppBarSeparator`、`AppBarElementContainer`、`XamlUICommand`、`StandardUICommand` | `MenuBar` 提供顶部横向菜单栏及悬停切换的 `MenuFlyout` 级联展开；`CommandBar` 呈现主命令（`DefaultLabelPosition`：`Bottom`/`Right`/`Collapsed`），支持通过 `AppBarElementContainer` 承载自定义控件、通过 `is_open` 展开标签与次级菜单，并在宽度受限时动态测量并溢出主命令至 `...` `MenuFlyout`；`XamlUICommand` 与 `StandardUICommand` 提供基于 `WinUiStrings` 的可复用本地化命令定义并可绑定至 `AppBarButton` 和 `CommandBar`；`CommandBarFlyout` 将紧凑横向命令条与可展开纵向菜单组合。 |
| `settings` | `SettingsCard`、`SettingsExpander` | Windows 11 设置页布局原语（`CardBackgroundFillDefault` + `CardStrokeDefault`、`ControlCornerRadius`、16 epx 内边距）：图标槽、主标题（`Body`）、副说明（`TextFillSecondary` 的 `Caption`）、尾部交互控件槽、可点击带箭头变体，以及带旋转指示箭头、`Collapsible::reveal` 平滑展开动画（遵守减弱动效）和 `items_header` / `items_footer` 插槽的可展开子设置项。 |
| `date-time` | `CalendarView`、`CalendarDatePicker`、`DatePicker`、`TimePicker` | 基于 `gpui_base::Calendar`、`gpui_base::TimeField`、`WinUiStrings` 与 `jiff::civil::{Date, Time, Weekday}`。`CalendarView` 支持月/年/十年视图缩放、禁用日期、单/多选与 RTL 感知的键盘网格导航（`Left`/`Right`/`Up`/`Down`/`Home`/`End`/`PageUp`/`PageDown`/`Enter`/`Space`）；`CalendarDatePicker` 将其锚定在浮层中；`DatePicker` 与 `TimePicker` 提供支持键盘导航的 WinUI 3 列选择器浮层，支持 12/24 小时制与分钟步长。 |
| `color-picker` | `ColorPicker` | 基于 `gpui_base::ColorPicker`，提供连续平滑二维 HSV 色谱（`ColorSpectrumShape::Box` 或 `ColorSpectrumShape::Ring`）、色相/明度/透明度滑块、可选 Hex/RGB/HSV 数值输入与 `is_more_button_visible` 折叠开关，以及实时预览色块。 |
| `rich-text` | `RichTextBlock`、`RichEditBox`、`MarkdownView` | `RichTextBlock` 与 `MarkdownView` 基于 `gpui_base::SelectableText` 与 `gpui_base::TextView`，应用 Windows 排版阶梯、`AccentTextFillPrimary` 链接以及 WinUI 风格代码块/表格/提示框表面。`RichEditBox` 采用自定义属性分段文档模型 `RichEditDocument`（`RichEditBoxState`、多步撤销/重做、粗体/斜体/下划线/删除线、前景与高亮色、字号、段落对齐以及纯文本/Markdown 导出），结合 `TextControlElevationBorder`、可选固定或 `CommandBarFlyout` 风格格式工具栏与键盘快捷键（`Ctrl+B/I/U/Z/Y/A`）。 |
| `media-controls`（`extras/media`） | `MediaTransportControls` | 纯 UI、后端无关的 WinUI 3 媒体播放控制条（播放/暂停、停止、快退/快进、上一曲/下一曲、带已播/剩余时间的进度 `Slider`、静音与音量滑块、倍速菜单、循环播放、全屏切换以及 `is_compact` 单行紧凑模式），复用内置 Fluent 媒体图标与 `WinUiStrings`。 |
| `window-chrome` | `TitleBar`、`CaptionButtons` | WinUI 3 自定义标题栏（承载搜索/标签时高 `48 epx`，紧凑模式 `32 epx`），包含返回按钮、导航窗格切换按钮（`is_pane_toggle_button_visible`）、`left_header`/`right_header` 槽、应用图标、标题（`Caption`）、副标题、自定义内容槽、无缝 `TabView` 外框集成模式与窗口控制按钮，融合 `Mica`/`MicaAlt` 背景、Windows 原生贴靠布局、macOS 交通灯留白与 Linux CSD/SSD 路由。 |
