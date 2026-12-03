# Third-party notices

English | [中文](THIRD_PARTY_NOTICES.zh.md)

Original project code and documentation use the root [Apache-2.0 license](LICENSE). The sources below are consulted as design references, implementation references, or planned upstream dependencies. This project authors its own Rust specifications, code, and documentation.

| Source | Role and licensing |
| --- | --- |
| [GPUI Kit (`gpui-base`)](https://github.com/longbridge/gpui-kit) | Planned runtime foundation (`gpui-base`). Base code is Apache-2.0; designated website documentation is CC BY 4.0 under the [upstream documentation license](https://github.com/longbridge/gpui-kit/blob/main/LICENSE-DOCS.md). |
| [Zed GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui) | Planned rendering and windowing engine via pinned `gpui-pre` packages (Apache-2.0). |
| [Microsoft WinUI 3 & Windows App Design](https://learn.microsoft.com/en-us/windows/apps/winui/winui3/) | Primary design specification reference. Microsoft Learn content and Windows branding remain subject to Microsoft's terms and trademark guidelines. |
| [microsoft-ui-xaml (WinUI)](https://github.com/microsoft/microsoft-ui-xaml) | MIT-licensed implementation reference for XAML theme resource dictionaries (`Common_themeresources_any.xaml`), control styles, states, and layout metrics. |
| [WinUI 3 Gallery](https://github.com/microsoft/WinUI-Gallery) | MIT-licensed reference for interactive control patterns, gallery scenarios, and Windows 11 layout examples. |
| [Windows Community Toolkit](https://github.com/CommunityToolkit/Windows) | MIT-licensed design reference for supplemental Windows 11 desktop patterns such as `SettingsCard` and `SettingsExpander`. |
| [Fluent UI System Icons](https://github.com/microsoft/fluentui-system-icons) | MIT-licensed vector icon catalog planned for bundled cross-platform Fluent icons (Regular and Filled variants). |
| [Segoe Fluent Icons & Segoe UI Variable](https://learn.microsoft.com/en-us/windows/apps/design/style/segoe-fluent-icons-font) | Proprietary Windows system fonts referenced by name in font fallback lists only; **never bundled or redistributed** in this repository. |
| [jiff](https://github.com/BurntSushi/jiff) | MIT or Unlicense crate planned for checked civil calendar and time arithmetic in `date-time` controls. |

When bundling third-party assets (such as Fluent UI System Icons SVGs or font subsets) or porting algorithms from MIT/Apache-2.0 sources, record exact upstream revisions, SHA-256 checksums, modifications, and license copies in this file and in the owning asset manifest. See [Design sources](docs/design-sources.md) and [Architecture and dependencies](docs/architecture.md).
