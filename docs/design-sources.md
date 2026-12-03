# Design sources

English | [中文](design-sources.zh.md)

This document defines the authoritative WinUI 3 (Fluent Design System) design sources, source-code references, resolution precedence, and upstream GPUI/`gpui-base` baseline for GPUI WinUI. Propose any baseline update through the [contribution process](../CONTRIBUTING.md#design-specification).

<a id="采用顺序"></a>

## Source precedence

When references disagree or leave desktop details implicit, resolve them in the following order:

1. [WinUI 3 & Windows App SDK documentation](https://learn.microsoft.com/en-us/windows/apps/winui/winui3/) and [Windows App Design guidelines](https://learn.microsoft.com/en-us/windows/apps/design/) define control names, anatomy, variants, visual hierarchy, and interaction semantics.
2. [microsoft/microsoft-ui-xaml](https://github.com/microsoft/microsoft-ui-xaml) serves as the canonical implementation reference for XAML theme resource dictionaries (`Common_themeresources_any.xaml`, `Compact.xaml`), numeric token values, control templates, visual state groups, and keyboard handlers.
3. [microsoft/WinUI-Gallery](https://github.com/microsoft/WinUI-Gallery) and [CommunityToolkit/Windows](https://github.com/CommunityToolkit/Windows) supplement interactive showcase patterns and Windows 11 desktop conventions (such as `SettingsCard` and `SettingsExpander`).
4. Pinned GPUI (`gpui-pre`) and GPUI Kit `gpui-base` define rendering, event, focus, IME, and platform boundaries. Document accepted GPUI or cross-platform adaptations and their rationale in the owning specification.
5. [microsoft/fluentui-system-icons](https://github.com/microsoft/fluentui-system-icons) and the [Segoe Fluent Icons guidelines](https://learn.microsoft.com/en-us/windows/apps/design/style/segoe-fluent-icons-font) govern icon metaphors, stroke consistency, and RTL mirroring.

<a id="winui-3-规范"></a>

## WinUI 3 specification

| Area | Scope | Official entry point |
| --- | --- | --- |
| WinUI 3 overview | Framework positioning, Fluent Design System alignment, and Windows App SDK UI layer. | [WinUI 3](https://learn.microsoft.com/en-us/windows/apps/winui/winui3/) |
| Color & themes | Light, Dark, and High Contrast themes; semantic fill, text, stroke, and system status brushes; Windows system accent ramp. | [Color in Windows apps](https://learn.microsoft.com/en-us/windows/apps/design/style/color) · [XAML theme resources](https://learn.microsoft.com/en-us/windows/apps/design/style/xaml-theme-resources) |
| Materials & layering | Mica, Mica Alt, Acrylic (Desktop and In-App), Smoke modal scrim, and inactive/reduced-transparency solid fallbacks. | [Materials used in Windows 11 apps](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/materials) · [Layering and elevation](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/layering) |
| Typography | Windows type ramp (`Caption` through `Display`), `Segoe UI Variable` optical/weight principles, effective pixel sizing, and readable hierarchy. | [Typography in Windows](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/typography) |
| Geometry & corners | `ControlCornerRadius` (4 epx), `OverlayCornerRadius` (8 epx), pill radii, 4 epx grid alignment, and nested corner geometry. | [Geometry](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/geometry) · [Rounded corners](https://learn.microsoft.com/en-us/windows/apps/design/style/rounded-corner) |
| Elevation & shadows | Z-depth tiers (Layer 1, Control 2, Card 8, Tooltip 16, Flyout 32, Dialog/Window 128) and directional elevation borders (`ControlElevationBorderBrush`). | [Elevation](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/layering) |
| Motion | Fluent timing tokens (`83 ms`, `167 ms`, `250 ms`), entrance/exit cubic Bézier curves, page transitions, and reduced-motion behavior. | [Motion in Windows apps](https://learn.microsoft.com/en-us/windows/apps/design/motion/index) · [Timing and easing](https://learn.microsoft.com/en-us/windows/apps/design/motion/timing-and-easing) |
| Controls & patterns | Complete WinUI 3 control taxonomy across basic input, text, status/info, dialogs/flyouts, navigation, collections, menus/toolbars, layout, date/time, and windowing. | [Controls for Windows apps](https://learn.microsoft.com/en-us/windows/apps/design/controls/) |
| Layout & density | Responsive breakpoints (`≤ 640`, `641–1007`, `≥ 1008` epx), `Standard` vs. `Compact` sizing, and RTL bidirectionality. | [Screen sizes and break points](https://learn.microsoft.com/en-us/windows/apps/design/layout/screen-sizes-and-breakpoints-for-responsive-design) · [Compact sizing](https://learn.microsoft.com/en-us/windows/apps/design/style/compact-sizing) |
| Iconography | Fluent UI System Icons SVG catalog (Regular/Filled) and Segoe Fluent Icons single-line 1 epx conventions. | [Icons in Windows apps](https://learn.microsoft.com/en-us/windows/apps/design/style/icons) · [Segoe Fluent Icons](https://learn.microsoft.com/en-us/windows/apps/design/style/segoe-fluent-icons-font) |
| Title bar & windowing | Custom WinUI 3 `TitleBar` anatomy, Mica backdrop extension, drag regions, caption buttons, and Snap Layouts. | [Title bar design](https://learn.microsoft.com/en-us/windows/apps/design/basics/titlebar-design) |
| Accessibility | Keyboard focus visuals (outer/inner high-contrast focus strokes), UI Automation patterns, access keys, high contrast, and reduced motion. | [Accessibility overview](https://learn.microsoft.com/en-us/windows/apps/design/accessibility/accessibility-overview) · [High-contrast themes](https://learn.microsoft.com/en-us/windows/apps/design/accessibility/high-contrast-themes) |

<a id="源码与资源参考"></a>

## Source code and resource references

| Reference | Scope | Upstream location |
| --- | --- | --- |
| WinUI Theme Resources | Light, Dark, and High Contrast brushes, typography, corner radii, elevation strokes, and timing constants. | [`microsoft/microsoft-ui-xaml` · `Common_themeresources_any.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/main/controls/dev/CommonStyles/Common_themeresources_any.xaml) |
| WinUI Compact Density | Compact control heights, padding, and font overrides for mouse/keyboard-dense desktop layouts. | [`microsoft/microsoft-ui-xaml` · `DensityStyles/Compact.xaml`](https://github.com/microsoft/microsoft-ui-xaml/tree/main/controls/dev/CommonStyles) |
| WinUI Control Templates | VisualStateManager transitions, pointer/focus/disabled states, and part measurements per control. | [`microsoft/microsoft-ui-xaml` · `controls/dev/`](https://github.com/microsoft/microsoft-ui-xaml/tree/main/controls/dev) |
| WinUI 3 Gallery | Interactive control catalog, Windows 11 layout idioms, and live visual verification reference. | [`microsoft/WinUI-Gallery`](https://github.com/microsoft/WinUI-Gallery) |
| Windows Community Toolkit | `SettingsCard` and `SettingsExpander` desktop settings control patterns. | [`CommunityToolkit/Windows`](https://github.com/CommunityToolkit/Windows) |
| Fluent UI System Icons | Fluent 20×20 Regular/Filled design language reference; `crates/icons` embeds clean-room Rust SVG paths (Apache-2.0) plus official `Segoe Fluent Icons` / WinUI 3 `Symbol` codepoint mappings without redistributing proprietary Windows fonts. | [`microsoft/fluentui-system-icons`](https://github.com/microsoft/fluentui-system-icons) |

When adopting numeric tables into `tokens/winui.json` or vendoring external icon SVGs verbatim, record the exact commit SHA and file checksums in the token data file and asset manifests. Clean-room geometric SVGs authored directly in `crates/icons/src/svg/` do not copy upstream SVG binaries and carry their provenance directly in `crates/icons/src/lib.rs`.

<a id="gpui-与-base"></a>

## GPUI and Base

GPUI WinUI targets the exact package pairing established by [GPUI Kit v0.12.0][kit-release] (commit [`7fa360ad951364126c9d76b4842e2765b054c19f`][kit]) so Cargo resolves a single GPUI core and platform package identity across all crates:

| Cargo package | Exact version | Upstream source |
| --- | --- | --- |
| `gpui-base` | `=0.12.0` | [GPUI Kit v0.12.0][kit-release] |
| `gpui-pre` (Rust import `gpui`) | `=0.3.15` | Zed commit [`a36d4850f3c087bfef8a3552e2e15d72d97efdf4`][zed] |
| `gpui-pre-platform` (Rust import `gpui_platform`) | `=0.3.15` | Zed commit [`a36d4850f3c087bfef8a3552e2e15d72d97efdf4`][zed] |

In this baseline, `gpui_base::Theme` is an application `Global`, and `gpui-base` supplies headless state and interaction primitives including `Button`, `Checkbox`, `Radio`, `RadioGroup`, `Switch`, `Toggle`, `ToggleGroup`, `Slider`, `Input`, `Textarea`, `NumberInput`, `Select`, `Combobox`, `Popover`, `Popup`, `Dialog`, `AlertDialog`, `Sheet`, `Tooltip`, `Tabs`, `Accordion`, `Collapsible`, `Calendar`, `DatePicker`, `TimeField`, `ColorPicker`, `Table`, `Tree`, `VirtualList`, `Scrollbar`, `ResizablePanelGroup`, `SelectableText`, `TextView`, `Root`, `ReduceMotionPreference`, and `test_support`.

[kit-release]: https://github.com/longbridge/gpui-kit/releases/tag/v0.12.0
[kit]: https://github.com/longbridge/gpui-kit/tree/7fa360ad951364126c9d76b4842e2765b054c19f
[zed]: https://github.com/zed-industries/zed/commit/a36d4850f3c087bfef8a3552e2e15d72d97efdf4
