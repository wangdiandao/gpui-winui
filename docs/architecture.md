# Architecture

English | [中文](architecture.zh.md)

<a id="crate-划分"></a>

## Crates

Arrows point from a crate to its dependencies.

| Crate | Depends on | Responsibility |
| --- | --- | --- |
| `gpui-winui-theme` | none (pure Rust) | Generated WinUI resource dictionaries, theme variants, resource resolution, the accent ramp, and system color inputs. |
| `gpui-winui-icons` | none (pure Rust) | Segoe Fluent Icons code points and the bundled Fluent System Icons SVGs used where the font is unavailable. |
| `gpui-winui-core` | → `theme`, `icons`, `gpui`, `gpui-base` | Window root and backdrop, default text style, rendering primitives, visual state machine, focus visuals, and popup placement. |
| `gpui-winui-controls` | → `core`, `theme`, `icons` | Every control, grouped into Cargo features that follow the Gallery groups. |
| `gpui-winui` | → all of the above | The facade applications depend on. |
| `gpui-winui-gallery` | → `gpui-winui` | The WinUI 3 Gallery port. |
| `xtask` | none | Resource import, documentation checks, and Gallery parity tooling. |

There is one controls crate so that composite controls (for example `ComboBox`, which uses a popup, a list, and a text box) share private helpers instead of duplicating them.

<a id="状态归属"></a>

## State ownership

- **The application** owns values, selection, and identifiers. Controls are controlled: they report requested changes through callbacks and render what they are given.
- **`gpui-base`** owns text editing and IME, focus handles and traversal, scroll state, and virtual list state.
- **GPUI WinUI** owns presentation: resolved theme resources, visual states and their transitions, materials, and control composition.

<a id="渲染模型"></a>

## Rendering model

- **Theme resolution.** The active `Theme` resolves every resource key for its variant once and caches the result. Controls read resources only through generated keys.
- **Visual states.** Each control declares the visual state groups of its upstream template (for example `CommonStates`: `Normal`, `PointerOver`, `Pressed`, `Disabled`). The current state selects resource keys exactly as the template's setters do.
- **Borders and elevation.** Borders are drawn with GPUI quads so 1 px strokes stay crisp at any scale factor. Elevation borders reproduce the upstream gradient brushes.
- **Materials.** Mica and Mica Alt use the native window backdrop when the platform supports it, and the solid fallback color otherwise. In-app Acrylic uses its fallback color until a blurred implementation exists.
- **Text.** The window root sets the default text style from `ContentControlThemeFontFamily`, `ControlContentThemeFontSize`, and `TextFillColorPrimary`.
