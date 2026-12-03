# Pure theme

English | [中文](theme.zh.md)

`gpui-winui-theme` provides `WinUiTheme` and pure-value Fluent Design System primitives with zero GPUI dependencies. Applications select `ThemeMode` (`Light`, `Dark`, or `HighContrast`), accent color, backdrop material preference, font fallback overrides, density (`Standard` or `Compact`), layout direction, and UI sound policy. The rendering layer (`gpui-winui-foundation`) computes responsive breakpoints from available logical width and applies active text scaling and reduced-motion preferences.

<a id="色彩体系与强调色"></a>

## Color system and accent ramp

WinUI 3 organizes colors by **semantic purpose and interaction state** rather than raw palette indices, keeping Light and Dark surfaces soft and layered while reserving pure saturation for accent and status signals.

| Role family | Semantic roles | Usage |
| --- | --- | --- |
| Text fills | `TextFillPrimary`, `TextFillSecondary`, `TextFillTertiary`, `TextFillDisabled` | Primary copy, secondary metadata, placeholder/caption ink, and disabled labels. |
| Accent text fills | `AccentTextFillPrimary`, `AccentTextFillSecondary`, `AccentTextFillTertiary`, `AccentTextFillDisabled` | Hyperlinks, emphasized titles, and active text links (uses `AccentDark1`/`AccentDark2` in Light and `AccentLight2`/`AccentLight3` in Dark for contrast). |
| Text on accent | `TextOnAccentFillPrimary`, `TextOnAccentFillSecondary`, `TextOnAccentFillDisabled`, `TextOnAccentFillSelectedText` | Labels and icons placed on Accent buttons, selected checkboxes, and active indicators. |
| Control fills | `ControlFillDefault`, `ControlFillSecondary`, `ControlFillTertiary`, `ControlFillInputActive`, `ControlFillDisabled`, `ControlFillTransparent` | Rest, PointerOver, Pressed, focused input, and disabled fills for standard controls (`Button`, `TextBox`, `ComboBox`). |
| Control on image fills | `ControlOnImageFillDefault`, `ControlOnImageFillSecondary`, `ControlOnImageFillTertiary`, `ControlOnImageFillDisabled` | Interactive controls overlaid on photographs or rich media backgrounds. |
| Subtle fills | `SubtleFillTransparent`, `SubtleFillSecondary`, `SubtleFillTertiary`, `SubtleFillDisabled` | Borderless/subtle controls (`NavigationView` items, `ListView` items, `AppBarButton`, `MenuFlyout` items). |
| Control Alt fills | `ControlAltFillTransparent`, `ControlAltFillSecondary`, `ControlAltFillTertiary`, `ControlAltFillQuarternary`, `ControlAltFillDisabled` | Unchecked/off surfaces of `CheckBox`, `RadioButton`, and `ToggleSwitch`. |
| Control Strong fills | `ControlStrongFillDefault`, `ControlStrongFillDisabled` | High-contrast chrome elements such as `ScrollBar` thumbs and slider/toggle rest outlines. |
| Accent fills | `AccentFillDefault`, `AccentFillSecondary`, `AccentFillTertiary`, `AccentFillDisabled`, `AccentFillSelectedTextBackground` | Accent buttons, checked `CheckBox`/`ToggleSwitch`, active `Slider` track, and active `NavigationView` indicator pill. |
| Background, material & layer fills | `SolidBackgroundFillBase`, `SolidBackgroundFillBaseAlt`, `SolidBackgroundFillSecondary`, `SolidBackgroundFillTertiary`, `SolidBackgroundFillQuarternary`, `SolidBackgroundFillQuinary`, `SolidBackgroundFillSenary`, `LayerFillDefault`, `LayerFillAlt`, `LayerOnAcrylicFillDefault`, `LayerOnMicaBaseAltFillDefault`, `LayerOnMicaBaseAltFillSecondary`, `LayerOnMicaBaseAltFillTertiary`, `LayerOnMicaBaseAltFillTransparent`, `CardBackgroundFillDefault`, `CardBackgroundFillDefaultSolid`, `CardBackgroundFillSecondary`, `AcrylicBackgroundFillBase`, `AcrylicBackgroundFillDefault`, `AcrylicBackgroundFillBaseFallback`, `AcrylicBackgroundFillDefaultFallback`, `AcrylicInAppFillBase`, `AcrylicInAppFillDefault`, `AcrylicInAppFillBaseFallback`, `AcrylicInAppFillDefaultFallback`, `MicaBackgroundFillBase`, `MicaBackgroundFillBaseAlt`, `SmokeFillDefault` | Window base canvas, Mica and Desktop/In-App Acrylic tints and fallbacks, nested content layers, translucent and solid cards, and modal dialog smoke scrim. |
| Strokes & focus | `ControlStrokeDefault`, `ControlStrokeSecondary`, `ControlStrokeOnAccentDefault`, `ControlStrokeOnAccentSecondary`, `ControlStrokeForStrongFillWhenOnImage`, `ControlStrongStrokeDefault`, `SurfaceStrokeDefault`, `SurfaceStrokeFlyout`, `CardStrokeDefault`, `CardStrokeDefaultSolid`, `DividerStrokeDefault`, `FocusStrokeOuter`, `FocusStrokeInner` | Control outlines, image-overlaid strokes, elevation gradients, translucent and solid card/flyout borders, hairline dividers, and double-stroke keyboard focus rings. |
| System status | `SystemFillSuccess`, `SystemFillCaution`, `SystemFillCritical`, `SystemFillAttention`, `SystemFillNeutral`, `SystemFillSolidNeutral`, plus `*Background` pairs | `InfoBar`, `InfoBadge`, validation states, and paused/error progress indicators. |

