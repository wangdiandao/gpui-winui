# 控件

[English](component.md) | 中文

<a id="porting-contract"></a>

## 移植约定

每个控件都是其上游实现的移植。满足以下条件时移植才算完成：

1. **模板。**复现上游模板的部件与布局；源文件开头以注释注明上游 XAML 文件、样式键与锁定版本。
2. **资源。**所有颜色、尺寸、粗细、圆角与字体都来自生成的资源键或样式 Setter。评审拒绝字面设计数值。
3. **视觉状态。**模板的每个视觉状态组对应一个 Rust 枚举，每个状态应用与模板 Setter 和故事板相同的资源，时长与关键样条也相同。
4. **行为。**指针、键盘、焦点与选择行为遵循上游实现，包括处理哪些按键以及何时触发事件。
5. **无障碍。**控件公开与其上游自动化对等体相同的角色、名称与状态。
6. **Gallery。**移植该控件 WinUI 3 Gallery 页面上的示例（[实现状态](#实现状态)中列出的除外），并在浅色与深色下通过[对照检查](development.zh.md#gallery-对照)。

<a id="feature-groups"></a>

## 功能分组

`gpui-winui-controls` 与门面的 Cargo 特性遵循 WinUI 3 Gallery 目录的分组。启用一个分组也会启用构成其控件所需的分组，例如 `collections` 会启用 `scrolling`、`status-info` 与 `layout`。

| 特性 | 控件 |
| --- | --- |
| `basic-input` | Button、DropDownButton、HyperlinkButton、RepeatButton、ToggleButton、SplitButton、ToggleSplitButton、CheckBox、ColorPicker、ComboBox、RadioButton、RadioButtons、RatingControl、Slider、ToggleSwitch |
| `text` | AutoSuggestBox、NumberBox、PasswordBox、RichEditBox、RichTextBlock、TextBlock、TextBox |
| `status-info` | InfoBadge、InfoBar、ProgressBar、ProgressRing、ToolTip |
| `dialogs-flyouts` | ContentDialog、Flyout、MenuFlyout、Popup、TeachingTip |
| `menus-toolbars` | AppBarButton、AppBarSeparator、AppBarToggleButton、CommandBar、CommandBarFlyout、MenuBar、SwipeControl、StandardUICommand、XamlUICommand |
| `collections` | FlipView、GridView、ItemContainer、ItemsRepeater、ItemsView、ListBox、ListView、TableView、TreeView |
| `navigation` | BreadcrumbBar、NavigationView、Pivot、SelectorBar、TabView |
| `scrolling` | AnnotatedScrollBar、PipsPager、PagerControl、ScrollView、ScrollViewer、SemanticZoom |
| `layout` | Border、Canvas、Expander、Grid、LayoutPanel、RelativePanel、SplitView、StackPanel、VariableSizedWrapGrid、WrapPanel、Viewbox |
| `date-time` | CalendarDatePicker、CalendarView、DatePicker、TimePicker |
| `media` | Image、PersonPicture |
| `styles` | AcrylicBrush、AnimatedIcon、IconElement、Line、Shape、RadialGradientBrush、系统背景材质、ThemeShadow |
| `windowing` | AppWindowTitleBar、TitleBar |

<a id="date-and-time-values"></a>

## 日期与时间值

`date-time` 控件以公历（WinUI 的默认日历）交换 `Date`（年、月、日）与 `Time`（时、分）值。与其他控件一样，它们是受控控件：`CalendarView` 报告 `SelectedDatesChanged`，`CalendarDatePicker` 报告 `DateChanged`，`DatePicker` 报告 `SelectedDateChanged`，`TimePicker` 报告 `SelectedTimeChanged`。文本使用上游控件传给 `DateTimeFormatter` 的模式格式化（例如 `{month.full}`、`{day.integer}`、`{hour.integer(1)}` 与 `shortdate`）。“今天”与当前时间在 Windows 上读取本地时钟，在其他平台上使用 UTC。

- **`CalendarView`** 提供月、年、十年视图，标题、导航按钮与键盘处理与上游一致：方向键按项移动，Home 与 End 转到当前范围的第一项与最后一项，Page Up 与 Page Down 切换范围，Ctrl+Up 与 Ctrl+Down 切换视图。`SelectionMode` 为 `None`、`Single` 或 `Multiple`；禁用日期来自回调，对应应用在 `CalendarViewDayItemChanging` 中设置 `IsBlackout`。
- **`CalendarDatePicker`** 在自身下方的浮出控件中打开 `CalendarView`，选取日期后关闭。
- **`DatePicker`** 与 **`TimePicker`** 打开覆盖在自身之上、由 `LoopingSelector` 列组成的选取器浮出控件，高亮行居中于控件，通过确认按钮、Enter 或 Space 提交值。

<a id="virtualization"></a>

## 虚拟化

与对应的 WinUI 面板一样，可滚动的集合控件只构建可见范围内的项：`ListView`、`TableView`、`GridView`（`ItemsWrapGrid`），以及使用设置了项高度的 `UniformGridLayout` 的 `ItemsRepeater` 与 `ItemsView`。其他布局需要每一项的尺寸，因此会构建全部项。`GridView` 或 `ItemsView` 中获得焦点的项（或 Tab 停靠项）离开可见范围后仍保持构建，以便继续接收按键。项离开可见范围后仍需保留的状态应由应用持有，而不是放在项的元素中。

<a id="animated-icons"></a>

## 动画图标

凡 WinUI 模板使用 `AnimatedIcon` 之处，控件都播放同一个动画视觉：片段、关键帧与缓动来自 `controls/dev/AnimatedIcon/AnimatedVisuals`，图标状态跟随指针与控件状态。片段播放期间发生的状态变化会等待该片段结束，这是 `AnimatedIcon` 的默认排队行为。

| 动画视觉 | 控件 |
| --- | --- |
| `AnimatedAcceptVisualSource` | CheckBox、ItemContainer 的选择复选框 |
| `AnimatedBackVisualSource` | NavigationView 与 TitleBar 的后退按钮 |
| `AnimatedChevronDownSmallVisualSource` | ComboBox、DropDownButton、SplitButton、ToggleSplitButton |
| `AnimatedChevronUpDownSmallVisualSource` | Expander、NavigationViewItem |
| `AnimatedGlobalNavigationButtonVisualSource` | NavigationView 与 TitleBar 的窗格切换按钮 |
| `AnimatedSettingsVisualSource` | NavigationView 的设置项 |

`AnimatedIcon` 与 `NavigationViewItem::animated_icon` 接受以上各源，以及 `AnimatedChevronRightDownSmallVisualSource` 与 `AnimatedFindVisualSource`。

<a id="navigationview-selection-indicator"></a>

## NavigationView 选中标识

选择变化时，原选中项与新选中项各显示一个标识（`NavigationView::PlayIndicatorAnimations`）。两者在 600 毫秒内从一项拉伸到另一项，再收缩回原长。项的 `LayoutRoot` 设有 `CornerRadius`，会裁剪其内容，因此每个标识只在自己的项内可见，不会越过中间的项。在不同层级的项之间，两个标识改为在原位收缩与伸长。

<a id="tableview"></a>

## TableView

`TableView`（`Microsoft.UI.Xaml.Controls.Tabular`）以开发者定义的列将项显示为行。其尺寸与画刷来自 Tabular 库的 `TableView*`、`TabularSurface*`、`SortIndicator*` 与 `ResizeGripper*` 资源。与其他集合控件一样，它是受控控件：应用拥有数据及其整形。

- **列。**`TableViewColumn` 是文本列（每项一个单元格文本）或模板列（每项一个单元格元素）。列宽为像素值或剩余宽度的星号份额，并限制在 `MinWidth` 与 `MaxWidth` 之间。标题单元格使用当前密度的标题内边距与 SemiBold 标题字号；文本单元格使用当前密度的单元格内边距，并以省略号截断。
- **行。**应用按显示顺序传入要显示的项索引，或传入项索引分组。行是虚拟化的。分组标题显示键、项数与展开箭头，并报告展开变化；获得焦点的分组标题上 Enter 与 Space 切换展开，Right 与 Left 展开与折叠。
- **排序。**在 `CanUserSortColumns` 与列的 `CanSort` 均启用时，单击标题会按列的 `SortCycle` 推进其 `SortDirection`，并以该列与下一方向引发 `Sorted`；由应用重新排列项。标题显示排序箭头。
- **调整列宽。**在 `CanUserResizeColumns` 与列的 `CanResize` 均启用时，标题尾边缘的调整手柄改变列宽；获得焦点的标题上 Left 与 Right 按手柄的键盘步长调整列宽，按住 Shift 时为四倍步长，Escape 取消拖动。
- **冻结列。**位于开头且 `FrozenEdge` 为 `Leading` 的列在其他列水平滚动时保持不动。
- **选择与键盘。**`SelectionMode` 为 `None` 或 `Single`。Up、Down、Home、End、Page Up 与 Page Down 在行间移动焦点并选中获得焦点的行；按住 Ctrl 时只移动焦点，Space 选中获得焦点的行。
- **编辑。**除非表格或列为只读，双击文本单元格或按 F2 会在其上打开 `TextBox`。Enter 提交，Escape 取消；`CellEditEnding` 报告操作与文本，应用可在提交未通过验证时保持编辑器打开。
- **呈现。**`Density`（`Compact`、`Standard`、`Comfortable`）选择行高与内边距，`GridLinesVisibility` 选择水平与垂直网格线，`RowBackground` 与 `AlternatingRowBackground` 为行着色，没有行时由空模板代替行。

<a id="titlebar-drag-regions"></a>

## TitleBar 拖动区域

作为窗口标题栏使用的 `TitleBar` 通过其空白区域拖动窗口。WinUI 会遍历 `TitleBar.Content` 并排除找到的交互控件；GPUI 元素无法遍历，因此由应用声明这些区域，与 `TitleBar.IsDragRegion` 相同：

- 默认情况下，整个内容槽都是交互区域，不会拖动窗口。
- `content_is_drag_region(true)` 使内容槽可拖动，包括未占满内容槽的控件旁边的空白。
- `TitleBar::interactive(element)` 将可拖动内容槽中的元素标记为交互元素（`IsDragRegion="False"`），其边界内不会拖动窗口。

与 WinUI 一致，`LeftHeader` 与 `RightHeader` 始终是交互区域。

<a id="implementation-status"></a>

## 实现状态

控件按 [#27](https://github.com/wangdiandao/gpui-winui/issues/27) 跟踪的里程碑实现。控件只有在移植完成后才会出现在门面中。

| 特性 | 状态 |
| --- | --- |
| `basic-input` | 已移植。 |
| `text` | 已移植。 |
| `status-info` | 已移植。 |
| `dialogs-flyouts` | 已移植。 |
| `menus-toolbars` | 已移植。 |
| `collections` | 已移植。 |
| `navigation` | 已移植。 |
| `scrolling` | 已移植。 |
| `layout` | 已移植。 |
| `date-time` | 已移植。 |
| `media` | 已移植。 |
| `styles` | 已移植。 |
| `windowing` | 已移植。 |

Gallery 移植了 WinUI 3 Gallery 外壳（导航窗格、标题栏搜索、主页、全部控件页、分组页、搜索结果页与设置页）、设计、辅助功能、动效与系统页面，以及上述控件的条目页。与 WinUI 3 Gallery 一样，`ListBox` 与 `ItemContainer` 没有页面。每个已移植页面都已使用 [`cargo xtask parity`](development.zh.md#gallery-对照) 在浅色与深色主题下与 WinUI 3 Gallery 对照；剩余差异记录在 [#27](https://github.com/wangdiandao/gpui-winui/issues/27) 的各个拉取请求中。

主题在 GPUI 中没有对应物的页面未移植，Gallery 也不列出它们：

- **XAML 与 .NET：**XamlResources、XamlStyles、Binding、Templates、CustomUserControls、CustomXamlConditionals、ScratchPad、XamlCompInterop、ContentIsland。
- **媒体、网页与输入：**AnimatedVisualPlayer、CaptureElementPreview、Chart、InkCanvas、MapControl、MediaPlayerElement、PullToRefresh、Sound、WebView2。
- **Windows 外壳：**AppNotification、BadgeNotificationManager、JumpList、StoragePickers。

已移植页面中的以下示例也未移植：

- **Clipboard：**文件、历史记录与漫游，以及其他剪贴板操作。
- **IconElement：**SVG 形式的 `ImageIcon`。
- **Image：**`NineGrid`。
- **ItemsRepeater：**`FlowLayout` 虚拟化、动画滚动与虚拟化滚动列表。
- **MenuFlyout：**`SplitMenuFlyoutItem`。
- **RichEditBox：**自定义编辑器、数学公式与 MathML。
- **RichTextBlock：**溢出到 `RichTextBlockOverflow`。

Gallery 是本项目自己的应用，名为“GPUI WinUI Gallery”。与 WinUI 3 Gallery 不同，其主页头部只有一个指向本仓库的磁贴；条目页的 Source 菜单与 Copy link 指向控件和示例页的 Rust 文件；设置页的 About 显示本项目的版本、仓库、依赖与许可。所链接的文件由 `apps/gallery/src/project.rs` 根据页面注册推导，不符合文件命名规则的例外也记录在该文件中。
