# Architecture and dependencies

English | [中文](architecture.zh.md)

GPUI WinUI provides WinUI 3 tokens, themes, Fluent materials, visual states, elevation borders, layout policies, and control composition. GPUI Base provides reusable headless behavior, focus management, text editing, scrolling, range math, and overlay infrastructure. See [Design sources](design-sources.md#gpui-and-base) for the upstream pairing.

<a id="crate-依赖方向"></a>

## Crate dependency direction

Arrows point from caller to dependency. The workspace is strictly layered so pure theme data compiles without GPUI, rendering primitives stay centralized in `foundation`, and applications can compile minimal feature slices through the facade.

| Crate | Dependencies and responsibilities |
| --- | --- |
| `gpui-winui-theme` | Pure Rust. Owns WinUI 3 tokens, Light/Dark/High Contrast semantic color schemes, accent ramp derivation, material fallback policies, the Windows type ramp, corner radius and elevation specs, Fluent motion parameters, layout breakpoints, `Standard`/`Compact` density metrics, and default copy (`WinUiStrings`). Exposes pure value types only. |
| `gpui-winui-foundation` | → `theme`, `gpui-base`, and GPUI from the same pinned source. Provides `WinUiRoot`, `ThemeScope`, canonical WinUI→Base theme projection (`project_base_theme` / `current_base_theme`), directional elevation border painting, Fluent double-stroke focus visuals, elevation shadow projection, material backdrop/surface helpers (Mica/Acrylic/Smoke + solid fallback), motion adapters, pointer/capture guards, and `test-support` harnesses. |
| `gpui-winui-components` | → `foundation` and `theme` as needed. Owns core WinUI 3 display primitives and feature-grouped control families (`display`, `actions`, `selection`, `inputs`, `surfaces`, `feedback`, `overlays`, `navigation`; `default = ["full"]`). |
| `gpui-winui-extras` | → `components` (enabling only the core groups each family requires), `foundation`, and `theme`. Hosts optional desktop families (`collections`, `menus-toolbars`, `settings`, `date-time`, `color-picker`, `rich-text`, `window-chrome`) and declares extra dependencies (such as `jiff`) strictly behind their family features. |
| `gpui-winui-icons` | Optional companion crate for the full Fluent UI System Icons catalog (Regular and Filled SVG outlines) with desktop embedding and lazy/custom loading support. Applications pass generated SVG data to `Icon::svg_data`. |
| `gpui-winui` | → public implementation crates. Acts as the single downstream facade, keeping `gpui-winui-components` optional via explicit `dep:` feature forwarding so slim builds (such as `window-chrome` or `theme` alone) compile without pulling unused controls or icon assets. |
| `gpui-winui-gallery` | → `gpui-winui` facade. Interactive showcase application and reusable `gpui_winui_story` library modeled after WinUI 3 Gallery, excluded from default workspace members. |
| `xtask` | Independent of GPUI. Validates Markdown links and bilingual pairs, generates Rust token tables and `docs/theme/token-index.md` from `tokens/winui.json`, and enforces crate dependency and public re-export boundaries. |

Lower-level `display` and `surfaces` primitives may be reused by `inputs`, `overlays`, and `navigation`. For example, `AutoSuggestBox` and `ComboBox` compose `TextBox` editing contracts with virtualized `Flyout` lists; `NavigationView` integrates `AutoSuggestBox`, `ScrollBar`, and `ToolTip` slots; `CommandBar` composes `AppBarButton` and `MenuFlyout`. Implementation crates share internal interfaces without circular dependencies, while `gpui-winui` remains the sole recommended downstream entry point.

<a id="状态与主题"></a>

## State and theme

### Ownership boundaries

- **Applications** own domain values, selection keys, command outcomes, and stable element identifiers.
- **`gpui-base`** owns interaction state machines, focus handles and focus traps, IME-aware text editing (`InputState` / `TextareaState`), slider range arithmetic (`SliderState`), calendar/date draft state (`CalendarState` / `TimeFieldState`), tree expansion (`TreeState`), virtualized scrolling (`VirtualListScrollHandle`), and overlay placement/scrim layers (`Root`, `Popover`, `Dialog`).
- **GPUI WinUI** owns `WinUiTheme`, `WinUiStrings`, Fluent visual states (Rest, PointerOver, Pressed, Disabled, Selected, Focused), directional elevation borders, material surface rendering, indicator animations (such as `NavigationView` pill sliding and `ToggleSwitch` knob physics), and composite control wiring.
- **Controlled contracts** request mutations through a uniform callback path (`on_click`, `on_change`, `on_select`, `on_open_change`, `on_close_requested`), documenting callback ordering and synchronous reentrancy boundaries per control.

### Theme, materials, and localization scope

- `WinUiTheme` is the single theme source, capturing `ThemeMode` (`Light`, `Dark`, `HighContrast`), the active `AccentPalette` (7-step Windows accent ramp), `MaterialBackdrop` preference (`Mica`, `MicaAlt`, `Acrylic`, `Solid`), `Typography`, `Geometry`, `Motion`, `LayoutPolicy`, `Density` (`Standard` or `Compact`), and `Direction` (`Ltr` or `Rtl`).
- `WinUiStrings` is a pure-value table of built-in control labels and accessibility strings (clear button, password reveal toggle, back button, navigation pane toggle, dialog default close, InfoBar dismiss, window caption buttons, pagination/picker labels). It is stored as an app `Global` (`set_winui_strings` / `winui_strings`) and can be overridden per subtree via `ThemeScope::strings` without pulling third-party i18n macros. Explicit per-component label setters always take precedence.
- `project_base_theme` / `current_base_theme` provide one canonical WinUI→Base projection covering colors, typography, radii, shadows, scrollbar styles, and resize handles. Application-level theme updates project into `gpui_base::Theme::global`, while window-level (`set_window_winui_theme`) and subtree-level (`ThemeScope`) overrides resolve locally during layout and propagate into deferred overlays (`Flyout`, `MenuFlyout`, `ContentDialog`, `TeachingTip`, `ToolTip`) and bound actions without mutating the Base global.
- **High Contrast precedence.** When `ThemeMode::HighContrast` is active, translucent fills, Mica/Acrylic blur, and subtle elevation borders switch deterministically to opaque `SystemColor*` roles (Window, WindowText, Highlight, HighlightText, ButtonFace, ButtonText, GrayText, Hotlight) with explicit 1–2 epx high-contrast borders so focus and disabled boundaries remain unmistakable.
- **Token data pipeline.** A single managed file (`tokens/winui.json`) serves as the sole numeric source for WinUI 3 colors, typography, radii, elevation strokes, and timing constants. `xtask` generates Rust tables and the bilingual token index, which are checked into the repository for normal builds.

<a id="依赖规则"></a>

## Dependency policy

Pin `gpui-base`, `gpui-pre`, and `gpui-pre-platform` as specified in [Design sources](design-sources.md#gpui-and-base). Any new dependency requires documenting purpose, feature flags, license compatibility, and replacement boundary.

| Dependency | Purpose and constraints | Encapsulation boundary |
| --- | --- | --- |
| `gpui-base =0.12.0` / `gpui-pre =0.3.15` / `gpui-pre-platform =0.3.15` | Pin crates.io sources and preserve upstream platform feature pairing (`font-kit`, `x11`, `wayland`, `runtime_shaders`). `test-support` is dev/test-only. Apache-2.0. | Wrapped in `foundation`; single resolved GPUI core and platform identity enforced by `xtask`. |
| `jiff` (`default-features = false`) | Checked civil calendar and time arithmetic (`jiff::civil::{Date, Time, Weekday}`) for `date-time` controls without pulling `chrono`. MIT / Unlicense. | Enabled only by `date-time` in `extras`; application formatters control locale display. |
| `windows` (Windows target only) | Win32 pointer-capture inspection, Windows accent color (`UISettings` / DWM), high-contrast / transparency preference queries, and Mica/Acrylic backdrop configuration where not exposed directly by GPUI. MIT / Apache-2.0. | Strictly private inside `foundation` and `window-chrome` under `#[cfg(target_os = "windows")]`. |
| `fluentui-system-icons` assets | Bundled MIT-licensed SVG glyphs for built-in control icons and optional full catalog (`gpui-winui-icons`). Never bundle proprietary Windows fonts. | Tracked by pinned revision and SHA-256 manifest; applications can replace any icon via `Icon::svg_data` or `Icon::custom`. |

Lightweight value types (`CheckboxState`, `MotionStatus`, `ReduceMotionPreference`, `CubicBezier`, `TooltipPlacement`, `LogicalEdges`) are owned by GPUI WinUI crates with internal `gpui-base` adapters so downstream callers do not couple to upstream value identities. Public third-party re-exports are restricted to an explicit allowlist:

| Intentional public boundary | Planned location | Rationale |
| --- | --- | --- |
| `gpui_base::input::{InputState, TextareaState, InputEvent, MaskPattern}` | `components::inputs` (`TextBoxState`, `MultiLineTextBoxState`, `TextBoxEvent`, `TextMaskPattern`) | Base-owned text editing entities, IME integration, and structured masks. |
| `gpui_base::slider::{SliderState, SliderEvent, SliderValue}` and `gpui_base::ValueMapping` | `components::selection` / `foundation::range` | Base-owned slider range state, step snapping, and UIA `RangeValue` bridge. |
| `gpui_base::calendar::{CalendarState, CalendarEvent, Matcher}` | `extras::date_time` | Base-owned calendar navigation, blackout matchers, and selection transitions. |
| `gpui_base::time_field::{TimeFieldState, TimeFieldEvent}` | `extras::date_time` | Base-owned segmented time editing state. |
| `gpui_base::color_picker::{ColorPickerState, ColorPickerEvent}` | `extras::color_picker` | Base-owned HSLA/color spectrum interaction state. |
| `gpui_base::tree::{TreeState, TreeEvent, TreeItem}` | `extras::collections` | Base-owned hierarchical expansion and roving focus state. |
| `gpui_base::ScrollbarHandle` and `VirtualListScrollHandle` | `components::surfaces` / `extras::collections` | Scroll handles implemented by GPUI and Base containers. |
| `gpui_base::Root` and `gpui_base::Theme` | `foundation::WinUiRoot::open_window`, `foundation::current_base_theme`, `foundation::project_base_theme` | Base window overlay root and local Base theme projection. |
| `gpui_base::TestSupportExt` and `gpui_base::test_support::{ElementSnapshot, TextSnapshot}` | `foundation::test` (`test-support` feature) | Opt-in headless UI test observation trait and immutable accessibility snapshots. |
| `jiff::civil::{Date, Time, Weekday}` | `extras::date_time` (`date-time` feature) | Checked civil calendar and time values. |

Platform crates (`windows`, `raw-window-handle`) remain strictly private inside their owning crates.

<a id="桌面适配边界"></a>

## Desktop adapter boundaries

| Mechanism | Adapter and boundary |
| --- | --- |
| Activation, pointer capture & focus visuals | `gpui-base` manages button activation, focus handles, and tab order; composition owns roving focus (`RadioButtons`, `NavigationView`, `MenuBar`, `CommandBar`, `TabView`, `ListView`, `TreeView`). `foundation` renders WinUI 3's signature **two-layer keyboard focus visual** (2 epx outer `FocusStrokeColorOuter` + 1 epx inner `FocusStrokeColorInner`) only on keyboard focus-visible, never on mouse click. During drags on Windows, `foundation` guards Win32 capture loss alongside `Escape` and disabled cancellation. |
| Text, IME & accessibility | `gpui-base` owns editing, clipboard, redaction for masked `PasswordBox` (`text_for_range` IME safety), `validate`/`pattern` filtering, and UIA range/value patterns. `AutoSuggestBox` and editable `ComboBox` keep a narrow IME-aware keyboard adapter over Base `Input` + `Popup` so Enter/Arrow keys never commit prematurely during IME composition. Single-line text shares one shaped line for measurement and painting. |
| Elevation borders, shadows & Fluent materials | WinUI 3 controls rely on **directional 1 epx gradient elevation borders** (`ControlElevationBorderBrush`, `AccentControlElevationBorderBrush`, `TextControlElevationBorderBrush` with bottom accent/highlight edge) plus ambient + key shadows at discrete elevation tiers (`2`, `8`, `16`, `32`, `128`). `foundation` implements a reusable elevation-border painter and multi-layer shadow projection in GPUI. For **Mica / Mica Alt / Acrylic**, `foundation` integrates with native Windows DWM backdrop APIs when supported by the window/GPUI surface and automatically falls back to WinUI's official tinted solid fallback tokens (`SolidBackgroundFillColor*` / `AcrylicBackgroundFillColorDefaultFallback`) when the window is inactive, system transparency is disabled, High Contrast is active, or the app runs on macOS/Linux. |
| Motion & idle-frame discipline | `foundation` maps WinUI 3 timing tokens (`83 ms`, `167 ms`, `250 ms`) and easing curves (`FastOutSlowIn`, `SlowOutFastIn`, `Linear`) onto `gpui-base::motion` keyed retargetable transitions and continuous clocks (for indeterminate `ProgressBar` / `ProgressRing`). Mid-flight interruptions smoothly retarget without jumping; reduced motion (`ReduceMotionPreference` synced with Windows animation settings) settles immediately; off-screen, clipped, or inactive controls pause without requesting idle frames. |
| Overlays, light-dismiss & Smoke scrim | `gpui-base` `Popover`, `Popup`, and `Dialog` own placement, clipping, focus trapping, and modality. Composition adds WinUI 3 light-dismiss rules, `SmokeFillColorDefault` modal dimming for `ContentDialog`, Acrylic/elevated card chrome for `Flyout` / `MenuFlyout` / `TeachingTip`, focus restoration on close, and deferred exit animations carrying the active `ThemeScope`. |
| System theme, accent & density sync | On Windows, `foundation` reads OS light/dark appearance, High Contrast state, reduced-motion preference, transparency preference, and the user's Windows accent color, deriving the 7-step accent ramp (`Light3`..`Dark3`) and updating the active theme without clobbering window-local overrides. On macOS/Linux, OS light/dark and reduced-motion sync work through GPUI/`gpui-base`, while the accent color defaults to Windows 11's baseline blue (`#0078D4`) unless overridden by the application. |
| WinUI 3 `TitleBar` & window chrome | The optional `window-chrome` family implements the WinUI 3 `TitleBar` (back button, app icon, title, subtitle, centered or inline custom content such as search, and caption controls) aligned with Mica/Mica Alt backdrops. On Windows, GPUI and DWM own native non-client hit testing, window drag/resize, and Snap Layouts; on macOS, traffic-light insets are reserved automatically; on Linux, CSD/SSD control routing adapts to the host compositor. |

### Iconography pipeline

Built-in control icons (chevrons, checkmarks, back arrows, reveal eye, close, InfoBar glyphs, caption glyphs) render embedded MIT-licensed **Fluent UI System Icons** SVGs via GPUI so every platform looks crisp without relying on proprietary Windows fonts. `Icon::new(IconName::...)` inherits its parent slot's size and foreground color, supports `.filled(true)` for the Filled variant, `.mirror_in_rtl(true)` for directional glyphs, and stays decorative unless `.label(id, name)` is set. Applications on Windows may optionally render glyph codepoints via `FontIcon` (e.g., referencing `Segoe Fluent Icons` installed on the OS) or supply arbitrary vectors via `PathIcon` / `Icon::svg_data`.
