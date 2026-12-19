#!/usr/bin/env python3
"""Disassemble hot loops for Experiment C and zlib assembly drivers."""

from __future__ import annotations

import subprocess
from pathlib import Path

OUT = Path("/workspace/results/full-suite/asm")
BIN = Path("/tmp/full-suite-bin")


def dump(binary: Path, dest: Path) -> str:
    text = subprocess.check_output(["objdump", "-d", "--no-show-raw-insn", str(binary)], text=True, errors="replace")
    dest.write_text(text)
    return text


def snippet(text: str, needles: list[str], window: int = 40) -> str:
    lines = text.splitlines()
    hits = []
    for i, line in enumerate(lines):
        if any(n in line for n in needles):
            start = max(0, i - 2)
            end = min(len(lines), i + window)
            hits.append("\n".join(lines[start:end]))
            if len(hits) >= 3:
                break
    return "\n\n----\n\n".join(hits) if hits else "(no matching symbol)\n"


def flags(text: str) -> dict:
    return {
        "ud2_count": text.count("\tud2") + text.count(" ud2"),
        "panic_or_bounds_strings": sum(text.count(s) for s in ("index out of bounds", "panicked", "slice index")),
        "has_avx512_zmm": "zmm" in text,
        "has_avx2_ymm": "ymm" in text,
    }


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    report = []
    targets = {
        "rattle-prefix": BIN / "rattle-prefix",
        "rust-prefix": BIN / "rust-prefix",
        "rust-prefix_unchecked": BIN / "rust-prefix_unchecked",
        "rattle-matmul": BIN / "rattle-matmul",
        "rust-matmul": BIN / "rust-matmul",
        "rust-matmul_unchecked": BIN / "rust-matmul_unchecked",
        "rattle-assembly-zlib": BIN / "rattle-assembly",
        "rattle-faster-zlib": BIN / "rattle-faster",
        "rattle-lean-zip-zlib": BIN / "rattle-lean-zip",
    }
    for name, binary in targets.items():
        if not binary.exists():
            report.append(f"# {name}\nmissing {binary}\n")
            continue
        text = dump(binary, OUT / f"{name}.objdump.txt")
        info = flags(text)
        needles = ["prefix", "search", "kernel", "main"]
        snip = snippet(text, needles)
        (OUT / f"{name}.snippet.txt").write_text(snip)
        report.append(f"# {name}\nsha binary {binary}\n{info}\n")
    (OUT / "inspection-summary.txt").write_text("\n".join(report))
    print("wrote", OUT)


if __name__ == "__main__":
    main()
