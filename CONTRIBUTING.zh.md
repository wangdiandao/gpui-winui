# 参与贡献 GPUI WinUI

[English](CONTRIBUTING.md) | 中文

<a id="issues-and-pull-requests"></a>

## Issue 与拉取请求

- 先搜索已有的 Issue 与拉取请求。缺陷报告需包含最小复现、环境以及预期与实际行为，并尽可能与 WinUI 3 Gallery 对比。
- 遵循[工作流程](docs/development.zh.md#工作流程)：一个 Issue、一个分支、一个拉取请求。
- 拉取请求需说明改动内容、关联 Issue、列出运行过的命令；视觉改动需报告所涉及每个页面的 [Gallery 对照](docs/development.zh.md#gallery-对照)结果。

<a id="design-rules"></a>

## 设计规则

- 改动遵循[设计来源](docs/design-sources.zh.md)与[移植约定](docs/component.zh.md#移植约定)。注明改动所复现的上游 XAML 文件、样式键或源文件。
- 设计数值从不手工添加。生成主题中缺少的值，要么从随仓库存放的 XAML 导入，要么像 WinUI 一样从系统读取。

<a id="upstream-collaboration"></a>

## 上游协作

渲染、窗口与平台集成属于 [GPUI](https://github.com/zed-industries/zed)（通过 `gpui-pre`）；无样式控件行为属于 [GPUI Kit](https://github.com/longbridge/gpui-kit)（`gpui-base`）。缺陷位于上游时，先在锁定版本上缩减为最小复现，遵循该项目的贡献规则，保持改动最小，并在本仓库用 Issue 跟踪本地变通方案及其移除条件。
