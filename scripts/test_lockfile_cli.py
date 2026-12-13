"""Run the conformance CLI against disposable copies of the real workspace."""

import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import tomllib
import unittest


REPOSITORY = Path(__file__).resolve().parents[1]


class LockfileCLI(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name) / "workspace"
        files = subprocess.check_output(
            ["git", "ls-files", "-z"], cwd=REPOSITORY, timeout=30,
        ).decode().split("\0")
        for name in filter(None, files):
            dest = self.root / name
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(REPOSITORY / name, dest)
        self.manifest = self.root / "Cargo.toml"
        self.lock = self.root / "Cargo.lock"
        self.runtime = self.root / "crates/aequitas-runtime/Cargo.toml"
        self.original = self.lock.read_bytes()

    def invoke(self, mode, **env):
        return subprocess.run(
            [sys.executable, str(self.root / "scripts/lockfile.py"), mode],
            cwd=self.root.parent, capture_output=True, text=True, timeout=60,
            env={**os.environ, "CARGO_NET_OFFLINE": "true", **env},
        )

    def test_optional_derive_tracks_resolved_edges(self):
        from lockfile import provider_errors
        original = self.original.decode()
        self.assertEqual(provider_errors(original), [])
        for edge in ("eunomia-derive", "eunomia-derive 0.12.2"):
            missing = original.replace('"libm",', f'"libm", "{edge}",', 1)
            self.assertIn("expected one eunomia-derive package, found 0", provider_errors(missing))
        unverified = original + '\n[[package]]\nname = "eunomia-derive"\nversion = "0.12.2"\n'
        self.assertIn("eunomia-derive must have a crates.io source and checksum", provider_errors(unverified))

    def test_path_only_sibling_must_have_publishable_requirement(self):
        original = self.manifest.read_text()
        shared = tomllib.loads(original)["workspace"]["dependencies"]["aequitas"]
        changed = original.replace(
            f'path = ".", version = "{shared["version"]}"', 'path = "."',
        )
        self.assertNotEqual(changed, original)
        self.manifest.write_text(changed)
        result = self.invoke("--semver-packages")
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(result.stdout, "")
        self.assertIn("aequitas-runtime", result.stderr)
        self.assertIn("version", result.stderr)
        self.assertEqual(self.lock.read_bytes(), self.original)
        self.manifest.write_text(original)
        fixed = self.invoke("--semver-packages")
        self.assertEqual(fixed.returncode, 0, fixed.stderr)
        self.assertIn("aequitas-runtime", fixed.stdout.strip().split(","))

    def test_failed_refresh_preserves_lock_then_corrected_refresh_succeeds(self):
        original = self.runtime.read_text()
        version = tomllib.loads(original)["package"]["version"]
        bumped = "0.0.0-alignment-test" if version != "0.0.0-alignment-test" else "0.0.0"
        valid = original.replace(f'version = "{version}"', f'version = "{bumped}"', 1)
        broken = valid.replace("typenum.workspace = true", 'typenum = "*"')
        self.assertNotEqual(broken, valid)
        self.runtime.write_text(broken)
        for mode in ("--update-workspace", "--regenerate"):
            with self.subTest(mode=mode):
                result = self.invoke(mode)
                self.assertNotEqual(result.returncode, 0)
                self.assertIn("typenum", result.stderr)
                self.assertEqual(self.lock.read_bytes(), self.original)
        self.runtime.write_text(valid)
        stale = self.invoke("--check")
        self.assertNotEqual(stale.returncode, 0)
        self.assertIn("--update-workspace", stale.stderr)
        self.assertEqual(self.lock.read_bytes(), self.original)
        for mode in ("--update-workspace", "--check", "--semver-packages"):
            result = self.invoke(mode)
            self.assertEqual(result.returncode, 0, result.stderr)
        packages = tomllib.loads(self.lock.read_text())["package"]
        self.assertEqual([p["version"] for p in packages if p["name"] == "aequitas-runtime"], [bumped])
        repaired = self.lock.read_bytes()
        self.assertEqual(self.invoke("--update-workspace").returncode, 0)
        self.assertEqual(self.lock.read_bytes(), repaired)

    def test_resolved_provider_rejection_preserves_existing_or_missing_lock(self):
        metadata = subprocess.check_output(
            ["cargo", "metadata", "--locked", "--offline", "--all-features", "--format-version", "1"],
            cwd=self.root, timeout=60,
        )
        provider = next(p for p in json.loads(metadata)["packages"] if p["name"] == "eunomia")
        path = Path(provider["manifest_path"]).parent
        original = self.manifest.read_text()
        # Cargo really resolves the same source files via a path and drops registry provenance.
        self.manifest.write_text(original + f'\n[patch.crates-io]\neunomia = {{ path = {json.dumps(str(path))} }}\n')
        for exists in (True, False):
            with self.subTest(existing_lock=exists):
                if not exists:
                    self.lock.unlink()
                result = self.invoke("--update-workspace")
                self.assertNotEqual(result.returncode, 0)
                self.assertIn("eunomia must have a crates.io source", result.stderr)
                if exists:
                    self.assertEqual(self.lock.read_bytes(), self.original)
                else:
                    self.assertFalse(self.lock.exists())
        self.manifest.write_text(original)
        result = self.invoke("--regenerate")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.invoke("--check").returncode, 0)

    def test_malformed_lock_has_a_working_recovery_command(self):
        damaged = self.original + b"\n[unterminated-table\n"
        self.lock.write_bytes(damaged)
        for mode in ("--check", "--update-workspace"):
            result = self.invoke(mode)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("--regenerate", result.stderr)
            self.assertEqual(self.lock.read_bytes(), damaged)
        repaired = self.invoke("--regenerate")
        self.assertEqual(repaired.returncode, 0, repaired.stderr)
        self.assertEqual(self.invoke("--check").returncode, 0)

    def test_repaired_worktree_does_not_clear_a_bad_staged_lock(self):
        def git(*args):
            subprocess.run(["git", *args], cwd=self.root, check=True, capture_output=True, timeout=30)

        git("init", "--quiet")
        packages = tomllib.loads(self.lock.read_text())["package"]
        checksum = next(p["checksum"] for p in packages if p["name"] == "eunomia")
        self.lock.write_bytes(self.original.replace(checksum.encode(), b"invalid"))
        git("add", "--", "Cargo.lock")
        self.lock.write_bytes(self.original)
        result = self.invoke("--check-staged")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("git add", result.stderr)
        git("add", "--", "Cargo.lock")
        self.assertEqual(self.invoke("--check-staged").returncode, 0)

    def test_concurrent_repair_can_retry_without_overwriting_the_other_writer(self):
        self.lock.unlink()
        marker = self.root / ".aequitas-lock-update"
        with marker.open("xb") as active:
            active.write(b"another writer")
            active.flush()
            busy = self.invoke("--update-workspace")
            self.assertNotEqual(busy.returncode, 0)
            self.assertIn("retry", busy.stderr)
            self.assertFalse(self.lock.exists())
            self.assertEqual(marker.read_bytes(), b"another writer")
        marker.unlink()
        fixed = self.invoke("--update-workspace")
        self.assertEqual(fixed.returncode, 0, fixed.stderr)
        self.assertEqual(self.invoke("--check").returncode, 0)
        self.assertFalse(marker.exists())

    def test_check_reads_repository_lock_even_with_external_override(self):
        other = self.root.parent / "external" / "Cargo.lock"
        other.parent.mkdir()
        other.write_bytes(self.original)
        packages = tomllib.loads(self.lock.read_text())["package"]
        version = next(p["version"] for p in packages if p["name"] == "aequitas-runtime")
        stale = self.original.replace(
            f'name = "aequitas-runtime"\nversion = "{version}"'.encode(),
            b'name = "aequitas-runtime"\nversion = "0.0.0-stale-lock"',
        )
        self.assertNotEqual(stale, self.original)
        self.lock.write_bytes(stale)
        result = self.invoke("--semver-packages", CARGO_RESOLVER_LOCKFILE_PATH=str(other))
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(result.stdout, "")
        self.assertEqual(self.lock.read_bytes(), stale)
        self.assertEqual(other.read_bytes(), self.original)
        for mode in ("--update-workspace", "--check"):
            fixed = self.invoke(mode, CARGO_RESOLVER_LOCKFILE_PATH=str(other))
            self.assertEqual(fixed.returncode, 0, fixed.stderr)
        self.assertEqual(self.lock.read_bytes(), self.original)
        self.assertEqual(other.read_bytes(), self.original)


if __name__ == "__main__":
    unittest.main()
