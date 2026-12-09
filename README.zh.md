# GPUI WinUI

[English](README.md) | 中文

GPUI WinUI 是面向 Rust [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui) 应用的 WinUI 3 控件库，基于 GPUI Kit 的 `gpui-base` 复刻 WinUI 3 控件与 WinUI 3 Gallery。

> **状态：**项目正在完全重写（[#27](https://github.com/wangdiandao/gpui-winui/issues/27)）。主题资源层已就绪；核心渲染、控件与 Gallery 移植将在后续里程碑交付。

<a id="sources"></a>

## 来源

- **设计：**Microsoft Learn 上的 [WinUI 3](https://learn.microsoft.com/en-us/windows/apps/winui/winui3/) 是唯一设计来源。
- **实现参考：**[microsoft/microsoft-ui-xaml](https://github.com/microsoft/microsoft-ui-xaml)。所有颜色、画刷、尺寸、内边距、圆角、字体与时长均由其 XAML 资源字典生成；控件模板、视觉状态与行为移植自其源码。
- **Gallery：**内置 Gallery 移植自 [microsoft/WinUI-Gallery](https://github.com/microsoft/WinUI-Gallery)，包括页面、文案、示例顺序、目录数据与素材。

锁定的上游版本见[设计来源](docs/design-sources.zh.md)。

<a id="theme-resources"></a>

## 主题资源

`theme` 模块公开生成的 WinUI 资源字典。资源按 XAML 键查找，并按浅色、深色或高对比度解析：

```rust
use gpui_winui::theme::{ResourceValue, Theme, ThemeVariant, keys};

let dark = Theme::new(ThemeVariant::Dark);
let ResourceValue::Color(text) = dark.resolve(keys::TEXT_FILL_COLOR_PRIMARY) else {
    unreachable!("TextFillColorPrimary is a color");
};
assert_eq!(text.to_argb(), 0xFFFF_FFFF);
```

<a id="documentation"></a>

## 文档

- [文档索引](docs/index.zh.md)
- [贡献指南](CONTRIBUTING.zh.md)

<a id="license"></a>

## 许可

原创代码与文档采用 [Apache-2.0](LICENSE) 许可。随仓库分发的上游文件与 Gallery 素材保留其 MIT 许可，详见[第三方声明](THIRD_PARTY_NOTICES.zh.md)。
