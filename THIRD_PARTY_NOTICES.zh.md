# 第三方声明

[English](THIRD_PARTY_NOTICES.md) | 中文

项目原创代码和文档采用根目录的 [Apache-2.0 许可证](LICENSE)。下表列出了本项目参考的设计规范、实现参考以及规划采用的上游依赖；本项目的 Rust 规格、代码与文档均为独立编写。

| 来源 | 用途与许可 |
| --- | --- |
| [GPUI Kit（`gpui-base`）](https://github.com/longbridge/gpui-kit) | 规划采用的底层行为与无障碍基础库（`gpui-base`）。代码采用 Apache-2.0，指定网站文档按[上游文档许可](https://github.com/longbridge/gpui-kit/blob/main/LICENSE-DOCS.md)采用 CC BY 4.0。 |
| [Zed GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui) | 通过锁定版本的 `gpui-pre` 包接入的底层渲染与窗口引擎（Apache-2.0）。 |
| [Microsoft WinUI 3 与 Windows 应用设计指南](https://learn.microsoft.com/en-us/windows/apps/winui/winui3/) | 首要设计规范参考。Microsoft Learn 内容与 Windows 商标受微软条款与商标指南约束。 |
| [microsoft-ui-xaml（WinUI）](https://github.com/microsoft/microsoft-ui-xaml) | MIT 许可的实现参考，用于核对 XAML 主题资源字典（`Common_themeresources_any.xaml`）、控件样式、状态与度量。 |
| [WinUI 3 Gallery](https://github.com/microsoft/WinUI-Gallery) | MIT 许可的交互示例参考，用于核对控件组合模式、展示场景与 Windows 11 布局实践。 |
| [Windows Community Toolkit](https://github.com/CommunityToolkit/Windows) | MIT 许可的补充设计参考，用于核对 `SettingsCard` 与 `SettingsExpander` 等 Windows 11 桌面模式。 |
| [Fluent UI System Icons](https://github.com/microsoft/fluentui-system-icons) | MIT 许可的矢量图标库，规划用于跨平台内置 Fluent 图标（Regular 与 Filled 变体）。 |
| [Segoe Fluent Icons 与 Segoe UI Variable](https://learn.microsoft.com/en-us/windows/apps/design/style/segoe-fluent-icons-font) | Windows 专有系统字体，仅以字体族名称出现在字体回退链中，**绝不在本仓库内打包或再分发**。 |
| [jiff](https://github.com/BurntSushi/jiff) | MIT 或 Unlicense 许可的 crate，规划用于 `date-time` 控件的民用日历与时间运算。 |

后续在仓库中随包分发第三方资源（如 Fluent UI System Icons SVG 或字体子集）或参考 MIT/Apache-2.0 源码移植算法时，须在本文件及所属资源清单中逐项登记上游版本、SHA-256 校验和、改动说明与许可证副本。见[设计依据](docs/design-sources.zh.md)与[架构与依赖](docs/architecture.zh.md)。
