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
6. **Gallery。**移植该控件 WinUI 3 Gallery 页面上的每个示例，并在浅色与深色下通过[对照检查](development.zh.md#gallery-对照)。

<a id="feature-groups"></a>

## 功能分组

`gpui-winui-controls` 与门面的 Cargo 特性遵循 WinUI 3 Gallery 目录的分组。

| 特性 | 控件 |
| --- | --- |
| `basic-input` | Button、DropDownButton、HyperlinkButton、RepeatButton、ToggleButton、SplitButton、ToggleSplitButton、CheckBox、ColorPicker、ComboBox、RadioButton、RadioButtons、RatingControl、Slider、ToggleSwitch |
| `text` | AutoSuggestBox、NumberBox、PasswordBox、RichEditBox、RichTextBlock、TextBlock、TextBox |
| `status-info` | InfoBadge、InfoBar、ProgressBar、ProgressRing、ToolTip |
| `dialogs-flyouts` | ContentDialog、Flyout、MenuFlyout、Popup、TeachingTip |
| `menus-toolbars` | AppBarButton、AppBarSeparator、AppBarToggleButton、CommandBar、CommandBarFlyout、MenuBar、SwipeControl、StandardUICommand、XamlUICommand |
| `collections` | FlipView、GridView、ItemsRepeater、ItemsView、ListView、PullToRefresh、TableView、TreeView |
| `navigation` | BreadcrumbBar、NavigationView、Pivot、SelectorBar、TabView |
| `scrolling` | AnnotatedScrollBar、PipsPager、PagerControl、ScrollView、ScrollViewer、SemanticZoom |
| `layout` | Border、Canvas、Expander、Grid、RelativePanel、SplitView、StackPanel、VariableSizedWrapGrid、WrapPanel、Viewbox |
| `date-time` | CalendarDatePicker、CalendarView、DatePicker、TimePicker |
| `media` | Image、PersonPicture |
| `styles` | AcrylicBrush、AnimatedIcon、IconElement、Line、Shape、RadialGradientBrush、系统背景材质、ThemeShadow |
| `windowing` | TitleBar |

<a id="implementation-status"></a>

## 实现状态

控件按 [#27](https://github.com/wangdiandao/gpui-winui/issues/27) 跟踪的里程碑实现。控件只有在移植完成后才会出现在门面中。
