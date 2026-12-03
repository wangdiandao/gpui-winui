# Components

English | [中文](component.zh.md)

This document specifies the WinUI 3 component catalog, visual variants, state contracts, keyboard and accessibility behavior, `gpui-base` backing primitives, and Cargo feature grouping for `gpui-winui`. All control semantics follow the [pinned WinUI 3 specification](design-sources.md#winui-3-specification).

<a id="通用控件契约"></a>

## Shared control contracts

Every interactive control in GPUI WinUI adheres to a common behavioral baseline:

- **Controlled ownership:** Domain state (`checked`, `selected`, `value`, `open`, `active_key`) belongs to the caller and is requested back via typed callbacks (`on_click`, `on_change`, `on_select`, `on_open_change`, `on_close_requested`).
- **Fluent visual states:** Controls map `gpui-base` interaction states to `Rest`, `PointerOver`, `Pressed`, `Disabled`, `Selected`, and `KeyboardFocused`, suppressing hover/press styling when disabled.
- **Keyboard focus visuals:** Keyboard focus draws WinUI 3's two-layer focus stroke (`FocusStrokeOuter` + `FocusStrokeInner`) outside the control bounds (`ControlCornerRadius` + 2 epx); mouse activation never leaves a focus ring.
- **Density and RTL:** Sizing responds automatically to `Density::Standard` and `Density::Compact` from the active `WinUiTheme` / `ThemeScope`, and horizontal slots, chevrons, and keyboard arrow traversal mirror automatically in RTL windows.
- **Focus & state observation:** Interactive controls support `.track_focus(&focus)` for caller-owned `FocusHandle`s and `.interaction_source(&source)` for passive state observation.

<a id="基础输入与选择"></a>

## Basic input and selection

Core feature groups: `actions` and `selection`.

| Component | Variants, anatomy, and behavior | `gpui-base` primitive | WinUI 3 reference |
| --- | --- | --- | --- |
| `Button`, `HyperlinkButton` | `Standard` (with `ControlElevationBorder`), `Accent` (`AccentFillDefault` + `AccentControlElevationBorder`), and `Subtle` (transparent rest, `SubtleFillSecondary` hover). Supports leading/trailing icons, custom `.content(element)`, controlled `.loading(bool)` busy state preserving resting width, and `HyperlinkButton` accent-text link presentation. | `gpui_base::Button`, `gpui_base::Link` | [Buttons](https://learn.microsoft.com/en-us/windows/apps/design/controls/buttons) · [Hyperlinks](https://learn.microsoft.com/en-us/windows/apps/design/controls/hyperlinks) |
| `RepeatButton` | Fires `on_click` on press and repeats after `delay` (default 250 ms) at `interval` (default 50 ms) while held via pointer or Space/Enter; cancels cleanly on release, leave, capture loss, or `Escape`. | `gpui_base::Button` | [Buttons](https://learn.microsoft.com/en-us/windows/apps/design/controls/buttons) |
| `ToggleButton` | Controlled `checked` boolean toggle switching between Standard rest and Accent checked fills. | `gpui_base::Toggle` | [Buttons](https://learn.microsoft.com/en-us/windows/apps/design/controls/buttons) |
| `DropDownButton` | Standard/Accent/Subtle button paired with a trailing chevron that anchors a `MenuFlyout` or `Flyout`. | `gpui_base::Button` + `Popover` | [Drop-down button](https://learn.microsoft.com/en-us/windows/apps/design/controls/buttons#create-a-drop-down-button) |
| `SplitButton`, `ToggleSplitButton` | Primary action segment + 1 epx vertical divider + secondary flyout chevron segment inside a shared `ControlCornerRadius` shell; each segment exposes independent activation and accessible naming. | `gpui_base::Button` / `Toggle` + `Popover` | [SplitButton](https://learn.microsoft.com/en-us/windows/apps/design/controls/buttons#create-a-split-button) |
| `CheckBox` | 2-state (`Unchecked` / `Checked`) and 3-state (`Indeterminate`) checkbox (`20 × 20 epx` indicator, 4 epx radius), optional label slot, and `AccentFillDefault` checked box with animated checkmark/dash. | `gpui_base::Checkbox` | [Check box](https://learn.microsoft.com/en-us/windows/apps/design/controls/checkbox) |
| `RadioButton`, `RadioButtons` | Circular `20 × 20 epx` indicator with animated inner dot; `RadioButtons` provides optional header, multi-column wrapping layout, single roving Tab stop (`Up`/`Down`/`Left`/`Right`/`Home`/`End`), and disabled-item skipping. | `gpui_base::Radio`, `RadioGroup` | [Radio button](https://learn.microsoft.com/en-us/windows/apps/design/controls/radio-button) |
| `ToggleSwitch` | Pill track (`40 × 20 epx`) with scaling inner thumb (`12 epx` rest → `14 epx` hover → elongated on press), optional header, and localized On/Off content label (`WinUiStrings`). | `gpui_base::Switch` | [Toggle switch](https://learn.microsoft.com/en-us/windows/apps/design/controls/toggles) |
| `Slider` | Horizontal or vertical continuous/stepped slider with `4 epx` rounded track, `AccentFillDefault` active fill, `20 × 20 epx` circular thumb with expanding inner accent dot, optional header, tick marks (`TopLeft`/`BottomRight`/`Outside`/`Inline`), and live value `ToolTip`. Supports `Home`/`End`/`PageUp`/`PageDown` and `Escape` drag cancellation. | `gpui_base::slider::SliderState` | [Slider](https://learn.microsoft.com/en-us/windows/apps/design/controls/slider) |
| `RatingControl` | 1–N star rating control supporting clearable integer/half/fractional values, placeholder rating display, caption slot, hover preview, and Left/Right keyboard stepping. | Custom + `gpui_base::FocusableExt` | [Rating control](https://learn.microsoft.com/en-us/windows/apps/design/controls/rating) |
| `ComboBox` | Non-editable selection box and editable variant with optional header, placeholder, Acrylic dropdown `Flyout`, selected item accent pill, type-ahead/IME-safe filtering, and focus restoration on close. | `gpui_base::Select` / `Input` + `Popup` | [ComboBox](https://learn.microsoft.com/en-us/windows/apps/design/controls/combo-box) |

<a id="文本与数值输入"></a>

## Text and numeric inputs

Core feature group: `inputs`.

| Component | Variants, anatomy, and behavior | `gpui-base` primitive | WinUI 3 reference |
| --- | --- | --- | --- |
| `TextBlock` | Non-editable themed text supporting all 9 Windows `TypeRole` shorthands (`caption` through `display`), color role override, wrapping, truncation (`CharacterEllipsis` / `WordEllipsis`), `max_lines`, and optional selection mode. | GPUI text + `gpui_base::SelectableText` | [TextBlock](https://learn.microsoft.com/en-us/windows/apps/design/controls/text-block) |
| `TextBox` | Single-line and multiline (`accepts_return`) text input with `TextControlElevationBorder` (1 epx bottom accent line strengthening to 2 epx `AccentFillDefault` on focus), optional header, placeholder, description/validation text, inline clear (`×`) button when focused and non-empty, leading/trailing slots, and IME/clipboard integration. | `gpui_base::input::{InputState, TextareaState}` | [TextBox](https://learn.microsoft.com/en-us/windows/apps/design/controls/text-box) |
| `PasswordBox` | Masked text input using `gpui-base` fixed-bullet redaction (IME-safe `text_for_range`), supporting `PasswordRevealMode` (`Peek` hold-to-reveal button, `Hidden`, `Visible`), optional header, and placeholder. | `gpui_base::input::InputState` | [PasswordBox](https://learn.microsoft.com/en-us/windows/apps/design/controls/password-box) |
| `AutoSuggestBox` | Text input with optional query icon button and virtualized dropdown suggestion list (`VirtualList`), IME composition veto for Enter/Arrow keys, `TextChanged` / `SuggestionChosen` / `QuerySubmitted` callbacks, and stable suggestion IDs. | `gpui_base::input::InputState` + `Popup` + `VirtualList` | [AutoSuggestBox](https://learn.microsoft.com/en-us/windows/apps/design/controls/auto-suggest-box) |
| `NumberBox` | Numeric input with `SpinButtonPlacementMode` (`Hidden`, `Inline`, `Compact`), `small_change` / `large_change`, min/max clamping, wrap behavior, mouse-wheel and Up/Down/PageUp/PageDown stepping, and caller-supplied number formatting/parsing. | `gpui_base::NumberInput` | [NumberBox](https://learn.microsoft.com/en-us/windows/apps/design/controls/number-box) |

<a id="布局面板"></a>

## Layout panels

Core feature group: `layout`.

| Component | Variants, anatomy, and behavior | `gpui-base` primitive | WinUI 3 reference |
| --- | --- | --- | --- |
| `StackPanel` | Linear vertical or horizontal container with `spacing` (default `0`, aligned to the 4 epx grid), RTL-aware horizontal flow and `LogicalEdges` padding, plus optional background, border brush/thickness, and corner radius. | GPUI flex + `gpui_base::StyledExt` | [StackPanel](https://learn.microsoft.com/en-us/windows/apps/design/layout/layout-panels#stackpanel) |
| `Grid` | 2D track layout supporting `RowDefinition` / `ColumnDefinition` with `GridLength` (`Auto`, `Px`, `Star`), min/max track constraints, `row_spacing` / `column_spacing`, `GridItem` (`row`, `column`, `row_span`, `column_span`), and RTL column mirroring. | Custom GPUI `Element` | [Grid](https://learn.microsoft.com/en-us/windows/apps/design/layout/layout-panels#grid) |
| `WrapPanel`, `UniformGrid` | `WrapPanel` flows items horizontally or vertically and wraps to new lines/columns with `horizontal_spacing`, `vertical_spacing`, and optional uniform `item_width` / `item_height`; `UniformGrid` arranges items into equal-sized `rows × columns` cells with optional `first_column` offset and spacing. | GPUI flex / custom `Grid` | [Layout panels](https://learn.microsoft.com/en-us/windows/apps/design/layout/layout-panels) |
| `Canvas` | Absolute coordinate positioning container (`CanvasItem` with `left`, `top`, and `z_index` stacking order) with optional RTL horizontal coordinate mirroring (`rtl_aware`). | GPUI absolute layout | [Canvas](https://learn.microsoft.com/en-us/windows/apps/design/layout/layout-panels#canvas) |
| `TwoPaneView` | Adaptive dual-pane layout switching between `SinglePane`, `Wide` (`LeftRight`/`RightLeft`/`SinglePane`), and `Tall` (`TopBottom`/`BottomTop`/`SinglePane`) using `min_wide_mode_width` / `min_tall_mode_height` (default `641 epx`), `pane_priority`, and `GridLength` pane sizing. | Custom GPUI `Element` | [TwoPaneView](https://learn.microsoft.com/en-us/windows/apps/design/controls/two-pane-view) |
| `GridSplitter` | Interactive Fluent draggable splitter (`Vertical` / `Horizontal`) with hover/drag grip pill (`ControlStrongFillDefault` → `AccentFillDefault`), pointer drag + `Escape` cancel, keyboard arrow / `Shift`+arrow resizing, double-click reset, `FocusVisual`, and `Role::Splitter` accessibility. | Custom GPUI element + `DragCapture` | [Layout panels](https://learn.microsoft.com/en-us/windows/apps/design/layout/layout-panels) |
| `RelativePanel` | Constraint-based layout supporting panel-edge alignment (`align_*_with_panel`) and sibling positioning/alignment (`right_of`, `left_of`, `above`, `below`, `align_*_with`), solved via a topological two-pass layout with RTL mirroring. | Custom GPUI `Element` | [RelativePanel](https://learn.microsoft.com/en-us/windows/apps/design/layout/layout-panels#relativepanel) |
| `VariableSizedWrapGrid` | Tile-packing grid supporting `item_width`, `item_height`, `maximum_rows_or_columns`, `Orientation`, spacing, and per-item `row_span` / `column_span` occupancy packing. | Custom GPUI `Element` | [VariableSizedWrapGrid](https://learn.microsoft.com/en-us/windows/apps/design/layout/layout-panels) |
| `Viewbox` | Scaling container supporting WinUI 3 `Stretch` (`None`, `Fill`, `Uniform`, `UniformToFill`) and `StretchDirection` (`UpOnly`, `DownOnly`, `Both`). **GPUI boundary:** GPUI does not expose arbitrary 2D subtree transform matrices; `Viewbox` computes WinUI 3's exact scaled box dimensions and lays out/clips its child to that target rect (ideal for responsive layouts, icons, and vector paths) rather than applying GPU matrix scaling to fixed-pixel fonts or borders. | Custom GPUI `Element` | [Viewbox](https://learn.microsoft.com/en-us/windows/windows-app-sdk/api/winrt/microsoft.ui.xaml.controls.viewbox) |

<a id="表面状态与反馈"></a>

## Surfaces, status, and feedback

Core feature groups: `display`, `surfaces`, and `feedback`.

| Component | Variants, anatomy, and behavior | `gpui-base` primitive | WinUI 3 reference |
| --- | --- | --- | --- |
| `Icon`, `FontIcon`, `SymbolIcon`, `BitmapIcon`, `PathIcon` | `Icon::new(IconName::...)` renders bundled 20×20 Fluent SVGs (Regular/Filled, slot color/size inheritance, automatic RTL mirroring for directional glyphs, and custom `Icon::svg_data`); `FontIcon` renders OS glyph codepoints (e.g., `Segoe Fluent Icons` on Windows) with RTL mirroring via `SegoeGlyph::mirrored_rtl` and mirrored SVG fallback; `SymbolIcon` maps WinUI 3 `Symbol` names to cross-platform Fluent SVGs or optional `use_system_font(true)`; `BitmapIcon` renders `ImageSource` bitmaps with `show_as_monochrome` (default `true`, mapped to GPUI `StyledImage::grayscale` due to GPUI's `PolychromeSprite` shader boundary); `PathIcon` paints custom GPUI paths. | GPUI SVG / text / image / path | [Icons](https://learn.microsoft.com/en-us/windows/apps/design/style/icons) |
| `PersonPicture` | Circular user/contact avatar (`24`–`96 epx`) with image + `ObjectFit::Cover`, automatic initials fallback, default person silhouette, optional status/count `InfoBadge`, and `Role::Image` accessible labeling. | `gpui_base::Avatar` | [PersonPicture](https://learn.microsoft.com/en-us/windows/apps/design/controls/person-picture) |
| `InfoBadge` | Anchored or standalone notification indicator in `Dot`, `Icon`, or `Value(i32)` forms across `Attention`, `Informational`, `Success`, `Caution`, and `Critical` semantic styles. | Pure GPUI element | [InfoBadge](https://learn.microsoft.com/en-us/windows/apps/design/controls/info-badge) |
| `InfoBar` | Inline or floating status banner with `InfoBarSeverity` (`Informational`, `Success`, `Warning`, `Error`), severity glyph, title, message, optional action button/link slot, closable button (`on_close`), and `Role::Status` / `Role::Alert` live semantics. | `gpui_base::Button` (dismiss/action) | [InfoBar](https://learn.microsoft.com/en-us/windows/apps/design/controls/infobar) |
| `ProgressBar`, `ProgressRing` | Determinate (`0.0..=1.0`), indeterminate animated loop, `Paused` (caution color), and `Error` (critical color) states. Indeterminate animations honor reduced motion and pause automatically when off-screen or inactive. | `gpui_base::Progress` | [Progress controls](https://learn.microsoft.com/en-us/windows/apps/design/controls/progress-controls) |
| `ToolTip` | Elevated (`ElevationLevel::Tooltip`, 16) surface with `ControlCornerRadius` (4 epx), `SurfaceStrokeFlyout`, hover and keyboard-focus display delays, logical placement, and text or rich content. | `gpui_base::Tooltip` | [ToolTip](https://learn.microsoft.com/en-us/windows/apps/design/controls/tooltips) |
| `Surface`, `Card`, `Border`, `Divider` | `Surface` / `Card` layers (`LayerFillDefault`, `CardBackgroundFillDefault`, `CardStrokeDefault`, `OverlayCornerRadius` / `ControlCornerRadius`, optional clickable/selectable interaction); `Border` structural frame; horizontal/vertical `Divider` (`DividerStrokeDefault`, 1 epx). | `gpui_base::StyledExt` | [Layering](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/layering) |
| `Expander` | Collapsible header card + expandable content body (`ExpandDirection::Down` / `Up`), animated chevron rotation and smooth 250 ms reveal, accessible `expanded` state. | `gpui_base::Collapsible` | [Expander](https://learn.microsoft.com/en-us/windows/apps/design/controls/expander) |
| `SplitView` | Two-pane container (`Pane` + `Content`) supporting `Inline`, `Overlay`, `CompactInline`, and `CompactOverlay` display modes and logical `Start`/`End` pane placement. | `gpui_base::StyledExt` + overlay backdrop | [SplitView](https://learn.microsoft.com/en-us/windows/apps/design/controls/split-view) |
| `ScrollBar`, `ScrollViewer` | WinUI 3 auto-hiding panning indicator (`2 epx` thin bar) that smoothly expands on pointer hover into a `12 epx` interactive track with rounded thumb and optional step buttons. | `gpui_base::Scrollbar` | [ScrollViewer](https://learn.microsoft.com/en-us/windows/apps/design/controls/scroll-controls) |
| `ScrollView` | Modern WinUI 3 scrolling and zooming viewport supporting `ZoomMode` (`Disabled`/`Enabled`), `min_zoom_factor`/`max_zoom_factor`/`zoom_factor` (`on_zoom_changed`), `ScrollingContentOrientation` (`Vertical`/`Horizontal`/`Both`/`None`), independent `ScrollingScrollBarVisibility` (`Auto`/`Visible`/`Hidden`), `ScrollSnapPoint` snapping, and `Ctrl+Wheel`/`Ctrl++`/`Ctrl+-`/`Ctrl+0` zoom controls. **GPUI boundary:** GPUI does not expose arbitrary 2D subtree transform matrices; `ScrollView` enforces WinUI 3 zoom clamping/gestures and delivers the resolved `zoom_factor` to responsive `.content_builder(...)` / text scaling rather than raster-scaling fixed-pixel subtrees. | `gpui_base::Scrollbar` + GPUI `ScrollHandle` | [ScrollView](https://learn.microsoft.com/en-us/windows/apps/design/controls/scroll-controls) |
| `AnnotatedScrollBar` | WinUI 3 section-labeled vertical scrollbar rail (`AnnotatedScrollBarLabel` with `content` and `scroll_offset`), interactive hover/drag `DetailLabel` callout pill, click/drag jump with `on_scroll_requested(offset)`, keyboard navigation with `FocusVisual`, RTL edge mirroring, and `Role::ScrollBar` semantics. | Custom GPUI element + `ScrollHandle` | [AnnotatedScrollBar](https://learn.microsoft.com/en-us/windows/apps/design/controls/annotated-scrollbar) |

<a id="媒体与动效"></a>

## Media and animations

Core feature group: `media`.

| Component | Variants, anatomy, and behavior | `gpui-base` primitive | WinUI 3 reference |
| --- | --- | --- | --- |
| `Image` | WinUI 3 image display supporting `ImageStretch` (`None`, `Fill`, `Uniform`, `UniformToFill`), `CornerRadiusRole` or custom corner radius, controlled loading placeholder and failed-load fallback states, `alt_text` (`Role::Image`), and optional `on_image_opened` / `on_image_failed` hooks. | GPUI `img` | [Image](https://learn.microsoft.com/en-us/windows/apps/design/controls/images-imagebrushes) |
| `AnimatedIcon` | State-driven Fluent animated icon (`AnimatedIconState`: `Normal`, `PointerOver`, `Pressed`, `Fallback`) with procedural GPUI vector/path keyframe sources (`AnimatedIconSource`: `ChevronDownSmall`, `GlobalNavigationButton`, `Back`, `Search`, `Settings`, `CheckMark`, plus custom trait/closure), RTL mirroring, and immediate reduced-motion settlement (`theme.motion.reduced_motion`). | GPUI `canvas` + `PathBuilder` + `animate_with_status` | [AnimatedIcon](https://learn.microsoft.com/en-us/windows/apps/design/controls/animated-icon) |
| `ParallaxView` | Depth-parallax container linked to a GPUI `ScrollHandle` (`vertical_shift`, `horizontal_shift`, `vertical_source_start_offset`/`end_offset`, `horizontal_source_start_offset`/`end_offset`, `is_horizontal_shift_clamped`, `is_vertical_shift_clamped`), computing smooth offset translation from scroll position and disabling shift completely when `theme.motion.reduced_motion` is `true`. | GPUI `ScrollHandle` + clipped wrapper | [ParallaxView](https://learn.microsoft.com/en-us/windows/apps/design/motion/parallax) |
| `AnimatedVisualPlayer` | Procedural vector animation host (`AnimatedVisualSource` trait with `duration` and `render_frame(progress)`), supporting `play(from, to, looped)`, `pause`, `resume`, `stop`, `set_progress`, `playback_rate`, `auto_play`, visibility-gated frame ticking, and resting fallback frame rendering when `theme.motion.reduced_motion` is enabled. | GPUI `canvas` + `is_bounds_visible` | [AnimatedVisualPlayer](https://learn.microsoft.com/en-us/windows/windows-app-sdk/api/winrt/microsoft.ui.xaml.controls.animatedvisualplayer) |

<a id="后端绑定与排除的控件边界"></a>

### Backend-bound and excluded WinUI 3 controls

The following WinUI 3 controls depend on external platform decoders, tile engines, cross-frame text reflow, or embedded browser engines outside pure-GPUI scope:

- **`MediaPlayerElement` (backend-bound / out of scope):** GPUI does not include a native audio/video decode pipeline or hardware video frame texture surface. Applications bring their own playback backend and frame renderer, and can pair it with the optional UI-only `MediaTransportControls` chrome in `gpui-winui-extras`.
- **`MapControl` (backend-bound / out of scope):** GPUI does not provide a slippy-map tile fetcher or geospatial vector renderer. Applications embed external map renderers inside a GPUI container or canvas surface.
- **`RichTextBlockOverflow` (out of scope):** GPUI lays out text within each element independently and does not expose cross-element linked text overflow columns.
- **`WebView2` (explicitly excluded):** Embedding an OS WebView2 / Chromium host is outside the scope of `gpui-winui`.

<a id="对话框与浮出控件"></a>

## Dialogs and flyouts

Core feature group: `overlays`.

| Component | Variants, anatomy, and behavior | `gpui-base` primitive | WinUI 3 reference |
| --- | --- | --- | --- |
| `ContentDialog` | Modal dialog centered over a `SmokeFillDefault` scrim (`ElevationLevel::Dialog`, 128; `OverlayCornerRadius`, 8 epx) with title (`Subtitle`), scrollable body, and up to three footer buttons (`Primary`, `Secondary`, `Close`) with configurable `ContentDialogButton` default highlight (`Accent` style), focus trap, `Enter`/`Escape` routing, and focus restoration. | `gpui_base::Dialog` / `AlertDialog` + `FocusTrapElement` | [ContentDialog](https://learn.microsoft.com/en-us/windows/apps/design/controls/dialogs-and-flyouts/dialogs) |
| `Flyout` | Light-dismiss Acrylic/elevated (`ElevationLevel::Flyout`, 32; `OverlayCornerRadius`, 8 epx) transient container anchored to a target with smart viewport flipping, `Escape` dismissal, and `ThemeScope` inheritance. | `gpui_base::Popover` | [Flyout](https://learn.microsoft.com/en-us/windows/apps/design/controls/dialogs-and-flyouts/flyouts) |
| `MenuFlyout` | Contextual/command menu supporting `MenuFlyoutItem`, `ToggleMenuFlyoutItem`, `RadioMenuFlyoutItem`, `MenuFlyoutSubItem` (cascading submenus), `MenuFlyoutSeparator`, leading icons, trailing keyboard accelerator labels (e.g. `Ctrl+S`), and Up/Down/Left/Right/Home/End roving navigation. | `gpui_base::Popover` + `Popup` | [Menus and context menus](https://learn.microsoft.com/en-us/windows/apps/design/controls/menus) |
| `TeachingTip` | Targeted (anchored with directional beak/tail) or non-targeted callout surface supporting hero content slot, icon, title, subtitle, action/close buttons, and `is_light_dismiss_enabled` toggle. | `gpui_base::Popover` / `Popup` | [TeachingTip](https://learn.microsoft.com/en-us/windows/apps/design/controls/dialogs-and-flyouts/teaching-tip) |

<a id="导航控件"></a>

## Navigation

Core feature group: `navigation`.

| Component | Variants, anatomy, and behavior | `gpui-base` primitive | WinUI 3 reference |
| --- | --- | --- | --- |
| `NavigationView` | Adaptive application shell supporting `Auto`, `Left`, `LeftCompact`, `LeftMinimal`, and `Top` pane display modes (`641` / `1008 epx` breakpoints). Includes optional back button, pane toggle, `AutoSuggestBox` slot, hierarchical expandable `NavigationViewItem`s, `NavigationViewItemHeader`, `NavigationViewItemSeparator`, footer items (e.g., Settings), `InfoBadge` attachment, `ToolTip`s in compact mode, and WinUI 3's animated vertical/horizontal accent selection pill (`3 × 16 epx` / `16 × 3 epx`). | `gpui_base::FocusTrapElement`, `Popover`, `Tooltip`, `Scrollbar` | [NavigationView](https://learn.microsoft.com/en-us/windows/apps/design/controls/navigationview) |
| `BreadcrumbBar` | Horizontal path trail separated by logical chevrons; when constrained, collapses leading items into an ellipsis (`...`) `MenuFlyout` while keeping the current node visible. | `gpui_base::Button` + `Popover` | [BreadcrumbBar](https://learn.microsoft.com/en-us/windows/apps/design/controls/breadcrumbbar) |
| `TabView` | Document tab strip designed to merge cleanly with `MicaAlt` `TitleBar` chrome. Supports `TabWidthMode` (`Equal`, `SizeToContent`, `Compact`), icon/title/close button per tab, add (`+`) button, overflow scroll buttons, header/footer slots, and `Ctrl+Tab` / `Ctrl+W` keyboard shortcuts. | `gpui_base::Tabs` | [TabView](https://learn.microsoft.com/en-us/windows/apps/design/controls/tab-view) |
| `SelectorBar`, `Pivot` | Lightweight horizontal segmented view switcher with animated bottom accent pill (`SelectorBar`) and tabbed section switching (`Pivot`) with Left/Right/Home/End roving focus. | `gpui_base::Tabs` | [SelectorBar](https://learn.microsoft.com/en-us/windows/apps/design/controls/selectorbar) |

<a id="可选组件族"></a>

## Optional component families

Optional families live in `gpui-winui-extras` and are activated individually on `gpui-winui`:

| Feature | Components | Design summary and `gpui-base` backing |
| --- | --- | --- |
| `collections` | `ListView`, `GridView`, `ListBox`, `ItemsRepeater`, `ItemsView`, `TreeView`, `DataGrid`, `FlipView`, `PipsPager`, `SwipeControl`, `RefreshContainer`, `RefreshVisualizer`, `SemanticZoom` | `ListView` and `GridView` provide virtualized (`gpui_base::VirtualList`) single/multiple/extended selection with WinUI's accent selection pill, check-box multi-select overlay, and 2D keyboard roving focus on `GridView`. `ListBox` provides the classic bordered inline selection list (`Single`/`Multiple`/`Extended`). `ItemsRepeater` offers selection-free layout-agnostic virtualized presentation (`StackLayout`, `UniformGridLayout`, `LinedFlowLayout`), and `ItemsView` combines those layouts with `ItemsViewSelectionMode`, roving focus, selection pill/checkbox, and invoke/selection callbacks. `TreeView` virtualizes flattened `gpui_base::Tree` nodes with chevron disclosure, hierarchical tri-state checkbox propagation, and roving focus. `DataGrid` pairs `gpui_base::Table` + `VirtualList` with sortable headers, resizable column widths, multi-select, and custom cell renderers. `FlipView` + `PipsPager` and `SwipeControl` add smooth reduced-motion-aware transitions; `RefreshContainer` integrates `RefreshVisualizer`'s circular pull-progress ring; `SemanticZoom` switches between `ZoomedInView` and `ZoomedOutView` with scale/opacity transitions and `Ctrl+-`/`Ctrl++` shortcuts. |
| `menus-toolbars` | `MenuBar`, `CommandBar`, `CommandBarFlyout`, `AppBarButton`, `AppBarToggleButton`, `AppBarSeparator`, `AppBarElementContainer`, `XamlUICommand`, `StandardUICommand` | `MenuBar` renders a horizontal top-level menu bar with hover-switching `MenuFlyout` cascades. `CommandBar` renders primary commands (`DefaultLabelPosition`: `Bottom`, `Right`, `Collapsed`), supports `AppBarElementContainer` custom controls, expands labels/secondary commands via `is_open`, and dynamically overflows constrained primary commands into a `...` `MenuFlyout`. `XamlUICommand` and `StandardUICommand` provide reusable localized (`WinUiStrings`) command definitions bindable to `AppBarButton` and `CommandBar`. `CommandBarFlyout` combines a compact horizontal command strip with an expandable vertical menu. |
| `settings` | `SettingsCard`, `SettingsExpander` | Windows 11 Settings layout primitives (`CardBackgroundFillDefault` + `CardStrokeDefault`, `ControlCornerRadius`, 16 epx padding): icon slot, header (`Body`), description (`Caption` in `TextFillSecondary`), trailing interactive content slot, clickable card variant with chevron, and expandable nested settings items with animated chevron rotation, `Collapsible::reveal` smooth height transition (respecting reduced motion), and `items_header` / `items_footer` slots. |
| `date-time` | `CalendarView`, `CalendarDatePicker`, `DatePicker`, `TimePicker` | Backed by `gpui_base::Calendar`, `gpui_base::TimeField`, `WinUiStrings`, and `jiff::civil::{Date, Time, Weekday}`. `CalendarView` supports Month/Year/Decade zoom views, blackout dates, single/multiple selection, and RTL-aware keyboard grid navigation (`Left`/`Right`/`Up`/`Down`/`Home`/`End`/`PageUp`/`PageDown`/`Enter`/`Space`); `CalendarDatePicker` anchors it in a flyout; `DatePicker` and `TimePicker` provide keyboard-accessible WinUI 3 column-selector flyouts supporting 12h/24h clocks and minute increments. |
| `color-picker` | `ColorPicker` | Backed by `gpui_base::ColorPicker`. Provides continuous smooth 2D HSV color spectrum (`ColorSpectrumShape::Box` or `ColorSpectrumShape::Ring`), hue/value/alpha sliders, optional hex/RGB/HSV numeric inputs with collapsible `is_more_button_visible` toggle, and live color preview swatch. |
| `rich-text` | `RichTextBlock`, `RichEditBox`, `MarkdownView` | `RichTextBlock` and `MarkdownView` are backed by `gpui_base::SelectableText` and `gpui_base::TextView`, styled with the Windows type ramp, `AccentTextFillPrimary` links, and WinUI code/table/callout surfaces. `RichEditBox` pairs a custom attributed-span `RichEditDocument` (`RichEditBoxState`, multi-step undo/redo, bold/italic/underline/strikethrough, foreground/highlight colors, font size, paragraph alignment, plain-text/Markdown export) with `TextControlElevationBorder`, optional docked or `CommandBarFlyout`-style formatting toolbar, and keyboard shortcuts (`Ctrl+B/I/U/Z/Y/A`). |
| `media-controls` (`extras/media`) | `MediaTransportControls` | UI-only, backend-agnostic WinUI 3 media playback chrome (Play/Pause, Stop, SkipBackward/SkipForward, Previous/Next track, Seek `Slider` with elapsed/remaining time, Volume mute + slider, PlaybackRate menu, Repeat, FullScreen toggle, and `is_compact` single-row mode) using built-in Fluent media icons and `WinUiStrings`. |
| `window-chrome` | `TitleBar`, `CaptionButtons` | WinUI 3 custom title bar (`48 epx` tall when hosting search/tabs, `32 epx` compact) with back button, navigation pane toggle button (`is_pane_toggle_button_visible`), `left_header`/`right_header` slots, app icon, title (`Caption`), subtitle, custom content slot, seamless `TabView` chrome integration mode, and platform caption buttons. Integrates with `Mica`/`MicaAlt` backdrops, native Windows Snap Layouts, macOS traffic-light insets, and Linux CSD/SSD routing. |
