# Theme

English | [中文](theme.zh.md)

The theme is the WinUI resource system reproduced in Rust. It contains no design values of its own: every value is imported from the vendored microsoft-ui-xaml XAML, or read from the system at run time where WinUI does the same.

<a id="资源导入"></a>

## Resource import

`cargo xtask xaml-import` reads the vendored XAML (see [Design sources](../design-sources.md#implementation-references)) and writes `crates/theme/src/generated/`.

- **Dictionaries.** Each file contributes its theme dictionaries (`Default`, `Light`, `HighContrast`) and its theme-independent resources. `Default` is the dark theme, as in WinUI.
- **Merge order.** The importer reproduces WinUI's build. It reads `controls/ProjectImports.targets`, `controls/Tabular.ProjectImports.targets`, and every imported `.vcxitems` project to find each page's type, `Priority`, and visual style, then merges four layers in increasing precedence: the framework's `generic.xaml`, the default styles, the theme resources, and the Compact overrides. Within a layer, pages are ordered by priority and then import order, and a later definition of a key replaces an earlier one, as in the upstream merge tool. The Tabular library's pages follow the controls library's pages in their layer, because applications merge `TabularControlsResources` after `XamlControlsResources`.
- **Resource kinds.** `Color`, `SolidColorBrush` (color and opacity), `LinearGradientBrush` (stops, start and end points, and transform), `AcrylicBrush` (tint, tint opacity, luminosity, and fallback color), `StaticResource` aliases, `Thickness`, `CornerRadius`, `x:Double`, `x:Int32`, `x:Boolean`, `x:String`, `FontWeight`, `FontFamily`, and system backdrop objects (`DesktopAcrylicBackdrop`). Other kinds are skipped and counted in the import report.
- **Styles.** Keyed and implicit `Style` elements are imported as setter lists with their `BasedOn` chain, so controls read values such as `Padding` and `CornerRadius` from the same setters WinUI uses. Templates are not imported; they are ported by hand (see [Controls](../component.md)).
- **Density.** `Compact.xaml` is imported as an overlay dictionary that replaces the keys it defines when Compact density is active.
- **High Contrast colors.** In the `HighContrast` dictionary some raw colors (for example `TextFillColorPrimary`) are deliberate placeholder values; templates use the corresponding `*Brush` keys, which map to system colors. Controls resolve brushes, never the raw colors, wherever the template does.
- **Provenance.** The generated module records the pinned upstream revision and the SHA-256 of every input file. `cargo xtask check` regenerates the module and fails if it differs from the committed output.

<a id="解析"></a>

## Resolution

A `Theme` is created for one variant (`Light`, `Dark`, or `HighContrast`) and a density. Resolving a key follows `StaticResource` and `ThemeResource` references through the dictionaries of that variant until it reaches a value.

References to keys that WinUI obtains from the system are resolved from `SystemInputs`:

- **Accent colors:** `SystemAccentColor` and its `Light1`–`Light3` and `Dark1`–`Dark3` shades. On Windows they are read from the system; elsewhere the Windows default ramp is used. An application with its own brand color replaces them with `set_accent_colors`, as redefining the resources in `App.xaml` does; `None` follows the system again.
- **High Contrast colors:** the `SystemColor*Color` keys. On Windows they are read from the active contrast theme.
- **Fonts:** `XamlAutoFontFamily` resolves to Segoe UI Variable with the system's fallback fonts, as on Windows 11.

Resolved values are cached per theme, so lookups during rendering are an index into a table.

<a id="主题切换"></a>

## Theme changes

The application theme follows the system light or dark setting unless the application requests a variant. Turning on a contrast theme in Windows switches to `HighContrast`. A change of variant, density, or system inputs builds a new resolved table and refreshes every window.
