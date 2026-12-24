# Controls

English | [中文](component.zh.md)

<a id="移植约定"></a>

## Porting contract

Every control is a port of its upstream implementation. A port is complete when:

1. **Template.** The parts and layout of the upstream template are reproduced, and the source file starts with a comment that names the upstream XAML file, style key, and pinned revision.
2. **Resources.** Every color, size, thickness, radius, and font comes from a generated resource key or a style setter. Literal design values are rejected in review.
3. **Visual states.** Each visual state group of the template is a Rust enum, and each state applies the same resources as the template's setters and storyboards, with the same durations and key splines.
4. **Behavior.** Pointer, keyboard, focus, and selection behavior follows the upstream implementation, including which keys are handled and when events are raised.
5. **Accessibility.** The control exposes the role, name, and state that its upstream automation peer exposes.
6. **Gallery.** The examples on the control's WinUI 3 Gallery page are ported, except those listed under [Implementation status](#implementation-status), and pass the [parity check](development.md#gallery-parity) in Light and Dark.

<a id="功能分组"></a>

## Feature groups

Cargo features of `gpui-winui-controls` and the facade follow the groups of the WinUI 3 Gallery catalog. A group also enables the groups its controls are built from; for example, `collections` enables `scrolling`, `status-info`, and `layout`.

| Feature | Controls |
| --- | --- |
| `basic-input` | Button, DropDownButton, HyperlinkButton, RepeatButton, ToggleButton, SplitButton, ToggleSplitButton, CheckBox, ColorPicker, ComboBox, RadioButton, RadioButtons, RatingControl, Slider, ToggleSwitch |
| `text` | AutoSuggestBox, NumberBox, PasswordBox, RichEditBox, RichTextBlock, TextBlock, TextBox |
| `status-info` | InfoBadge, InfoBar, ProgressBar, ProgressRing, ToolTip |
| `dialogs-flyouts` | ContentDialog, Flyout, MenuFlyout, Popup, TeachingTip |
| `menus-toolbars` | AppBarButton, AppBarSeparator, AppBarToggleButton, CommandBar, CommandBarFlyout, MenuBar, SwipeControl, StandardUICommand, XamlUICommand |
| `collections` | FlipView, GridView, ItemContainer, ItemsRepeater, ItemsView, ListBox, ListView, TableView, TreeView |
| `navigation` | BreadcrumbBar, NavigationView, Pivot, SelectorBar, TabView |
| `scrolling` | AnnotatedScrollBar, PipsPager, PagerControl, ScrollView, ScrollViewer, SemanticZoom |
| `layout` | Border, Canvas, Expander, Grid, LayoutPanel, RelativePanel, SplitView, StackPanel, VariableSizedWrapGrid, WrapPanel, Viewbox |
| `date-time` | CalendarDatePicker, CalendarView, DatePicker, TimePicker |
| `media` | Image, PersonPicture |
| `styles` | AcrylicBrush, AnimatedIcon, IconElement, Line, Shape, RadialGradientBrush, system backdrops, ThemeShadow |
| `windowing` | AppWindowTitleBar, TitleBar |

<a id="日期与时间值"></a>

## Date and time values

The `date-time` controls exchange `Date` (year, month, day) and `Time` (hour, minute) values in the Gregorian calendar, the calendar WinUI uses by default. Like other controls they are controlled: `CalendarView` reports `SelectedDatesChanged`, `CalendarDatePicker` reports `DateChanged`, `DatePicker` reports `SelectedDateChanged`, and `TimePicker` reports `SelectedTimeChanged`. Text is formatted with the patterns the upstream controls pass to `DateTimeFormatter` (for example `{month.full}`, `{day.integer}`, `{hour.integer(1)}`, and `shortdate`). "Today" and the current time are read from the local clock on Windows and from UTC on other platforms.

