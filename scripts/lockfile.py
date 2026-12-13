#!/usr/bin/env python3
"""Check workspace dependency identities and maintain the Cargo lock outside Atlas."""

from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

REPOSITORY = Path(__file__).resolve().parent.parent
LOCKFILE = REPOSITORY / "Cargo.lock"
MANIFEST = REPOSITORY / "Cargo.toml"
PROVIDER_PACKAGES = ("eunomia", "eunomia-derive")
REGISTRY_SOURCE = 'source = "registry+https://github.com/rust-lang/crates.io-index"'
CHECKSUM = re.compile(r'^checksum = "[0-9a-f]{64}"$', re.M)


def provider_errors(lockfile: str) -> list[str]:
    """Require one registry identity for each provider crate in Cargo's lock."""
    # Eunomia 0.12.2 makes the proc macro optional. Require its unique
    # registry identity for every resolved edge and any extant entry.
    # The index-only hook also supports Python before tomllib. Match
    # Cargo's quoted dependency names with or without version qualifiers.
    needs_derive = re.search(r'"eunomia-derive(?: [^"\n]+)?"', lockfile)
    packages = lockfile.split("[[package]]\n")[1:]
    errors = []
    for name in PROVIDER_PACKAGES:
        entries = [entry for entry in packages if entry.startswith(f'name = "{name}"\n')]
        if name == "eunomia-derive" and not needs_derive and not entries:
            continue
        if len(entries) != 1:
            errors.append(f"expected one {name} package, found {len(entries)}")
            continue
        entry = entries[0]
        if REGISTRY_SOURCE not in entry.splitlines() or CHECKSUM.search(entry) is None:
            errors.append(f"{name} must have a crates.io source and checksum")
    return errors


def check_provider(lockfile: str, *, staged: bool = False) -> int:
    errors = provider_errors(lockfile)
    if not errors:
        return 0
    for error in errors:
        print(f"error: {error}", file=sys.stderr)
    if staged:
        print("Verify the working copy with --check, then stage the repair with git add -- Cargo.lock.", file=sys.stderr)
    else:
        print("Check the Eunomia dependency source and any [patch] overrides before rebuilding with --regenerate.", file=sys.stderr)
    return 1


def run_outside_the_overlay(arguments: list[str], *, lockfile: Path | None = None) -> subprocess.CompletedProcess[str]:
    """Select the checkout's toolchain even when Cargo runs outside its directory."""
    import tomllib

    env = os.environ.copy()
    if "RUSTUP_TOOLCHAIN" not in env:
        with (REPOSITORY / "rust-toolchain.toml").open("rb") as source:
            env["RUSTUP_TOOLCHAIN"] = tomllib.load(source)["toolchain"]["channel"]
    command = ["cargo", *arguments]
    if lockfile is not None:
        # CLI config takes precedence over Cargo home config and environment overrides.
        setting = "resolver.lockfile-path=" + json.dumps(str(lockfile), ensure_ascii=False)
        command.extend(["--manifest-path", str(MANIFEST), "--config", setting])
    with tempfile.TemporaryDirectory() as neutral_directory:
        return subprocess.run(
            command, cwd=neutral_directory, env=env, capture_output=True,
            encoding="utf-8", errors="replace", check=False,
        )


def dependency_declarations(data: dict):
    scopes = [("", data)]
    scopes.extend((f"target.{target}.", table) for target, table in data.get("target", {}).items())
    for prefix, table in scopes:
        for kind in ("dependencies", "dev-dependencies", "build-dependencies"):
            for alias, spec in table.get(kind, {}).items():
                fields = spec if isinstance(spec, dict) else {}
                yield prefix + kind + "." + alias, fields.get("package", alias), fields


