# Token taxonomy and index

English | [中文](token-index.zh.md)

This document defines the WinUI 3 token layering model, mapping conventions between upstream `microsoft-ui-xaml` XAML resource keys and Rust types/constants, and validation rules for the planned single numeric source (`tokens/winui.json`).

<a id="三层-token-结构"></a>

## Three-layer token structure

WinUI 3 theme resources map cleanly onto three unidirectional token layers:

| Layer | Prefix in `tokens/winui.json` | Allowed targets | Responsibilities |
| --- | --- | --- | --- |
| `Reference` | `winui.ref.*` | Literal values only | Raw RGBA palette anchors, Windows 11 neutral ramp values, baseline accent seed (`#0078D4`), font family stacks, raw durations, and cubic Bézier control points. |
| `ThemeResource` | `winui.sys.*` | `Reference` or same-layer alias | Mode-aware semantic tokens (`Light`, `Dark`, `HighContrast`) matching `Common_themeresources_any.xaml`: fill colors, text fills, strokes, elevation borders, materials, type ramp styles, corner radii, elevation shadows, motion curves, and breakpoints. |
| `Control` | `winui.ctrl.*` | `ThemeResource` or `Reference` | Per-control structural tokens (`Button`, `TextBox`, `CheckBox`, `ToggleSwitch`, `Slider`, `NavigationView`, `TabView`, `ContentDialog`, `InfoBar`, etc.) and `Compact` density overrides (`Compact.xaml`). |

`ThemeResource` color entries retain `ColorRole` references when consumed by `Control` tokens so runtime overrides (such as dynamic Windows accent changes or `ThemeScope` local themes) propagate automatically without rebuilding static tables.

<a id="xaml-资源键与-rust-命名映射"></a>

## XAML resource key to Rust mapping

| Domain | Upstream WinUI XAML key example | Planned Rust symbol | Notes |
| --- | --- | --- | --- |
| Text fill color | `TextFillColorPrimaryBrush` | `ColorRole::TextFillPrimary` | Drops redundant `Color`/`Brush` suffixes in enum variants while preserving exact upstream key in token metadata. |
| Control fill color | `ControlFillColorDefaultBrush` | `ColorRole::ControlFillDefault` | Maps `Default` (Rest), `Secondary` (PointerOver), `Tertiary` (Pressed), `Disabled`, `InputActive`. |
| Accent fill color | `AccentFillColorDefaultBrush` | `ColorRole::AccentFillDefault` | Resolves dynamically from active `AccentPalette` + `ThemeMode`. |
| Subtle fill color | `SubtleFillColorSecondaryBrush` | `ColorRole::SubtleFillSecondary` | Used by `NavigationViewItem`, `ListViewItem`, `MenuFlyoutItem`, `AppBarButton`. |
| Stroke & focus | `FocusStrokeColorOuterBrush` | `ColorRole::FocusStrokeOuter` | Paired with `ColorRole::FocusStrokeInner` for WinUI two-layer keyboard focus visuals. |
| Elevation border | `ControlElevationBorderBrush` | `ElevationBorderRole::Control` | Encodes directional top/bottom stop roles per `ThemeMode`. |
| System status | `SystemFillColorCriticalBackgroundBrush` | `ColorRole::SystemFillCriticalBackground` | Paired with `ColorRole::SystemFillCritical` for `InfoBar` and `InfoBadge`. |
| High Contrast | `SystemColorHighlightColor` | `HighContrastRole::Highlight` | Resolved when `ThemeMode::HighContrast` is active. |
| Typography | `BodyStrongTextBlockStyle` | `TypeRole::BodyStrong` | Composite token holding size, line height, weight, and optical ramp category. |
| Corner radius | `ControlCornerRadius` / `OverlayCornerRadius` | `CornerRadiusRole::Control` / `CornerRadiusRole::Overlay` | `4.0 epx` and `8.0 epx` defaults, mirrored logically in RTL. |
| Elevation tier | ThemeShadow (`2`, `8`, `16`, `32`, `128`) | `ElevationLevel::{Layer, Control, Card, Tooltip, Flyout, Dialog}` | Maps to calibrated Light/Dark GPUI two-layer shadow specs. |
| Motion timing | `ControlFastAnimationDuration` | `MotionDuration::Fast` | `83 ms` (`Faster`), `167 ms` (`Fast`), `250 ms` (`Normal`). |
| Compact density | `ControlContentThemeFontSize` / `TextControlThemeMinHeight` (`Compact.xaml`) | `DensityMetrics::{STANDARD, COMPACT}` | Selected by `WinUiTheme::density` or `ThemeScope::density`. |

<a id="生成与校验规则"></a>

## Generation and validation rules

When `tokens/winui.json` and the `xtask` token generator are introduced, generation must enforce:

1. **Traceability:** Every token entry records its exact upstream XAML resource key (e.g., `Common_themeresources_any.xaml` or `Compact.xaml`) or explicitly marks itself as a documented GPUI desktop convention.
2. **Structural integrity:** Reject duplicate token names, Rust identifier collisions, invalid units or out-of-range values (such as negative radii, non-finite floats, or alpha outside `0..=255`), backward layer references (`Reference` → `ThemeResource` or `ThemeResource` → `Control`), missing alias targets, and alias cycles.
3. **Complete mode coverage:** Every `ThemeResource` color token must provide `light`, `dark`, and `high_contrast` definitions (either direct values or semantic role references).
4. **Deterministic checked-in output:** `xtask` writes Rust constant tables inside `gpui-winui-theme` and updates both `docs/theme/token-index.md` and `docs/theme/token-index.zh.md` with the generated reference tables so normal Cargo builds never run codegen at compile time.
