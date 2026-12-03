# 文档索引

[English](index.md) | 中文

<a id="design-sources-and-architecture"></a>

## 设计依据与架构

- [设计依据](design-sources.zh.md)记录权威的 WinUI 3 与 Fluent Design 规范、实现参考、采用顺序以及锁定的 GPUI/`gpui-base` 版本配对。
- [架构与依赖](architecture.zh.md)定义 crate 分层、状态所有权、主题与材质投影、依赖边界及桌面平台适配策略。

<a id="theme-and-visual-system"></a>

## 主题与视觉系统

- [纯主题](theme/theme.zh.md)规范 WinUI 3 语义色彩、强调色阶梯、高对比度映射、Mica/Acrylic/Smoke 材质、Windows 排版阶梯、圆角几何、高程与阴影、Fluent 动效、响应式断点以及 `Standard`/`Compact` 密度模式。
- [Token 分类与索引](theme/token-index.zh.md)定义单一数值源 Token 结构、WinUI XAML 资源键映射、Rust 命名约定及校验规则。

<a id="components-and-integration"></a>

## 组件与集成

- [组件规格](component.zh.md)规范 WinUI 3 控件的变体、解剖结构、交互状态、键盘与无障碍契约、`gpui-base` 底层原语映射以及 Cargo 特性分组。
- [下游集成设计](integration.zh.md)说明应用初始化、`WinUiRoot`、`ThemeScope`、`WinUiStrings`、Fluent 图标集成、精简特性切片、平台差异与无头 UI 测试架构。

<a id="engineering-and-collaboration"></a>

## 工程与协作

- [贡献指南](../CONTRIBUTING.zh.md)说明设计规范遵守、PR 评审要求以及面向 `gpui-base` 和 GPUI 的上游协作流程。
- [开发规范](development.zh.md)记录工作区组织、编码约定、双语文档维护规则与分层测试体系。
