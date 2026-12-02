"""Exercise the CI correction patch in real, disposable Git checkouts."""

import os
import shutil
from pathlib import Path
import subprocess
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[1]


class ConformancePatch(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.repo = Path(temporary.name) / "checkout"
        self.repo.mkdir()
        tracked = subprocess.check_output(["git", "ls-files", "-z"], cwd=ROOT, timeout=30)
        for name in filter(None, os.fsdecode(tracked).split("\0")):
            destination = self.repo / name
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, destination)
        self.git("init", "--quiet")
        self.git("config", "core.hooksPath", str(Path(temporary.name) / "hooks"))
        self.git("config", "maintenance.auto", "false")
        self.git("config", "gc.auto", "0")
        self.git("config", "user.name", "Conformance test")
        self.git("config", "user.email", "test@example.invalid")
        self.commit()

    def git(self, *args, data=None):
        return subprocess.run(
            ["git", *args], cwd=self.repo, input=data, capture_output=True, check=True, timeout=30,
        ).stdout

    def commit(self):
        self.git("add", "-A")
        self.git("-c", "commit.gpgsign=false", "commit", "-qm", "Fixture")

    def prepare(self):
        return subprocess.run(
            ["bash", ".github/scripts/conformance-patch.sh"], cwd=self.repo, capture_output=True,
            env={**os.environ, "CARGO_NET_OFFLINE": "true"}, timeout=60,
        )

    def test_clean_revision_has_no_patch(self):
        result = self.prepare()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, b"")

    def test_patch_repairs_stale_lock_and_restores_deleted_binding(self):
        stub = self.repo / "crates/aequitas-python/python/pyaequitas/__init__.pyi"
        expected = stub.read_bytes()
        stub.unlink()
        lock = self.repo / "Cargo.lock"
        original_lock = lock.read_bytes()
        runtime = b'name = "aequitas-runtime"\nversion = "'
        altered = original_lock.replace(runtime, runtime + b"7", 1)
        self.assertNotEqual(original_lock, altered)
        lock.write_bytes(altered)
        self.commit()
        result = self.prepare()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.git("reset", "--hard", "--quiet", "HEAD")
        self.git("clean", "-fdq")
        self.git("apply", "--index", "-", data=result.stdout)
        self.assertEqual(set(self.git("diff", "--cached", "--name-only").decode().splitlines()), {
            "Cargo.lock", str(stub.relative_to(self.repo).as_posix()),
        })
        self.assertEqual(lock.read_bytes(), original_lock)
        self.assertEqual(stub.read_bytes(), expected)
        self.commit()
        recheck = self.prepare()
        self.assertEqual(recheck.returncode, 0, recheck.stderr)
        self.assertEqual(recheck.stdout, b"")

    def test_malformed_lock_gets_a_verified_rebuild_patch(self):
        lock = self.repo / "Cargo.lock"
        lock.write_bytes(lock.read_bytes() + b"\n[unclosed-table\n")
        self.commit()
        result = self.prepare()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.git("reset", "--hard", "--quiet", "HEAD")
        self.git("apply", "--index", "-", data=result.stdout)
        self.assertEqual(self.git("diff", "--cached", "--name-only"), b"Cargo.lock\n")
        self.commit()
        recheck = self.prepare()
        self.assertEqual(recheck.returncode, 0, recheck.stderr)
        self.assertEqual(recheck.stdout, b"")

    def test_invalid_manifest_has_diagnostic_and_no_patch(self):
        runtime = self.repo / "crates/aequitas-runtime/Cargo.toml"
        runtime.write_text(runtime.read_text().replace("typenum.workspace = true", 'typenum = "*"'))
        self.commit()
        result = self.prepare()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn(b"typenum", result.stderr)
        self.assertEqual(result.stdout, b"")


if __name__ == "__main__":
    unittest.main()
