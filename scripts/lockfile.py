#!/usr/bin/env python3
"""Check workspace dependency identities and maintain the Cargo lock outside Atlas."""

from __future__ import annotations

import argparse
import json
from pathlib import Path
import re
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
    packages = lockfile.split("[[package]]\n")[1:]
    errors = []
    for name in PROVIDER_PACKAGES:
        entries = [entry for entry in packages if entry.startswith(f'name = "{name}"\n')]
        if len(entries) != 1:
            errors.append(f"expected one {name} package, found {len(entries)}")
            continue
        entry = entries[0]
        if REGISTRY_SOURCE not in entry.splitlines() or CHECKSUM.search(entry) is None:
            errors.append(f"{name} must have a crates.io source and checksum")
    return errors


def check_provider(lockfile: str) -> int:
    errors = provider_errors(lockfile)
    if not errors:
        return 0
    for error in errors:
        print(f"error: {error}", file=sys.stderr)
    print("Regenerate with python3 scripts/lockfile.py --regenerate.", file=sys.stderr)
    return 1


def run_outside_the_overlay(arguments: list[str]) -> subprocess.CompletedProcess[str]:
    """Keep Cargo from loading a parent workspace's local dependency overrides."""
    with tempfile.TemporaryDirectory() as neutral_directory:
        return subprocess.run(
            ["cargo", *arguments, "--manifest-path", str(MANIFEST)],
            cwd=neutral_directory,
            capture_output=True,
            encoding="utf-8",
            errors="replace",
            check=False,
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


def semver_packages(metadata: dict) -> list[str]:
    """List workspace members eligible for crates.io, including non-default members."""
    members = set(metadata["workspace_members"])
    return sorted(
        package["name"] for package in metadata["packages"]
        if package["id"] in members
        and (package["publish"] is None or "crates-io" in package["publish"])
    )


def check(*, list_packages: bool = False) -> int:
    if not LOCKFILE.is_file():
        print(f"error: {LOCKFILE} does not exist", file=sys.stderr)
        return 1
    if check_provider(LOCKFILE.read_text(encoding="utf-8")) != 0:
        return 1

    completed = run_outside_the_overlay(
        ["metadata", "--locked", "--format-version", "1", "--all-features"]
    )
    if completed.returncode != 0:
        print(
            "error: Cargo.lock does not resolve under --locked.\n"
            "Review shared manifest requirements, then run python3 scripts/lockfile.py --update-workspace.\n\n"
            f"{completed.stderr.strip()}",
            file=sys.stderr,
        )
        return 1
    metadata = json.loads(completed.stdout)
    errors = workspace_errors(metadata)
    if errors:
        for error in errors:
            print(f"error: {error}", file=sys.stderr)
        return 1
    if list_packages:
        print(",".join(semver_packages(metadata)))
    else:
        print("Verified the locked workspace dependency identities and crates.io Eunomia provider.")
    return 0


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
    return check_provider(blob.stdout)


def refresh(*, workspace_only: bool) -> int:
    arguments = ["update", "--workspace"] if workspace_only else ["generate-lockfile"]
    completed = run_outside_the_overlay(arguments)
    if completed.returncode != 0:
        print(f"error: lockfile update failed:\n{completed.stderr.strip()}", file=sys.stderr)
        return 1
    print("Cargo.lock refreshed outside the Atlas overlay.")
    return check()


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--check", action="store_true", help="verify the committed lock")
    mode.add_argument("--check-staged", action="store_true", help="verify the staged lock")
    mode.add_argument("--regenerate", action="store_true", help="regenerate the lock")
    mode.add_argument("--semver-packages", action="store_true",
                      help="verify conformance and print crates.io workspace members as CSV")
    mode.add_argument("--update-workspace", action="store_true",
                      help="refresh workspace packages while retaining compatible locked dependencies")
    arguments = parser.parse_args()
    if arguments.check_staged:
        return check_staged()
    if sys.version_info < (3, 11):
        print("error: workspace conformance requires Python 3.11 or newer", file=sys.stderr)
        return 1
    if arguments.regenerate or arguments.update_workspace:
        return refresh(workspace_only=arguments.update_workspace)
    return check(list_packages=arguments.semver_packages)


if __name__ == "__main__":
    raise SystemExit(main())
