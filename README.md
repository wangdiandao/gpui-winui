# GPUI WinUI

English | [中文](README.zh.md)

Build native Rust desktop applications with WinUI 3 (Fluent Design System) components for GPUI. The library models Windows 11 color roles, materials, typography, geometry, elevation, and motion on top of GPUI Kit's `gpui-base`, which provides reusable input, focus, accessibility, scrolling, and window services.

> Design source: [WinUI 3 & Windows App SDK](https://learn.microsoft.com/en-us/windows/apps/winui/winui3/) and [Windows App Design Guidelines](https://learn.microsoft.com/en-us/windows/apps/design/).

## Design overview

GPUI WinUI separates pure design tokens, GPUI/`gpui-base` rendering adapters, core WinUI 3 controls, and optional desktop component families:

- **Theme and materials.** Semantic Light, Dark, and High Contrast color palettes, system accent ramps (`AccentLight1`–`AccentLight3`, `Accent`, `AccentDark1`–`AccentDark3`), Mica / Mica Alt / Acrylic / Smoke material surfaces with solid cross-platform fallbacks, the Windows type ramp (`Segoe UI Variable` with CJK and cross-platform fallbacks), `ControlCornerRadius` / `OverlayCornerRadius` geometry, directional elevation borders and shadows, Fluent timing/easing motion, and `Standard` / `Compact` density.
- **Controlled, accessible architecture.** Applications own domain values and stable identifiers; `gpui-base` owns input editing, focus traversal, scrolling, range math, and overlay infrastructure; GPUI WinUI owns WinUI 3 presentation, Fluent state styling, materials, and composite control behavior.
- **Native Windows 11 alignment with cross-platform support.** Windows 11 x64 (MSVC, DirectX, UI Automation, Narrator, system accent, Mica/Acrylic backdrop, Snap Layouts) is the primary design target, while macOS and Linux receive consistent GPUI rendering and platform-appropriate window chrome fallbacks.

## Component families and features

The public facade crate `gpui-winui` exposes core WinUI 3 controls by default (`full`) and groups specialized families behind opt-in Cargo features:

- **Basic input & selection (`actions`, `selection`).** `Button` (Standard, Accent, Subtle), `HyperlinkButton`, `RepeatButton`, `ToggleButton`, `DropDownButton`, `SplitButton`, `ToggleSplitButton`, `CheckBox`, `RadioButton`, `RadioButtons`, `ToggleSwitch`, `Slider`, `RatingControl`, and `ComboBox`.
- **Text & numeric inputs (`inputs`).** `TextBlock`, `TextBox`, `PasswordBox`, `AutoSuggestBox`, and `NumberBox`.
- **Surfaces, status & feedback (`display`, `surfaces`, `feedback`).** `Icon` (`FontIcon` / `SymbolIcon` / `PathIcon`), `PersonPicture`, `InfoBadge`, `InfoBar`, `ProgressBar`, `ProgressRing`, `ToolTip`, `Surface` / `Card` / `Border`, `Divider`, `Expander`, `SplitView`, and `ScrollBar`.
- **Dialogs, flyouts & navigation (`overlays`, `navigation`).** `ContentDialog`, `Flyout`, `MenuFlyout`, `TeachingTip`, `NavigationView`, `BreadcrumbBar`, `TabView`, and `SelectorBar` / `Pivot`.

Optional component and theme families designed for on-demand activation:

| Feature | Scope |
| --- | --- |
| `collections` | `ListView`, `GridView`, `TreeView`, `DataGrid`, `FlipView`, `PipsPager`, `SwipeControl`, and `RefreshContainer` |
| `menus-toolbars` | `MenuBar`, `CommandBar`, `CommandBarFlyout`, `AppBarButton`, `AppBarToggleButton`, and `AppBarSeparator` |
| `settings` | Windows 11 `SettingsCard` and `SettingsExpander` patterns |
| `date-time` | `CalendarView`, `CalendarDatePicker`, `DatePicker`, and `TimePicker` |
| `color-picker` | WinUI 3 `ColorPicker` spectrum, sliders, and channel editors |
| `rich-text` | Selectable `RichTextBlock` and structured Markdown/HTML rich-text views |
| `window-chrome` | WinUI 3 `TitleBar` with Mica/Mica Alt integration, caption controls, and cross-platform window chrome adaptation |
| `system-accent` | Dynamic Windows accent color ramp derivation and OS theme/accent synchronization |
| `serde` | Serialization for `WinUiTheme` and token overrides |

See the [component specification](docs/component.md) for control anatomy, variants, states, keyboard contracts, and `gpui-base` mappings.

## Usage model

Applications initialize `WinUiRoot` and register component key bindings via `gpui_winui::init`, then open windows through `WinUiRoot::open_window`:

```rust
use gpui_winui::{Button, ButtonStyle};

let save = Button::new("save", "Save")
    .style(ButtonStyle::Accent)
    .on_click(|_, _| println!("Save requested"));
```

See the [integration design](docs/integration.md) for initialization, `ThemeScope`, `WinUiStrings`, Fluent iconography, slim feature slices, and headless UI testing.

## Project documentation

- [Documentation index](docs/index.md)
- [Design sources](docs/design-sources.md)
- [Architecture and dependencies](docs/architecture.md)
- [Pure theme](docs/theme/theme.md)
- [Token taxonomy and index](docs/theme/token-index.md)
- [Component specification](docs/component.md)
- [Downstream integration](docs/integration.md)
- [Development conventions](docs/development.md)
- [Contributing](CONTRIBUTING.md)

## License

Original project code and documentation are licensed under [Apache-2.0](LICENSE). See [Third-party notices](THIRD_PARTY_NOTICES.md) for referenced specifications, upstream libraries, and iconography notices.