def inheritance_errors(metadata: dict) -> list[str]:
    """Report independent declarations of dependencies owned by the workspace."""
    import tomllib  # The index-only staged check also works on older Python versions.

    def manifest(path: Path) -> dict:
        with path.open("rb") as source:
            return tomllib.load(source)

    root = manifest(Path(metadata["workspace_root"]) / "Cargo.toml")
    shared = {
        spec.get("package", key) if isinstance(spec, dict) else key
        for key, spec in root["workspace"].get("dependencies", {}).items()
    }
    errors = []
    members = set(metadata["workspace_members"])
    for package in metadata["packages"]:
        if package["id"] not in members:
            continue
        for location, name, fields in dependency_declarations(manifest(Path(package["manifest_path"]))):
            if name in shared and not fields.get("workspace"):
                errors.append(
                    f"{package['name']}: {location} declares {name} separately; "
                    "inherit workspace.dependencies"
                )
    return errors


def workspace_errors(metadata: dict) -> list[str]:
    """Each direct dependency on a sibling must resolve to that workspace member."""
    members = set(metadata["workspace_members"])
    packages = {package["id"]: package for package in metadata["packages"]}
    expected = {packages[member]["name"]: member for member in members}
    errors = inheritance_errors(metadata)
    for member in members:
        package = packages[member]
        if not crates_io_eligible(package):
            continue
        for dep in package["dependencies"]:
            if dep["name"] in expected and dep["kind"] != "dev" and dep["req"] == "*":
                provider = packages[expected[dep["name"]]]
                errors.append(
                    f"{package['name']}: {dep['rename'] or dep['name']} needs a registry version "
                    f"requirement for {dep['name']} (workspace version {provider['version']}). "
                    "Set version in the dependency declaration, using [workspace.dependencies] when inherited."
                )
    for node in metadata["resolve"]["nodes"]:
        if node["id"] not in members:
            continue
        consumer = packages[node["id"]]["name"]
        for edge in node["deps"]:
            actual = edge["pkg"]
            sibling = expected.get(packages[actual]["name"])
            if sibling is not None and actual != sibling:
                errors.append(f"{consumer}: {edge['name']} resolves to {actual}, expected {sibling}")
    return sorted(errors)


def crates_io_eligible(package: dict) -> bool:
    return package["publish"] is None or "crates-io" in package["publish"]


def semver_packages(metadata: dict) -> list[str]:
    """List workspace members eligible for crates.io, including non-default members."""
    members = set(metadata["workspace_members"])
    return sorted(
        package["name"] for package in metadata["packages"]
        if package["id"] in members
        and crates_io_eligible(package)
    )


def report_cargo_error(stderr: str) -> None:
    print(stderr.strip(), file=sys.stderr)
    if "failed to parse lock file" in stderr and "TOML parse error" in stderr:
        print("Rebuild the malformed Cargo.lock with python3 scripts/lockfile.py --regenerate.", file=sys.stderr)
    elif "--locked" in stderr:
        print("After correcting the manifests, run python3 scripts/lockfile.py --update-workspace.", file=sys.stderr)


def verified_packages(lockfile: Path) -> list[str] | None:
    if not lockfile.is_file():
        print("error: Cargo.lock is missing. Run python3 scripts/lockfile.py --update-workspace.", file=sys.stderr)
        return None
    try:
        contents = lockfile.read_text(encoding="utf-8")
    except UnicodeDecodeError:
        print("error: Cargo.lock contains invalid UTF-8. Rebuild it with --regenerate.", file=sys.stderr)
        return None
    if check_provider(contents) != 0:
        return None

    completed = run_outside_the_overlay(
        ["metadata", "--locked", "--format-version", "1", "--all-features"], lockfile=lockfile,
    )
    if completed.returncode != 0:
        report_cargo_error(completed.stderr)
        return None
    metadata = json.loads(completed.stdout)
    errors = workspace_errors(metadata)
    if errors:
        for error in errors:
            print(f"error: {error}", file=sys.stderr)
        return None
    return semver_packages(metadata)


def check_staged() -> int:
    """Read the staged lock without running Cargo."""
    staged = subprocess.run(
        ["git", "diff", "--cached", "--name-only", "--", "Cargo.lock"],
        cwd=REPOSITORY,
        capture_output=True,
        encoding="utf-8",
        check=True,
    )
    if not staged.stdout.strip():
        return 0
    blob = subprocess.run(
        ["git", "show", ":Cargo.lock"],
        cwd=REPOSITORY,
        capture_output=True,
        encoding="utf-8",
        check=False,
    )
    if blob.returncode != 0:
        print("error: the staged change removes Cargo.lock", file=sys.stderr)
        return 1
    return check_provider(blob.stdout, staged=True)