### Accent color ramp (`AccentPalette`)

Windows derives a 7-step accent ramp from a single seed (`Accent`, defaulting to Windows 11 baseline blue `#0078D4`):

- Lighter steps: `AccentLight1`, `AccentLight2`, `AccentLight3`
- Base step: `Accent`
- Darker steps: `AccentDark1`, `AccentDark2`, `AccentDark3`

Light mode maps primary interactive accent fills to `AccentDark1` (rest), `AccentDark1` at 90% (pointer over), and `AccentDark1` at 80% (pressed), while Dark mode maps them to `AccentLight2` (rest), `AccentLight2` at 90% (pointer over), and `AccentLight2` at 80% (pressed) to satisfy WCAG AA contrast against `TextOnAccentFillPrimary`. Enabling `system-accent` derives these 7 steps dynamically from any seed or from the Windows OS accent setting.

### High Contrast mode

When `ThemeMode::HighContrast` is active (or synced from Windows High Contrast themes such as Aquatic, Desert, Dusk, and Night Sky), semantic roles resolve deterministically to opaque `SystemColor` pairs (`Window`, `WindowText`, `Highlight`, `HighlightText`, `ButtonFace`, `ButtonText`, `GrayText`, `Hotlight`), disabling translucent overlays and restoring explicit borders on subtle controls and cards.

<a id="材质与分层"></a>

## Materials and layering

WinUI 3 distinguishes **base materials** (long-lived app windows) from **transient materials** (light-dismiss overlays) and **blocking scrims**:

| Material | Intended surface | Active Windows behavior | Inactive / Reduced transparency / High Contrast / Non-Windows fallback |
| --- | --- | --- | --- |
| `Mica` | Primary application window backdrop (`TitleBar`, `NavigationView` pane). | Native Windows 11 Mica wallpaper-tinted opaque backdrop via DWM when supported (`MicaBackgroundFillBase`). | `SolidBackgroundFillBase` (Light `#F3F3F3` / Dark `#202020`; High Contrast `SystemColorWindow`). |
| `MicaAlt` | Tabbed windows (`TabView` in `TitleBar`) requiring stronger hierarchy between title bar and content. | Native Windows 11 Mica Alt backdrop via DWM when supported (`MicaBackgroundFillBaseAlt`). | `SolidBackgroundFillBaseAlt` (Light `#DADADA` / Dark `#0A0A0A`; High Contrast `SystemColorWindow`). |
| `Acrylic` (`AcrylicKind::Desktop` / `AcrylicKind::InApp`) | Transient overlays (`Flyout`, `MenuFlyout`, `ComboBox` dropdown, `AutoSuggestBox` list, `TeachingTip`, `ToolTip`) and translucent panes (`SplitView`, `NavigationView` overlay). | Distinguishes **Desktop Acrylic** (`AcrylicBackgroundFillDefault` / `AcrylicBackgroundFillBase`) from **In-App Acrylic** (`AcrylicInAppFillDefault` / `AcrylicInAppFillBase`) with luminosity/tint blend and `SurfaceStrokeFlyout` border. | `AcrylicBackgroundFillDefaultFallback` / `AcrylicBackgroundFillBaseFallback` or `AcrylicInAppFillDefaultFallback` / `AcrylicInAppFillBaseFallback` opaque surface with `SurfaceStrokeFlyout`. |
| `Smoke` | Modal backdrop behind `ContentDialog`. | Translucent dark scrim (`SmokeFillDefault`, `#4D000000`) consistent across Light and Dark modes. | Retained in Light/Dark; solid high-contrast dimming border in High Contrast. |

