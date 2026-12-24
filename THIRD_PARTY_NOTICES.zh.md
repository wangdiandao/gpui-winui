# 第三方声明

[English](THIRD_PARTY_NOTICES.md) | 中文

本仓库的原创代码与文档采用 [Apache-2.0](LICENSE) 许可。使用的第三方材料如下。

| 来源 | 用途 | 许可 |
| --- | --- | --- |
| [microsoft/microsoft-ui-xaml](https://github.com/microsoft/microsoft-ui-xaml) | 存放于 `third_party/microsoft-ui-xaml/` 的 XAML 资源字典、样式与模板；由其生成的 `crates/theme/` 主题数据；`crates/controls/` 与 `crates/core/` 中的控件、系统集成与动画视觉移植。 | MIT，副本见 [`third_party/microsoft-ui-xaml/LICENSE`](third_party/microsoft-ui-xaml/LICENSE) |
| [microsoft/WinUI-Gallery](https://github.com/microsoft/WinUI-Gallery) | 存放于 `third_party/WinUI-Gallery/` 的目录数据、文案与图像；`apps/gallery/` 中的页面与示例移植；由 `IconsData.json` 生成的 `crates/icons/` 图标目录。 | MIT，副本见 [`third_party/WinUI-Gallery/LICENSE`](third_party/WinUI-Gallery/LICENSE) |
| [Windows Community Toolkit](https://github.com/CommunityToolkit/Windows) | 为 Gallery 设置页移植的 `SettingsCard` 布局与尺寸。 | MIT，.NET Foundation and Contributors |
| [ColorCode-Universal](https://github.com/CommunityToolkit/ColorCode-Universal) | Gallery 源代码视图的语法颜色。 | MIT，.NET Foundation and Contributors |
| [GPUI](https://github.com/zed-industries/zed)（`gpui-pre`） | 渲染与窗口依赖。 | Apache-2.0 |
| [GPUI Kit](https://github.com/longbridge/gpui-kit)（`gpui-base`） | 无样式控件行为依赖。 | Apache-2.0 |
| Segoe UI Variable 与 Segoe Fluent Icons | 按名称引用的 Windows 系统字体，本仓库不包含这些字体。 | Microsoft 字体许可 |

MIT 许可的材料按以下条款使用：

```text
MIT License

Copyright (c) Microsoft Corporation. All rights reserved.
Copyright © .NET Foundation and Contributors. All rights reserved.

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

Microsoft、Windows 与 WinUI 是 Microsoft Corporation 的商标。本项目与 Microsoft 无关联，也未获其认可。
