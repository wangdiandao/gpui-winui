# GPUI WinUI 贡献指南

[English](CONTRIBUTING.md) | 中文

## Issue 与 PR

- 提交前先搜索现有 Issue 和 PR；已有相同问题时直接关联原 Issue。缺陷报告需提供最小复现、运行环境、预期行为和实际行为；设计提议需说明对应的 WinUI 3 规范依据、API 契约与验证思路。
- 从最新的 `main` 创建分支，使用小写英文与连字符 `<类型>/<简短主题>` 命名（例如 `docs/winui-color-tokens` 或 `feat/navigation-view`）。每个 PR 只聚焦一个问题并关联对应 Issue。见[分支命名约定](docs/development.zh.md#贡献流程与分支命名)。

## 设计规范

- 控件结构、主题 Token、材质、排版、高程、动效与交互行为必须遵循[锁定的 WinUI 3 设计依据](docs/design-sources.zh.md#winui-3-规范)。设计与界面 PR 须引用对应的 Microsoft Learn 指南条目或 `microsoft-ui-xaml` 主题资源键。需要针对 GPUI 或跨平台桌面做适配时，在对应规格中同时写明上游 WinUI 3 要求、适配方案与理由。
- 升级锁定的 WinUI 3 设计基线或上游 GPUI/`gpui-base` 版本时，先通过专门的 Issue 说明目标基线、受影响的 Token 与控件范围以及验证方式，经维护者确认后再提交对应 PR。

## PR 评审与合并

- 遵守仓库的[编码规范](docs/development.zh.md#编码规范)和[测试规范](docs/development.zh.md#测试规范)。贡献者对提交的全部内容负责，包括对 AI 辅助生成内容的审查与验证。
- 文档变更优先于或随实现变更在同一 PR 中完成，并保持英文（`*.md`）与中文（`*.zh.md`）页面同步。
- 按 crate 列出新增、修改或移除的公开 API、签名以及状态所有权说明。
- 在 PR 说明中记录可复现的验证命令、环境与结果；涉及视觉或交互改动时，注明 Gallery 场景、变体、浅色/深色/高对比度状态以及键盘与无障碍路径。
- 维护者审查改动范围、WinUI 3 设计一致性、API 边界与验证结果后合并。

## 向上游提交 Issue 与贡献

超出 GPUI WinUI 职责范围的问题，应向对应上游项目提交 Issue 或修复。本项目负责 WinUI 3 主题、材质、Fluent 视觉状态、绘制与控件组合；可复用的无样式控件行为、焦点陷阱、文本编辑与无障碍原语归 GPUI Kit 的 `gpui-base`；窗口管理、GPU 渲染、原生背景材质桥接及系统输入/无障碍桥接归 Zed 的 GPUI。见[架构与依赖](docs/architecture.zh.md)。

1. 在锁定的上游版本上构造最小复现，核对上游默认分支并搜索已有 Issue 或 PR。
2. 遵循对应仓库的贡献、测试、许可和评审规范，将补丁控制在修复与验证该缺陷所需的最小范围。[GPUI Kit 贡献指南](https://github.com/longbridge/gpui-kit/blob/main/CONTRIBUTING.md) · [Zed 贡献指南](https://github.com/zed-industries/zed/blob/main/CONTRIBUTING.md)
3. 上游问题影响 GPUI WinUI 时，在本地跟踪 Issue 中关联上游 Issue 或 PR，并记录任何临时适配方案及其移除条件。见[上游贡献](docs/development.zh.md#上游贡献)。