Layers stack over the base backdrop using `LayerFillDefault`, `LayerOnMicaBaseAltFill*`, `LayerOnAcrylicFillDefault`, or `CardBackgroundFillDefault` / `CardBackgroundFillDefaultSolid` + 1 epx `CardStrokeDefault` / `CardStrokeDefaultSolid` to establish content grouping without heavy drop shadows.

<a id="排版体系"></a>

## Typography

GPUI WinUI implements the official **Windows Type Ramp** in effective pixels (`epx`):

| `TypeRole` | WinUI XAML style | Size / Line height (`epx`) | Weight | Primary use |
| --- | --- | --- | --- | --- |
| `Caption` | `CaptionTextBlockStyle` | `12 / 16` | Regular (400) | Metadata, hints, badges, timestamps |
| `Body` | `BodyTextBlockStyle` | `14 / 20` | Regular (400) | Default control labels and body copy |
| `BodyStrong` | `BodyStrongTextBlockStyle` | `14 / 20` | SemiBold (600) | Emphasized labels, table headers, card titles |
| `BodyLarge` | `BodyLargeTextBlockStyle` | `18 / 24` | Regular (400) | Intro paragraphs and large readable copy |
| `BodyLargeStrong` | `BodyLargeStrongTextBlockStyle` | `18 / 24` | SemiBold (600) | Emphasized lead text |
| `Subtitle` | `SubtitleTextBlockStyle` | `20 / 28` | SemiBold (600) | Section headers and `ContentDialog` titles |
| `Title` | `TitleTextBlockStyle` | `28 / 36` | SemiBold (600) | Page headers (`NavigationView` page titles) |
| `TitleLarge` | `TitleLargeTextBlockStyle` | `40 / 52` | SemiBold (600) | Hero section headers |
| `Display` | `DisplayTextBlockStyle` | `68 / 92` | SemiBold (600) | Expressive hero numbers or splash headings |

- **Font fallback stack:** Prefers `Segoe UI Variable` (leveraging optical sizing on Windows 11), falling back to `Segoe UI`, `Microsoft YaHei UI`, `SF Pro Text`, `PingFang SC`, `Noto Sans`, and `Noto Sans CJK SC`. Monospace roles prefer `Cascadia Mono`, `Consolas`, `SF Mono`, and `Noto Sans Mono`. Font lists use shared `Arc<str>` / `Arc<[Arc<str>]>` so theme clones do not allocate.
- **Text scaling:** `Typography::with_text_scale` defaults to `1.0`, clamps to `1.0..=2.0`, treats `NaN` as `1.0`, and scales font size and line height proportionally.

<a id="几何与圆角"></a>

## Geometry and corner radius

WinUI 3 aligns control metrics to a **4 epx spatial grid** and uses two primary corner radius tokens:

| Token | Default value | Applies to |
| --- | --- | --- |
| `CornerRadiusRole::None` | `0 epx` | Full-bleed panes, sharp edges, divider lines |
| `CornerRadiusRole::Control` (`ControlCornerRadius`) | `4 epx` | In-page controls (`Button`, `TextBox`, `ComboBox`, `CheckBox`, `NavigationView` item, `ListView` item, `SettingsCard`, `Expander`) |
| `CornerRadiusRole::Overlay` (`OverlayCornerRadius`) | `8 epx` | Floating/overlay containers and top-level cards (`Flyout`, `MenuFlyout`, `ContentDialog`, `TeachingTip`, `Card`, `TabView` tab top corners) |
| `CornerRadiusRole::Pill` | Half of shorter side | `ToggleSwitch` track/thumb, `Slider` thumb, `InfoBadge`, `PersonPicture`, `NavigationView` selection pill |

