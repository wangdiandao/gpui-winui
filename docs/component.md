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
6. **Gallery.** Every example on the control's WinUI 3 Gallery page is ported and passes the [parity check](development.md#gallery-parity) in Light and Dark.

<a id="功能分组"></a>

## Feature groups

Cargo features of `gpui-winui-controls` and the facade follow the groups of the WinUI 3 Gallery catalog.

| Feature | Controls |
| --- | --- |
| `basic-input` | Button, DropDownButton, HyperlinkButton, RepeatButton, ToggleButton, SplitButton, ToggleSplitButton, CheckBox, ColorPicker, ComboBox, RadioButton, RadioButtons, RatingControl, Slider, ToggleSwitch |
| `text` | AutoSuggestBox, NumberBox, PasswordBox, RichEditBox, RichTextBlock, TextBlock, TextBox |
| `status-info` | InfoBadge, InfoBar, ProgressBar, ProgressRing, ToolTip |
| `dialogs-flyouts` | ContentDialog, Flyout, MenuFlyout, Popup, TeachingTip |
| `menus-toolbars` | AppBarButton, AppBarSeparator, AppBarToggleButton, CommandBar, CommandBarFlyout, MenuBar, SwipeControl, StandardUICommand, XamlUICommand |
| `collections` | FlipView, GridView, ItemsRepeater, ItemsView, ListView, TableView, TreeView |
| `navigation` | BreadcrumbBar, NavigationView, Pivot, SelectorBar, TabView |
| `scrolling` | AnnotatedScrollBar, PipsPager, PagerControl, ScrollView, ScrollViewer, SemanticZoom |
| `layout` | Border, Canvas, Expander, Grid, LayoutPanel, RelativePanel, SplitView, StackPanel, VariableSizedWrapGrid, WrapPanel, Viewbox |
| `date-time` | CalendarDatePicker, CalendarView, DatePicker, TimePicker |
| `media` | Image, PersonPicture |
| `styles` | AcrylicBrush, AnimatedIcon, IconElement, Line, Shape, RadialGradientBrush, system backdrops, ThemeShadow |
| `windowing` | AppWindowTitleBar, TitleBar |

<a id="日期与时间值"></a>

## Date and time values

The `date-time` controls exchange `Date` (year, month, day) and `Time` (hour, minute) values in the Gregorian calendar, the calendar WinUI uses by default. Like other controls they are controlled: `CalendarView` reports `SelectedDatesChanged`, `CalendarDatePicker` reports `DateChanged`, `DatePicker` reports `SelectedDateChanged`, and `TimePicker` reports `SelectedTimeChanged`. Text is formatted with the patterns the upstream controls pass to `DateTimeFormatter` (for example `{month.full}`, `{day.integer}`, `{hour.integer(1)}`, and `shortdate`). "Today" and the current time are read from the local clock.

- **`CalendarView`** shows month, year, and decade views with the upstream header, navigation buttons, and keyboard handling: arrow keys move by item, Home and End go to the first and last item of the scope, Page Up and Page Down change the scope, and Ctrl+Up and Ctrl+Down switch views. `SelectionMode` is `None`, `Single`, or `Multiple`; blackout dates come from a callback, as an app sets `IsBlackout` in `CalendarViewDayItemChanging`.
- **`CalendarDatePicker`** opens a `CalendarView` in a flyout below itself and closes it when a date is picked.
- **`DatePicker`** and **`TimePicker`** open a picker flyout of `LoopingSelector` columns over themselves, with the highlighted row centered on the control, and commit the value with the accept button, Enter, or Space.

<a id="实现状态"></a>

## Implementation status

Controls are implemented in milestones tracked by [#27](https://github.com/wangdiandao/gpui-winui/issues/27). A control appears in the facade only after its port is complete.
