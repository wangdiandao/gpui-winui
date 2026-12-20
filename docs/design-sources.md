# Design sources

English | [中文](design-sources.zh.md)

GPUI WinUI has exactly one design source and two implementation references. Nothing else is used to decide how a control looks or behaves.

<a id="设计来源"></a>

## Design source

[WinUI 3 on Microsoft Learn](https://learn.microsoft.com/en-us/windows/apps/winui/winui3/), together with the Windows App design pages it links to, defines control names, anatomy, variants, and interaction semantics.

<a id="实现参考"></a>

## Implementation references

| Reference | Pinned revision | Used for |
| --- | --- | --- |
| [microsoft/microsoft-ui-xaml](https://github.com/microsoft/microsoft-ui-xaml) | `winui3/release/2.5.4-experimental` (`7b12709347527238494ca28cb9fed326d513e779`) | Theme resources, default styles, control templates, visual states, and control behavior. |
| [microsoft/WinUI-Gallery](https://github.com/microsoft/WinUI-Gallery) | `v3.0.4` (`71b5f04d3f7e3d02f91dc0d86d4d92d6d31c719b`) | Gallery pages, sample content, catalog data, and assets. |

The microsoft-ui-xaml revision is the WinUI build that WinUI 3 Gallery 3.0.4 ships with, so the Microsoft Store release of WinUI 3 Gallery 3.0.4 renders exactly the resources we import. That app is the visual baseline for [parity checks](development.md#gallery-parity).

The files used by the importer and by control ports are vendored under [`third_party/microsoft-ui-xaml`](../third_party/microsoft-ui-xaml/README.md) by `cargo xtask vendor-xaml <checkout>`:

- `dxaml/xcp/dxaml/themes/generic.xaml`: resources and default styles of the in-box controls.
- Every XAML page that WinUI's build merges into the controls library and into the Tabular library that hosts `TableView`: theme resources, default styles and templates, and the Compact density overrides.
- The project files that define those pages and their merge order (`controls/ProjectImports.targets`, `controls/Tabular.ProjectImports.targets`, the `.vcxitems` projects, and the controls library project).

The `*_perf2026.xaml` variants are not vendored: they replace storyboards with setters and carry the same values.

<a id="采用规则"></a>

## Rules

1. Design numbers are never typed by hand. If a value is not in the vendored XAML, it comes from the system at run time (accent colors, High Contrast colors, fonts) as WinUI does.
2. A control's parts, layout, and visual states follow its upstream template; its keyboard, focus, and selection behavior follows its upstream implementation.
3. Where GPUI cannot express something the template does, the port records the adaptation in a comment that names the upstream file and element.
4. Updating a pinned revision is its own pull request that re-vendors the files, regenerates resources, and re-runs parity checks.

<a id="gpui-与-base"></a>

## GPUI and Base

| Cargo package | Version |
| --- | --- |
| `gpui-pre` (imported as `gpui`) | `=0.3.16` |
| `gpui-pre-platform` (imported as `gpui_platform`) | `=0.3.16` |
| `gpui-base` | `=0.13.0` |

`gpui-base` supplies headless behavior that WinUI controls build on: text input with IME, focus traversal, scrolling, virtual lists, and overlay roots.
