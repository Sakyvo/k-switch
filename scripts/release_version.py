"""Read K Switch's product revision and project it into a build mode."""

from __future__ import annotations

import argparse
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SOURCE = ROOT / "release-version.json"
VERSION_RE = re.compile(r"\A(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)\Z")


def read_version_source(path: Path = SOURCE) -> tuple[str, int]:
    source = json.loads(path.read_text(encoding="utf-8"))
    base = source["baseVersion"]
    revision = source["deliveryRevision"]
    if not isinstance(base, str) or not VERSION_RE.fullmatch(base):
        raise ValueError("baseVersion must be a three-part numeric version")
    if isinstance(revision, bool) or not isinstance(revision, int) or revision < 1:
        raise ValueError("deliveryRevision must be a positive integer")
    return base, revision


def project_version(base_version: str, delivery_revision: int, mode: str) -> str:
    if not VERSION_RE.fullmatch(base_version):
        raise ValueError("baseVersion must be a three-part numeric version")
    if isinstance(delivery_revision, bool) or not isinstance(delivery_revision, int) or delivery_revision < 1:
        raise ValueError("deliveryRevision must be a positive integer")
    if mode == "candidate":
        return f"{base_version}+{delivery_revision}"
    if mode == "public-release":
        return base_version
    raise ValueError("mode must be 'candidate' or 'public-release'")


def tauri_config_overlay(
    base_version: str, delivery_revision: int, mode: str
) -> dict[str, str]:
    return {"version": project_version(base_version, delivery_revision, mode)}


def verify_candidate_sources(root: Path = ROOT) -> str:
    base, revision = read_version_source(root / "release-version.json")
    expected = project_version(base, revision, "candidate")
    package = json.loads((root / "package.json").read_text(encoding="utf-8"))
    tauri = json.loads(
        (root / "src-tauri/tauri.conf.json").read_text(encoding="utf-8")
    )
    cargo_text = (root / "src-tauri/Cargo.toml").read_text(encoding="utf-8")
    package_section = re.search(r"(?ms)^\[package\]\s*\n(.*?)(?=^\[|\Z)", cargo_text)
    cargo_version = (
        re.search(r'^\s*version\s*=\s*"([^"\r\n]+)"\s*$', package_section[1], re.M)
        if package_section
        else None
    )
    if cargo_version is None:
        raise ValueError("src-tauri/Cargo.toml must declare package.version")
    versions = {
        "package.json": package["version"],
        "src-tauri/tauri.conf.json": tauri["version"],
        "src-tauri/Cargo.toml": cargo_version[1],
    }
    mismatches = {name: version for name, version in versions.items() if version != expected}
    if mismatches:
        raise ValueError(f"candidate version source mismatch: expected {expected}, found {mismatches}")
    return expected


def validate_public_tag(tag: str, base_version: str) -> None:
    if tag != f"v{base_version}":
        raise ValueError(f"public tag must be v{base_version}")


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--mode", choices=("candidate", "public-release"), required=True)
    parser.add_argument("--format", choices=("json", "tauri-config"), default="json")
    parser.add_argument("--validate-public-tag")
    parser.add_argument("--verify-candidate-sources", action="store_true")
    args = parser.parse_args()
    base, revision = read_version_source()
    candidate_version = verify_candidate_sources() if args.verify_candidate_sources else None
    if args.validate_public_tag:
        validate_public_tag(args.validate_public_tag, base)
    overlay = tauri_config_overlay(base, revision, args.mode)
    if args.validate_public_tag:
        print(json.dumps({"publicVersion": base, "tauriConfig": overlay, "candidateVersion": candidate_version}))
    elif args.format == "tauri-config":
        print(json.dumps(overlay))
    else:
        print(json.dumps({
            "baseVersion": base,
            "deliveryRevision": revision,
            "mode": args.mode,
            "productVersion": overlay["version"],
            "candidateVersion": candidate_version,
            "tauriConfig": overlay,
        }))


if __name__ == "__main__":
    main()
