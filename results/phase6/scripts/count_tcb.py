#!/usr/bin/env python3
"""Count non-empty lines and files under /tmp/rattle-src by trust boundary."""

from __future__ import annotations

import json
import os
from collections import defaultdict
from pathlib import Path

ROOT = Path("/tmp/rattle-src")
OUT = Path("/workspace/results/phase6/raw/n1_tcb_counts.json")
CSV = Path("/workspace/results/phase6/raw/n1_tcb_counts.csv")

SKIP_DIR_NAMES = {
    ".git",
    "target",
    "build",
    ".lake",
    "node_modules",
    "__pycache__",
    ".cache",
}
SKIP_DIR_PREFIXES = ("bazel-",)

CODE_EXT = {
    ".rs",
    ".rt",
    ".antt",
    ".lean",
    ".c",
    ".h",
    ".cc",
    ".cpp",
    ".bzl",
    ".py",
    ".sh",
    ".toml",
    ".json",
}


def skip_dir(name: str) -> bool:
    return name in SKIP_DIR_NAMES or name.startswith(SKIP_DIR_PREFIXES)


def is_text(path: Path) -> bool:
    try:
        with path.open("rb") as handle:
            chunk = handle.read(4096)
    except OSError:
        return False
    if b"\0" in chunk:
        return False
    return True


def nonempty_lines(path: Path) -> int:
    count = 0
    with path.open("r", encoding="utf-8", errors="replace") as handle:
        for line in handle:
            if line.strip():
                count += 1
    return count


def classify(rel: str) -> str:
    parts = rel.split("/")
    if rel.startswith("antt/kernels/judge/"):
        return "antt.kernel.judge"
    if rel.startswith("antt/kernels/proved/"):
        return "antt.kernel.proved"
    if rel.startswith("antt/crates/antt-terms/"):
        return "antt.tables.antt-terms"
    if rel.startswith("antt/crates/antt-bytes/"):
        return "antt.wire.antt-bytes"
    if rel.startswith("antt/crates/antt-elab/"):
        return "antt.elaborator"
    if rel.startswith("antt/crates/antt-tactics/"):
        return "antt.tactics"
    if rel.startswith("antt/crates/antt-cli/"):
        return "antt.cli"
    if rel.startswith("antt/crates/antt-core/"):
        return "antt.proved-driver.antt-core"
    if rel.startswith("antt/crates/antt/"):
        return "antt.session.antt"
    if rel.startswith("antt/crates/"):
        crate = parts[2] if len(parts) > 2 else "unknown"
        return f"antt.crates.{crate}"
    if rel.startswith("antt/lib/"):
        return "antt.lib"
    if rel.startswith("antt/"):
        return "antt.other"
    if rel.startswith("rattle/compiler/backend/"):
        if rel.endswith(".antt"):
            return "rattle.backend.proofs"
        return "rattle.backend.source"
    if rel.startswith("rattle/compiler/driver/"):
        return "rattle.driver"
    if rel.startswith("rattle/compiler/"):
        return "rattle.frontend"
    if rel.startswith("rattle/library/"):
        if "/proofs/" in rel or rel.endswith(".antt"):
            return "rattle.library.proofs"
        if "/specs/" in rel:
            return "rattle.library.specs"
        return "rattle.library.source"
    if rel.startswith("rattle/logic/"):
        return "rattle.logic"
    if rel.startswith("rattle/bazel/"):
        return "rattle.bazel"
    if rel.startswith("rattle/bootstrap/"):
        return "rattle.bootstrap"
    if rel.startswith("rattle/"):
        return "rattle.other"
    if rel.startswith("x86-model/"):
        if rel.endswith(".lean"):
            return "x86.lean"
        if rel.endswith(".antt"):
            return "x86.antt"
        return "x86.other"
    return "tree.other"


def main() -> None:
    buckets: dict[str, dict[str, int]] = defaultdict(
        lambda: {"files": 0, "nonempty_loc": 0, "code_files": 0, "code_nonempty_loc": 0}
    )
    scanned = 0
    for dirpath, dirnames, filenames in os.walk(ROOT):
        dirnames[:] = [name for name in dirnames if not skip_dir(name)]
        for name in filenames:
            path = Path(dirpath) / name
            if not path.is_file() or path.is_symlink():
                continue
            if not is_text(path):
                continue
            rel = str(path.relative_to(ROOT))
            loc = nonempty_lines(path)
            key = classify(rel)
            buckets[key]["files"] += 1
            buckets[key]["nonempty_loc"] += loc
            if path.suffix in CODE_EXT:
                buckets[key]["code_files"] += 1
                buckets[key]["code_nonempty_loc"] += loc
            scanned += 1

    rows = []
    for key in sorted(buckets):
        row = {"bucket": key, **buckets[key]}
        rows.append(row)

    payload = {
        "root": str(ROOT),
        "rule": "non-empty lines of text files; skip .git, target, build, .lake, bazel-*, symlinks, binaries",
        "scanned_text_files": scanned,
        "buckets": rows,
    }
    OUT.write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8")
    with CSV.open("w", encoding="utf-8") as handle:
        handle.write("bucket,files,nonempty_loc,code_files,code_nonempty_loc\n")
        for row in rows:
            handle.write(
                f"{row['bucket']},{row['files']},{row['nonempty_loc']},"
                f"{row['code_files']},{row['code_nonempty_loc']}\n"
            )
    print(json.dumps(payload, indent=2))


if __name__ == "__main__":
    main()
