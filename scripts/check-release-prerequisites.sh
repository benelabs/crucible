#!/usr/bin/env bash
set -euo pipefail

release_tag="${RELEASE_TAG:-${GITHUB_REF_NAME:-}}"
if [[ -z "$release_tag" ]]; then
  echo "release prerequisites: set RELEASE_TAG or run this from a release tag" >&2
  exit 1
fi

previous_tag=""
if [[ -n "${GITHUB_SHA:-}" ]]; then
  previous_tag="$(git describe --tags --abbrev=0 --match 'v[0-9]*' "${GITHUB_SHA}^" 2>/dev/null || true)"
fi

python3 - "$release_tag" "$previous_tag" <<'PY'
import re
import subprocess
import sys
import tomllib
from pathlib import Path

tag, previous_tag = sys.argv[1:]
match = re.fullmatch(
    r"v(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)"
    r"(?:-([0-9A-Za-z.-]+))?(?:\+[0-9A-Za-z.-]+)?",
    tag,
)
if not match:
    sys.exit(f"release prerequisites: {tag!r} is not a v-prefixed semantic version")

version = tag[1:].split("+", 1)[0]
try:
    current_manifest = tomllib.loads(Path("Cargo.toml").read_text())
    current_version = current_manifest["workspace"]["package"]["version"]
except (KeyError, OSError, tomllib.TOMLDecodeError) as error:
    sys.exit(f"release prerequisites: could not read workspace version from Cargo.toml: {error}")

try:
    backend_manifest = tomllib.loads(Path("backend/Cargo.toml").read_text())
    backend_version = backend_manifest["package"]["version"]
except (KeyError, OSError, tomllib.TOMLDecodeError) as error:
    sys.exit(f"release prerequisites: could not read backend version from backend/Cargo.toml: {error}")

for manifest, manifest_version in (
    ("Cargo.toml workspace", current_version),
    ("backend/Cargo.toml", backend_version),
):
    if manifest_version != version:
        sys.exit(
            f"release prerequisites: tag version {version} does not match "
            f"{manifest} version {manifest_version}"
        )

try:
    changelog = Path("CHANGELOG.md").read_text()
except OSError as error:
    sys.exit(f"release prerequisites: could not read CHANGELOG.md: {error}")
if not re.search(rf"^## \[{re.escape(version)}\](?:\(|$)", changelog, re.MULTILINE):
    sys.exit(f"release prerequisites: CHANGELOG.md has no heading for {version}")

if previous_tag:
    try:
        previous_manifest = subprocess.run(
            ["git", "show", f"{previous_tag}:Cargo.toml"],
            check=True,
            capture_output=True,
            text=True,
        ).stdout
        previous_version = tomllib.loads(previous_manifest)["workspace"]["package"]["version"]
    except (KeyError, subprocess.CalledProcessError, tomllib.TOMLDecodeError) as error:
        sys.exit(
            f"release prerequisites: could not read workspace version from "
            f"previous tag {previous_tag}: {error}"
        )

    def semver_key(value):
        parsed = re.fullmatch(
            r"(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-([0-9A-Za-z.-]+))?(?:\+[0-9A-Za-z.-]+)?",
            value,
        )
        if not parsed:
            raise ValueError(f"{value!r} is not a semantic version")
        major, minor, patch, prerelease = parsed.groups()
        if prerelease is None:
            return (int(major), int(minor), int(patch), 1, ())
        identifiers = tuple(
            (0, int(part)) if part.isdigit() else (1, part)
            for part in prerelease.split(".")
        )
        return (int(major), int(minor), int(patch), 0, identifiers)

    try:
        if semver_key(version) <= semver_key(previous_version):
            sys.exit(
                f"release prerequisites: version {version} is not newer than "
                f"previous release {previous_tag} ({previous_version})"
            )
    except ValueError as error:
        sys.exit(f"release prerequisites: {error}")

print(f"release prerequisites: tag, workspace version, and changelog agree for {tag}")
PY

./scripts/check-docs.sh