- **`CalendarView`** shows month, year, and decade views with the upstream header, navigation buttons, and keyboard handling: arrow keys move by item, Home and End go to the first and last item of the scope, Page Up and Page Down change the scope, and Ctrl+Up and Ctrl+Down switch views. `SelectionMode` is `None`, `Single`, or `Multiple`; blackout dates come from a callback, as an app sets `IsBlackout` in `CalendarViewDayItemChanging`.
- **`CalendarDatePicker`** opens a `CalendarView` in a flyout below itself and closes it when a date is picked.
- **`DatePicker`** and **`TimePicker`** open a picker flyout of `LoopingSelector` columns over themselves, with the highlighted row centered on the control, and commit the value with the accept button, Enter, or Space.

<a id="虚拟化"></a>

## Virtualization

Like their WinUI panels, the scrolling collections build only the items in view: `ListView`, `TableView`, `GridView` (`ItemsWrapGrid`), and `ItemsRepeater` and `ItemsView` with a `UniformGridLayout` that sets an item height. The other layouts need the size of every item and build them all. The item with focus, or the tab stop, of a `GridView` or `ItemsView` stays built out of view so that it keeps receiving keys. State an item must keep while it is out of view belongs to the application, not to the item's element.

<a id="动画图标"></a>

## Animated icons

Where a WinUI template uses `AnimatedIcon`, the control plays the same animated visual: the segments, key frames, and easing come from `controls/dev/AnimatedIcon/AnimatedVisuals`, and the icon's state follows the pointer and the control. A state that changes while a segment plays waits for it, the default `AnimatedIcon` queue behavior.

| Animated visual | Controls |
| --- | --- |
| `AnimatedAcceptVisualSource` | CheckBox, ItemContainer selection check box |
| `AnimatedBackVisualSource` | NavigationView and TitleBar back buttons |
| `AnimatedChevronDownSmallVisualSource` | ComboBox, DropDownButton, SplitButton, ToggleSplitButton |
| `AnimatedChevronUpDownSmallVisualSource` | Expander, NavigationViewItem |
| `AnimatedGlobalNavigationButtonVisualSource` | NavigationView and TitleBar pane toggle buttons |
| `AnimatedSettingsVisualSource` | NavigationView settings item |

`AnimatedIcon` and `NavigationViewItem::animated_icon` take these sources, `AnimatedChevronRightDownSmallVisualSource`, and `AnimatedFindVisualSource`.

<a id="navigationview-选中标识"></a>

## NavigationView selection indicator

When the selection moves, the item being left and the item being selected each show an indicator (`NavigationView::PlayIndicatorAnimations`). Over 600 ms both stretch from one item to the other and shrink again. The `CornerRadius` of the item's `LayoutRoot` clips its content, so each indicator shows only inside its own item and never crosses the items in between. Between items of different depth the indicators shrink and grow in place instead.

<a id="tableview"></a>

## TableView

`TableView` (`Microsoft.UI.Xaml.Controls.Tabular`) shows items as rows of developer-defined columns. Its metrics and brushes are the `TableView*`, `TabularSurface*`, `SortIndicator*`, and `ResizeGripper*` resources of the Tabular library. Like other collection controls it is controlled: the application owns the data and its shaping.

- **Columns.** A `TableViewColumn` is a text column (a cell text per item) or a template column (a cell element per item). Its width is in pixels or a star share of the remaining width, clamped to `MinWidth` and `MaxWidth`. Header cells use the density's header padding and the SemiBold header font size; text cells use the density's cell padding and trim with an ellipsis.
- **Rows.** The application passes the item indices to show, in display order, or groups of item indices. Rows are virtualized. Group headers show the key, the item count, and an expand chevron, and report expansion changes; Enter and Space toggle a focused group header, and Right and Left expand and collapse it.
- **Sorting.** With `CanUserSortColumns` and a column's `CanSort`, clicking a header moves its `SortDirection` through the column's `SortCycle` and raises `Sorted` with the column and the next direction; the application reorders its items. The header shows the sort chevron.
- **Resizing.** With `CanUserResizeColumns` and a column's `CanResize`, the resize gripper at a header's trailing edge changes the column width; Left and Right on a focused header resize it by the gripper's keyboard increment, four times that with Shift, and Escape cancels a drag.
- **Frozen columns.** Columns with `FrozenEdge` `Leading` at the start stay in place while the other columns scroll horizontally.
- **Selection and keyboard.** `SelectionMode` is `None` or `Single`. Up, Down, Home, End, Page Up, and Page Down move focus between rows and select the focused row; with Ctrl they move focus only, and Space selects the focused row.
- **Editing.** Unless the table or the column is read-only, double-clicking a text cell or pressing F2 opens a `TextBox` over it. Enter commits and Escape cancels; `CellEditEnding` reports the action and the text, and the application can keep the editor open after a commit that fails validation.
- **Presentation.** `Density` (`Compact`, `Standard`, `Comfortable`) selects row heights and paddings, `GridLinesVisibility` selects horizontal and vertical lines, `RowBackground` and `AlternatingRowBackground` band the rows, and the empty template replaces the rows when there are none.

