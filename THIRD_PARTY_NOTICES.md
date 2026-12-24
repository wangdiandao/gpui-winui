# Third-party notices

English | [中文](THIRD_PARTY_NOTICES.zh.md)

Original code and documentation in this repository are licensed under [Apache-2.0](LICENSE). The following third-party material is used.

| Source | Use | License |
| --- | --- | --- |
| [microsoft/microsoft-ui-xaml](https://github.com/microsoft/microsoft-ui-xaml) | XAML resource dictionaries, styles, and templates vendored under `third_party/microsoft-ui-xaml/`; the theme data generated from them in `crates/theme/`; the control, system integration, and animated visual ports in `crates/controls/` and `crates/core/`. | MIT, copy in [`third_party/microsoft-ui-xaml/LICENSE`](third_party/microsoft-ui-xaml/LICENSE) |
| [microsoft/WinUI-Gallery](https://github.com/microsoft/WinUI-Gallery) | Catalog data, text, and images vendored under `third_party/WinUI-Gallery/`; the page and sample ports in `apps/gallery/`; the icon catalog generated from `IconsData.json` in `crates/icons/`. | MIT, copy in [`third_party/WinUI-Gallery/LICENSE`](third_party/WinUI-Gallery/LICENSE) |
| [Windows Community Toolkit](https://github.com/CommunityToolkit/Windows) | `SettingsCard` layout and metrics ported for the Gallery's Settings page. | MIT, .NET Foundation and Contributors |
| [ColorCode-Universal](https://github.com/CommunityToolkit/ColorCode-Universal) | Syntax colors of the Gallery's source code view. | MIT, .NET Foundation and Contributors |
| [GPUI](https://github.com/zed-industries/zed) (`gpui-pre`) | Rendering and windowing dependency. | Apache-2.0 |
| [GPUI Kit](https://github.com/longbridge/gpui-kit) (`gpui-base`) | Headless control behavior dependency. | Apache-2.0 |
| Segoe UI Variable and Segoe Fluent Icons | Windows system fonts referenced by name. They are not included in this repository. | Microsoft font license |

The MIT-licensed material is used under these terms:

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

Microsoft, Windows, and WinUI are trademarks of Microsoft Corporation. This project is not affiliated with or endorsed by Microsoft.