`CornerShape` stores corners in logical order (`top_start`, `top_end`, `bottom_end`, `bottom_start`), mirrors automatically in RTL, scales adjacent radii proportionally if their sum exceeds an edge length, and exposes `CornerShape::nested(inset)` to compute concentric inner radii (`max(0, outer - inset)`). `LogicalEdges` stores non-negative `start`, `end`, `top`, and `bottom` insets resolved by text direction. `Spacing` provides typed 4 epx grid tokens (`XS` `4` through `XXXL` `32`), `Spacing::grid(units)`, and `Spacing::snap(value)`.

<a id="高程与阴影"></a>

## Elevation and shadows

WinUI 3 combines **directional 1 epx elevation borders** with **discrete Z-depth shadows**:

### Directional elevation borders

Instead of flat uniform borders, resting interactive controls use vertical gradient strokes (`ElevationBorderSpec`) that simulate top-down light:

- **`ControlElevationBorder`**: Light mode places subtle `ControlStrokeSecondary` along the bottom edge (`ControlStrokeDefault` elsewhere); Dark mode places a subtle top highlight (`ControlStrokeSecondary`) fading into `ControlStrokeDefault`.
- **`AccentControlElevationBorder`**: Emphasizes the bottom edge (`ControlStrokeOnAccentSecondary`) over `ControlStrokeOnAccentDefault` for Accent buttons.
- **`TextControlElevationBorder`**: Applies a stronger bottom underline (`ControlStrongStrokeDefault` at rest; 2 epx `AccentFillDefault` when focused) so editable `TextBox` / `PasswordBox` / `NumberBox` / `AutoSuggestBox` fields are immediately distinguishable from buttons.
- Pressing or disabling a control flattens the directional highlight into a uniform hairline stroke.

### Elevation tiers

| `ElevationLevel` | WinUI depth value | Stroke | Typical surfaces |
| --- | --- | --- | --- |
| `Layer` | `1` | `1 epx` | Base content layers, pressed controls |
| `Control` | `2` | `1 epx` | Resting/hovered buttons, inputs, checkboxes |
| `Card` | `8` | `1 epx` | Elevated cards, `SettingsCard`, `Expander` |
| `Tooltip` | `16` | `1 epx` | `ToolTip` |
| `Flyout` | `32` | `1 epx` | `Flyout`, `MenuFlyout`, `ComboBox` dropdown, `TeachingTip`, `CommandBarFlyout` |
| `Dialog` | `128` | `1 epx` | `ContentDialog`, elevated modal windows |

Shadows render in GPUI as calibrated two-layer (key + ambient) shadow projections tuned separately for Light and Dark modes (stronger opacity in Dark mode to remain legible over dark surfaces).

<a id="动效体系"></a>

## Motion

WinUI 3 motion is responsive, direct, and subtle:

| Token | WinUI XAML resource | Value | Typical use |
| --- | --- | --- | --- |
| `MotionDuration::Faster` | `ControlFasterAnimationDuration` | `83 ms` | Press/release color & border state shifts, focus transitions |
| `MotionDuration::Fast` | `ControlFastAnimationDuration` | `167 ms` | `ToggleSwitch` thumb travel, `CheckBox`/`RadioButton` mark, `ToolTip`/`Flyout` entrance, `NavigationView` indicator slide |
| `MotionDuration::Normal` | `ControlNormalAnimationDuration` | `250 ms` | `Expander` reveal, `NavigationView` pane open/close, `ContentDialog` scale/fade, page transitions |
| `MotionDuration::Slow` | `ControlSlowAnimationDuration` | `367 ms` | Connected animations and longer point-to-point motion |
| `MotionDuration::Slower` | `ThemeTransitionSlowDuration` | `500 ms` | Expressive hero or full-view emphasis transitions |

