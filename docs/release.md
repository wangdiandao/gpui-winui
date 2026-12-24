# Versioning and releases

English | [中文](release.zh.md)

<a id="版本规则"></a>

## Version policy

All crates and the Gallery share `[workspace.package].version`. Compatibility covers the public API of the `gpui-winui` facade and the [GPUI and Base versions](design-sources.md#gpui-and-base) it pins.

- **Before 1.0:** a patch release contains fixes only; a minor release may add features or break compatibility.
- **From 1.0:** releases follow [SemVer](https://semver.org/).

Moving to another `gpui-pre` or `gpui-base` version is a breaking change, because an application has to use the same version.

<a id="变更日志"></a>

## Changelog

Changes that users of the crates or the Gallery can see are listed under `Unreleased` in [CHANGELOG.md](../CHANGELOG.md). Website and documentation changes are not listed. A release moves the entries under `## X.Y.Z - YYYY-MM-DD` and ends the section with a GitHub compare link ending in `...vX.Y.Z`. The section becomes the text of the GitHub Release.

<a id="准备与发布"></a>

## Prepare and publish

1. **Release pull request.** Set `[workspace.package].version` and the `=X.Y.Z` versions of the internal crates in `Cargo.toml`, update `Cargo.lock`, and complete `CHANGELOG.md`.
2. **Check.** Wait until `CI required` passes on `main`, and try the Gallery with `cargo gallery` on Windows 11.
3. **Dry run.** Run the [Release](../.github/workflows/release.yml) workflow on `main` with `version = X.Y.Z` and `publish` off. It validates the manifests and the changelog, packages every crate, and builds an application against the packages with the minimum supported Rust version.
4. **Publish.** Run the workflow again with `publish` on. It repeats the checks, requires `CI required` to have passed on the commit, publishes the crates in dependency order (`gpui-winui-theme`, `gpui-winui-icons`, `gpui-winui-core`, `gpui-winui-controls`, `gpui-winui`), verifies their SHA-256 checksums, creates the tag `vX.Y.Z`, and creates the GitHub Release. There is no separate approval step.

A failed run can be started again: crates, tags, and releases that already exist are verified and skipped. A published version cannot be replaced; a mistake is fixed with a new version.

<a id="首次发布"></a>

## First publication of a crate

The workflow signs in to crates.io with [Trusted Publishing](https://crates.io/docs/trusted-publishing), which can be configured only for a crate that exists. The first version of a new crate is therefore published by a maintainer who is signed in with `cargo login`, from the clean release commit on `main`:

```sh
python .github/scripts/release.py publish-crates --version X.Y.Z
```

Afterwards, add a trusted publisher in the crates.io settings of each new crate: repository `wangdiandao/gpui-winui`, workflow `release.yml`, no environment. Then run the workflow with `publish` on to verify the crates and create the tag and the GitHub Release.
