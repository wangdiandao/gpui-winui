#!/usr/bin/env python3
"""Unit tests for .github/scripts/release.py."""

import argparse
import hashlib
import os
import unittest
from pathlib import Path
from unittest import mock

import release

REPO = "https://github.com/wangdiandao/gpui-winui"


class ChangelogTests(unittest.TestCase):
    def section(self, url: str) -> str:
        return f"# Changelog\n\n## 0.2.0 - 2027-01-02\n\n- Change.\n\n{url}\n\n## 0.1.0 - 2026-12-25\n\nOld.\n"

    def test_accepts_compare_and_commits_urls(self) -> None:
        for url in (f"{REPO}/compare/v0.1.0...v0.2.0", f"{REPO}/commits/v0.2.0"):
            date, notes = release.extract_changelog_section(self.section(f"[All]({url})"), "0.2.0")
            self.assertEqual(date, "2027-01-02")
            self.assertEqual(release.changes_urls(notes, "0.2.0"), [url])
            self.assertNotIn("Old.", notes)

    def test_rejects_another_version(self) -> None:
        with self.assertRaises(SystemExit):
            release.extract_changelog_section(self.section(f"{REPO}/commits/v0.2.01"), "0.2.0")


class ManifestTests(unittest.TestCase):
    def test_repository_manifests_are_publishable(self) -> None:
        root = Path(__file__).resolve().parents[2]
        version = release.load_toml(root / "Cargo.toml")["workspace"]["package"]["version"]
        release.validate_manifests(root, version)


class PublishTests(unittest.TestCase):
    def publish(self, existing: set[str], env: dict[str, str]) -> list[list[str]]:
        def meta(name: str) -> dict[str, object]:
            return {"yanked": False, "checksum": hashlib.sha256(name.encode()).hexdigest()}

        with (
            mock.patch.dict(os.environ, env, clear=True),
            mock.patch.object(release, "validate_manifests"),
            mock.patch.object(
                release, "crates_io_version", side_effect=lambda n, _: meta(n) if n in existing else None
            ),
            mock.patch.object(release, "wait_for_registry", side_effect=lambda n, _: meta(n)),
            mock.patch.object(
                release, "http_get", side_effect=lambda url, **_: (200, url.split("/")[4].encode())
            ),
            mock.patch.object(release, "run") as run,
        ):
            release.cmd_publish_crates(argparse.Namespace(version="0.1.0", summary_out=None))
            return [call.args[0] for call in run.call_args_list]

    def test_publishes_in_order_and_skips_existing_versions(self) -> None:
        self.assertEqual(
            self.publish({"gpui-winui-theme", "gpui-winui-icons"}, {}),
            [
                ["cargo", "publish", "--locked", "-p", name]
                for name in ("gpui-winui-core", "gpui-winui-controls", "gpui-winui")
            ],
        )

    def test_ci_needs_a_token(self) -> None:
        with self.assertRaises(SystemExit):
            self.publish(set(), {"GITHUB_ACTIONS": "true"})


if __name__ == "__main__":
    unittest.main()
