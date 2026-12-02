"""Exercise version conformance against Cargo's actual resolver without a registry."""

import json
from pathlib import Path
import subprocess
import tempfile
import unittest

import lockfile


class WorkspaceVersions(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name) / "checkout"
        self.write_crate(self.root, "provider", "0.6.0")
        self.write_crate(self.root / "adapter", "adapter", "0.1.0")
        self.write_crate(self.root / "private", "private", "0.2.0", "publish = false")
        self.write_crate(self.root / "internal", "internal", "0.3.0", 'publish = ["internal"]')
        with (self.root / "Cargo.toml").open("a") as manifest:
            manifest.write('\n[workspace]\nmembers = ["adapter", "private", "internal"]\n')

    def write_crate(self, path, name, version, extra=""):
        (path / "src").mkdir(parents=True)
        (path / "src/lib.rs").write_text("pub struct Quantity;\n")
        (path / "Cargo.toml").write_text(
            f'[package]\nname = "{name}"\nversion = "{version}"\nedition = "2021"\n{extra}\n'
        )

    def resolve(self, provider_path, table="dependencies", requirement=">=0.5, <0.7"):
        with (self.root / "adapter/Cargo.toml").open("a") as manifest:
            manifest.write(
                f'\n[{table}]\n'
                f'units = {{ package = "provider", path = "{provider_path}", version = "{requirement}" }}\n'
            )
        return json.loads(subprocess.check_output(
            ["cargo", "metadata", "--offline", "--all-features", "--format-version", "1"],
            cwd=self.root, timeout=60,
        ))

    def test_independent_versions_and_publishable_members(self):
        metadata = self.resolve("..")
        self.assertEqual(lockfile.workspace_errors(metadata), [])
        self.assertEqual(lockfile.semver_packages(metadata), ["adapter", "provider"])

    def test_copied_requirement_even_when_resolution_agrees(self):
        with (self.root / "Cargo.toml").open("a") as manifest:
            manifest.write('[workspace.dependencies]\nprovider = { path = ".", version = "0.6" }\n')
        metadata = self.resolve("..")
        self.assertEqual(lockfile.workspace_errors(metadata), [
            "adapter: dependencies.units declares provider separately; inherit workspace.dependencies"
        ])

    def test_target_specific_copy(self):
        with (self.root / "Cargo.toml").open("a") as manifest:
            manifest.write('[workspace.dependencies]\nprovider = { path = ".", version = "0.6" }\n')
        metadata = self.resolve("..", "target.'cfg(windows)'.build-dependencies")
        self.assertEqual(lockfile.workspace_errors(metadata), [
            "adapter: target.cfg(windows).build-dependencies.units declares provider separately; "
            "inherit workspace.dependencies"
        ])

    def test_dev_only_wildcard_can_resolve_a_sibling(self):
        metadata = self.resolve("..", "dev-dependencies", "*")
        self.assertEqual(lockfile.workspace_errors(metadata), [])

    def test_private_member_can_use_a_path_only_sibling(self):
        manifest = self.root / "adapter/Cargo.toml"
        with manifest.open("a") as out:
            out.write('publish = false\n[dependencies]\nprovider = { path = ".." }\n')
        metadata = json.loads(subprocess.check_output(
            ["cargo", "metadata", "--offline", "--format-version", "1"], cwd=self.root, timeout=60,
        ))
        self.assertEqual(lockfile.workspace_errors(metadata), [])

    def test_renamed_edge_to_another_provider(self):
        self.write_crate(self.root.parent / "previous", "provider", "0.5.0")
        metadata = self.resolve("../../previous")
        packages = {p["version"]: p["id"] for p in metadata["packages"] if p["name"] == "provider"}
        self.assertEqual(lockfile.workspace_errors(metadata), [
            f'adapter: units resolves to {packages["0.5.0"]}, expected {packages["0.6.0"]}'
        ])


if __name__ == "__main__":
    unittest.main()
