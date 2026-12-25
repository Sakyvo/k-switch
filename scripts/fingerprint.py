#!/usr/bin/env python3
"""计算 .docs/build-output.md 声明的构建输入集指纹。

算法：对输入清单（相对项目根）逐一展开为文件，按相对路径排序，
依次向 sha256 写入 `relpath + NUL + 文件内容`。输出 <hash> 与文件数。

用法:  python scripts/fingerprint.py
"""
import hashlib
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

INPUTS = [
    "src",
    "package.json",
    "release-version.json",
    "vite.config.ts",
    "tsconfig.json",
    "tsconfig.node.json",
    "components.json",
    "src-tauri/src",
    "src-tauri/Cargo.toml",
    "src-tauri/Cargo.lock",
    "src-tauri/tauri.conf.json",
    "src-tauri/build.rs",
    "src-tauri/pi-model-profiles.md",
    "src-tauri/icons",
    "src-tauri/nsis",
    "src-tauri/wix",
    "src-tauri/capabilities",
    "rust-toolchain.toml",
]


def main() -> int:
    files = []
    for rel in INPUTS:
        p = ROOT / rel
        if p.is_file():
            files.append(rel.replace("\\", "/"))
        elif p.is_dir():
            for f in sorted(p.rglob("*")):
                if f.is_file():
                    files.append(f.relative_to(ROOT).as_posix())
        else:
            print(f"warning: input missing: {rel}", file=sys.stderr)
    files.sort()
    h = hashlib.sha256()
    for rel in files:
        h.update(rel.encode("utf-8"))
        h.update(b"\0")
        h.update((ROOT / rel).read_bytes())
    print(f"{h.hexdigest()} files={len(files)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