def install_verified_lock(candidate: Path, original: bytes | None) -> bool:
    """Serialize the compare-and-replace step across instances of this updater."""
    marker = REPOSITORY / ".aequitas-lock-update"
    try:
        marker.touch(exist_ok=False)
    except FileExistsError:
        print(f"error: {marker.name} is held by another repair. Review and retry.", file=sys.stderr)
        return False
    try:
        current = LOCKFILE.read_bytes() if LOCKFILE.exists() else None
        if current == candidate.read_bytes():
            return True
        if current != original:
            print("error: Cargo.lock changed during verification. Review it and retry.", file=sys.stderr)
            return False
        if current is not None:
            shutil.copymode(LOCKFILE, candidate)
        candidate.replace(LOCKFILE)
        return True
    finally:
        marker.unlink()


def refresh(mode: str) -> int:
    import tomllib

    # Older Cargo silently ignores resolver.lockfile-path and would edit the real lock.
    version = run_outside_the_overlay(["--version"])
    match = re.match(r"cargo (\d+)\.(\d+)", version.stdout)
    if version.returncode or not match or tuple(map(int, match.groups())) < (1, 97):
        print("error: lockfile repair requires Cargo 1.97+ for isolated resolution. "
              "Use the repository toolchain.", file=sys.stderr)
        if version.stderr:
            print(version.stderr.strip(), file=sys.stderr)
        return 1

    original = LOCKFILE.read_bytes() if LOCKFILE.exists() else None
    workspace_only = mode != "regenerate"
    if mode == "repair" and original is not None:
        try:
            tomllib.loads(original.decode("utf-8"))
        except (UnicodeDecodeError, tomllib.TOMLDecodeError):
            print("Rebuilding the unreadable lockfile from the workspace manifests.", file=sys.stderr)
            workspace_only = False
    with tempfile.TemporaryDirectory(dir=REPOSITORY, prefix=".aequitas-lock-") as directory:
        candidate = Path(directory) / "Cargo.lock"
        if workspace_only and original is not None:
            candidate.write_bytes(original)
        arguments = ["update", "--workspace"] if workspace_only else ["generate-lockfile"]
        completed = run_outside_the_overlay(arguments, lockfile=candidate)
        if completed.returncode != 0:
            report_cargo_error(completed.stderr)
            return 1
        if verified_packages(candidate) is None:
            return 1

        if not install_verified_lock(candidate, original):
            return 1
    print("Verified Cargo.lock against the workspace manifests.")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--check", action="store_true", help="verify the committed lock")
    mode.add_argument("--check-staged", action="store_true", help="verify the staged lock")
    mode.add_argument("--regenerate", dest="refresh_mode", action="store_const", const="regenerate",
                      help="regenerate the lock")
    mode.add_argument("--repair", dest="refresh_mode", action="store_const", const="repair",
                      help="update workspace entries, rebuilding if the lock is unreadable TOML")
    mode.add_argument("--semver-packages", action="store_true",
                      help="verify conformance and print crates.io workspace members as CSV")
    mode.add_argument("--update-workspace", dest="refresh_mode", action="store_const", const="update",
                      help="refresh workspace packages while retaining compatible locked dependencies")
    arguments = parser.parse_args()
    if arguments.check_staged:
        return check_staged()
    if sys.version_info < (3, 11):
        print("error: workspace conformance requires Python 3.11 or newer", file=sys.stderr)
        return 1
    if arguments.refresh_mode:
        return refresh(arguments.refresh_mode)
    packages = verified_packages(LOCKFILE)
    if packages is None:
        return 1
    if arguments.semver_packages:
        print(",".join(packages))
    else:
        print("Verified the locked workspace dependency identities and crates.io Eunomia provider.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
