# Documentation index

English | [中文](index.zh.md)

<a id="设计依据与架构"></a>

## Design sources and architecture

- [Design sources](design-sources.md) records the authoritative WinUI 3 and Fluent Design specifications, implementation references, source precedence, and the pinned GPUI/`gpui-base` pairing.
- [Architecture and dependencies](architecture.md) defines crate layering, state ownership, theme and material projection, dependency boundaries, and desktop platform adapters.

<a id="主题与视觉系统"></a>

## Theme and visual system

- [Pure theme](theme/theme.md) specifies WinUI 3 color roles, accent ramps, High Contrast mappings, Mica/Acrylic/Smoke materials, the Windows type ramp, corner geometry, elevation and shadows, Fluent motion, responsive breakpoints, and `Standard`/`Compact` density.
- [Token taxonomy and index](theme/token-index.md) defines the single-source token schema, WinUI XAML resource key mappings, Rust naming conventions, and validation rules.

<a id="组件与集成"></a>

## Components and integration

- [Components](component.md) specifies supported WinUI 3 controls, variants, anatomy, interaction states, keyboard and accessibility contracts, `gpui-base` backing primitives, and Cargo feature groups.
- [Downstream integration](integration.md) defines application setup, `WinUiRoot`, `ThemeScope`, `WinUiStrings`, Fluent iconography, slim feature slices, platform behavior, and headless UI testing.

<a id="工程与协作"></a>

## Engineering and collaboration

- [Contributing](../CONTRIBUTING.md) describes design compliance, PR review rules, and upstream issue/patch workflow for `gpui-base` and GPUI.
- [Development](development.md) documents workspace structure, coding conventions, bilingual documentation rules, and multi-layer testing architecture.