| `EasingCurve` | Cubic Bézier | Role |
| --- | --- | --- |
| `FastOutSlowIn` (`DECELERATE`) | `cubic-bezier(0.0, 0.0, 0.0, 1.0)` | Entering overlays, expanding panels, page entrances |
| `SlowOutFastIn` (`ACCELERATE`) | `cubic-bezier(1.0, 0.0, 1.0, 1.0)` | Exiting flyouts, dismissing dialogs, collapsing content |
| `PointToPoint` | `cubic-bezier(0.55, 0.55, 0.0, 1.0)` | Existing elements relocating smoothly (selection pills, repositioned items) |
| `Gravity` | `cubic-bezier(0.5, 0.0, 1.0, 1.0)` | Gravity-driven connected animation departure curves |
| `Linear` | `cubic-bezier(0.0, 0.0, 1.0, 1.0)` | Opacity fades and continuous progress loops |

Page navigation models WinUI's four semantic transition kinds (`DrillIn`, `Entrance`, `Slide`, `Suppress`), while `ThemeTransitionKind` models the five XAML theme transitions (`Entrance`, `Content`, `Popup`, `Reposition`, `AddDelete`). `SpringSpec` defines pure-value damped spring parameters (`stiffness`, `damping`, `mass`) with `SNAPPY`, `DEFAULT`, and `GENTLE` presets for physics-based micro-interactions. When `ReduceMotionPreference` is active, all state, theme, and page animations resolve immediately to their target values.

<a id="布局与密度"></a>

## Layout and density

### Responsive breakpoints

Window width classes follow the official Windows responsive layout breakpoints (measured in logical `epx`):

| `WindowWidthClass` | Width range (`epx`) | Typical `NavigationView` adaptive mode |
| --- | --- | --- |
| `Small` | `≤ 640` | `LeftMinimal` (pane hidden behind hamburger toggle, opens as overlay) |
| `Medium` | `641..=1007` | `LeftCompact` (icon-only 48 epx rail, expands as overlay) |
| `Large` | `≥ 1008` | `Left` (expanded 320 epx inline pane) |

### Density (`Standard` vs. `Compact`)

WinUI 3 provides two official sizing modes:

- **`Density::Standard`** (default): Windows 11 balanced touch-and-mouse sizing (32 epx standard `Button`/`TextBox`/`ComboBox` height, 64 epx min width, 40 epx `NavigationView`/`ListView` row height, 32 epx `TreeView` row height, 36 epx menu item height, 48 epx expander header height, 20 epx checkbox/radio/slider thumb, 40×20 epx toggle track, 8 epx item spacing).
- **`Density::Compact`**: Modeled on WinUI's `DensityStyles/Compact.xaml` for information-dense mouse/keyboard desktop tools (24 epx input/button/tree-item height, 48 epx min width, 32 epx list/nav row height, 28 epx menu item height, 36 epx expander header height, 16 epx checkbox/radio/slider thumb, 36×18 epx toggle track, 4 epx item spacing, tighter vertical padding while keeping 14 epx `Body` readability and keyboard focus clarity).

`Density` can be configured globally on `WinUiTheme` or overridden per subtree via `ThemeScope::density`.

<a id="声音策略"></a>

## Sound policy

WinUI 3 defines `ElementSoundPlayer` (`ElementSoundPlayerState`: `Off`, `Auto`, `On`; `ElementSpatialAudioMode`: `Off`, `Auto`, `On`; `ElementSoundKind`: `Focus`, `Invoke`, `Show`, `Hide`, `MovePrevious`, `MoveNext`, `GoBack`) for optional audio feedback and 10-foot/Xbox spatial audio.

In `gpui-winui-theme`, `SoundSettings` models these pure-value settings on `WinUiTheme::sound` with normalized `volume` (`0.0..=1.0`, default `1.0`). **Cross-platform desktop adaptation:** Following WinUI 3's Windows PC guidance—where UI sounds are silent by default on mouse/keyboard desktops and spatial audio is intended for 10-foot living-room experiences—`SoundSettings::default()` sets `state` to `ElementSoundPlayerState::Off` and `spatial_audio_mode` to `ElementSpatialAudioMode::Off`. Both `Off` and `Auto` resolve silently on desktop unless an application explicitly opts into `ElementSoundPlayerState::On` and wires an audio sink in the rendering/application layer.

<a id="token-数据"></a>

## Token data

`tokens/winui.json` is designed as the single numeric source of truth for WinUI 3 colors, typography, radii, elevation strokes, shadows, and timing constants, mapped directly to upstream `microsoft-ui-xaml` XAML resource keys. See [Token taxonomy and index](token-index.md) for the schema, layer rules, and Rust naming conventions.
