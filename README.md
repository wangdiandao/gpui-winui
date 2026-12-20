# GPUI WinUI

English | [中文](README.zh.md)

GPUI WinUI is a WinUI 3 control library for [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui) applications written in Rust. It reproduces the WinUI 3 controls and the WinUI 3 Gallery on top of GPUI Kit's `gpui-base`.

> **Status:** the rewrite tracked in [#27](https://github.com/wangdiandao/gpui-winui/issues/27) has ported the theme resources, the core rendering, every control family, and the WinUI 3 Gallery shell and control pages, each compared with the WinUI 3 Gallery in Light and Dark. TableView is in progress ([#63](https://github.com/wangdiandao/gpui-winui/issues/63)). See [Implementation status](docs/component.md#implementation-status).

<a id="来源"></a>

## Sources

- **Design:** [WinUI 3](https://learn.microsoft.com/en-us/windows/apps/winui/winui3/) on Microsoft Learn is the only design source.
- **Implementation reference:** [microsoft/microsoft-ui-xaml](https://github.com/microsoft/microsoft-ui-xaml). Every color, brush, size, padding, corner radius, font, and timing is generated from its XAML resource dictionaries; control templates, visual states, and behavior are ported from its sources.
- **Gallery:** the bundled Gallery is a port of [microsoft/WinUI-Gallery](https://github.com/microsoft/WinUI-Gallery), including its pages, wording, sample order, catalog data, and assets.

The pinned upstream revisions are listed in [Design sources](docs/design-sources.md).

<a id="主题资源"></a>

## Theme resources

The `theme` module exposes the generated WinUI resource dictionaries. Resources are looked up by their XAML key and resolved for Light, Dark, or High Contrast:

```rust
use gpui_winui::theme::{ResourceValue, Theme, ThemeVariant, keys};

let dark = Theme::new(ThemeVariant::Dark);
let ResourceValue::Color(text) = dark.resolve(keys::TEXT_FILL_COLOR_PRIMARY) else {
    unreachable!("TextFillColorPrimary is a color");
};
assert_eq!(text.to_argb(), 0xFFFF_FFFF);
```

<a id="文档"></a>

## Documentation

- [Documentation index](docs/index.md)
- [Contributing](CONTRIBUTING.md)

<a id="许可"></a>

## License

Original code and documentation are licensed under [Apache-2.0](LICENSE). Vendored upstream files and Gallery assets keep their MIT licenses; see [Third-party notices](THIRD_PARTY_NOTICES.md).
