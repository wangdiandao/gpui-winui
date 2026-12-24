# 版本与发布

[English](release.md) | 中文

<a id="version-policy"></a>

## 版本规则

所有 crate 与 Gallery 共用 `[workspace.package].version`。兼容性范围包括 `gpui-winui` 门面的公开 API，以及它锁定的 [GPUI 与 Base 版本](design-sources.zh.md#gpui-与-base)。

- **1.0 之前：**补丁版本只包含修复；次版本可以新增功能或引入不兼容变更。
- **1.0 起：**遵循 [SemVer](https://semver.org/lang/zh-CN/)。

更换 `gpui-pre` 或 `gpui-base` 版本属于不兼容变更，因为应用必须使用相同的版本。

<a id="changelog"></a>

## 变更日志

crate 与 Gallery 用户可见的变更记录在 [CHANGELOG.md](../CHANGELOG.md) 的 `Unreleased` 下，官网与文档变更不记录。发布时将条目移到 `## X.Y.Z - YYYY-MM-DD` 下，并在该节末尾附上以 `...vX.Y.Z` 结尾的 GitHub 对比链接。该节会成为 GitHub Release 的正文。

<a id="prepare-and-publish"></a>

## 准备与发布

1. **发布 PR。**在 `Cargo.toml` 中更新 `[workspace.package].version` 与内部 crate 的 `=X.Y.Z` 版本，更新 `Cargo.lock`，并完成 `CHANGELOG.md`。
2. **检查。**等待 `main` 上的 `CI required` 通过，并在 Windows 11 上用 `cargo gallery` 试用 Gallery。
3. **试运行。**在 `main` 上运行 [Release](../.github/workflows/release.yml) 工作流，设置 `version = X.Y.Z` 且不勾选 `publish`。它会校验清单与变更日志、打包每个 crate，并用最低支持的 Rust 版本基于这些包构建一个应用。
4. **发布。**勾选 `publish` 再次运行。工作流会重复检查，要求该提交的 `CI required` 已通过，按依赖顺序发布 crate（`gpui-winui-theme`、`gpui-winui-icons`、`gpui-winui-core`、`gpui-winui-controls`、`gpui-winui`），校验 SHA-256，创建标签 `vX.Y.Z` 与 GitHub Release。流程不设单独的审批步骤。

失败的运行可以重新启动：已存在的 crate、标签与 Release 只校验、不重复创建。已发布的版本无法替换，出现错误时发布新版本修复。

<a id="first-publication-of-a-crate"></a>

## crate 的首次发布

工作流通过 [Trusted Publishing](https://crates.io/docs/trusted-publishing) 登录 crates.io，而它只能为已存在的 crate 配置。因此新 crate 的首个版本由已通过 `cargo login` 登录的维护者，在 `main` 的发布提交上、工作区干净时发布：

```sh
python .github/scripts/release.py publish-crates --version X.Y.Z
```

随后在 crates.io 上为每个新 crate 的设置添加可信发布者：仓库 `wangdiandao/gpui-winui`、工作流 `release.yml`、不填写环境。最后勾选 `publish` 运行工作流，校验 crate 并创建标签与 GitHub Release。