<a id="titlebar-拖动区域"></a>

## TitleBar drag regions

A `TitleBar` used as the window's title bar drags the window from its empty area. WinUI walks `TitleBar.Content` and excludes the interactive controls it finds; GPUI elements cannot be walked, so the application states the regions, as with `TitleBar.IsDragRegion`:

- By default the whole content slot is interactive and does not drag the window.
- `content_is_drag_region(true)` makes the content slot draggable, including the empty space beside a control that does not fill it.
- `TitleBar::interactive(element)` marks an element inside a draggable slot as interactive (`IsDragRegion="False"`); its bounds do not drag the window.

`LeftHeader` and `RightHeader` are always interactive, as in WinUI.

<a id="实现状态"></a>

## Implementation status

Controls are implemented in milestones tracked by [#27](https://github.com/wangdiandao/gpui-winui/issues/27). A control appears in the facade only after its port is complete.

| Feature | Status |
| --- | --- |
| `basic-input` | Ported. |
| `text` | Ported. |
| `status-info` | Ported. |
| `dialogs-flyouts` | Ported. |
| `menus-toolbars` | Ported. |
| `collections` | Ported. |
| `navigation` | Ported. |
| `scrolling` | Ported. |
| `layout` | Ported. |
| `date-time` | Ported. |
| `media` | Ported. |
| `styles` | Ported. |
| `windowing` | Ported. |

The Gallery ports the WinUI 3 Gallery shell (navigation pane, title bar search, Home, All controls, section, search results, and Settings pages), the Design, Accessibility, Motion, and System pages, and the item pages of the controls above. `ListBox` and `ItemContainer` have no page, as in the WinUI 3 Gallery. Every ported page was compared with the WinUI 3 Gallery in Light and Dark with [`cargo xtask parity`](development.md#gallery-parity); the remaining differences are listed in the pull requests of [#27](https://github.com/wangdiandao/gpui-winui/issues/27).

Pages whose subject has no equivalent in GPUI are not ported, and the Gallery does not list them:

- **XAML and .NET:** XamlResources, XamlStyles, Binding, Templates, CustomUserControls, CustomXamlConditionals, ScratchPad, XamlCompInterop, ContentIsland.
- **Media, web, and input:** AnimatedVisualPlayer, CaptureElementPreview, Chart, InkCanvas, MapControl, MediaPlayerElement, PullToRefresh, Sound, WebView2.
- **Windows shell:** AppNotification, BadgeNotificationManager, JumpList, StoragePickers.

These examples of ported pages are not ported either:

- **Clipboard:** files, history and roaming, and other clipboard operations.
- **IconElement:** the SVG `ImageIcon`.
- **Image:** `NineGrid`.
- **ItemsRepeater:** `FlowLayout` virtualization, animated scrolling, and the virtualized scrolling lists.
- **MenuFlyout:** `SplitMenuFlyoutItem`.
- **RichEditBox:** the custom editor, math, and MathML.
- **RichTextBlock:** overflow into `RichTextBlockOverflow`.

The Gallery is this project's own app, "GPUI WinUI Gallery". Unlike the WinUI 3 Gallery, its Home header has one tile, for this repository; the Source menu and Copy link of an item page point to the Rust files of the control and the sample page; and Settings > About shows this project's version, repository, dependencies, and license. The linked files are derived from the page registration in `apps/gallery/src/project.rs`, which holds the exceptions to the file naming.
