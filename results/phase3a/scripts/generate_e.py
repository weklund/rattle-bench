#!/usr/bin/env python3
"""Extend the Experiment B matched multi-module generator to 25k, 50k, and 100k LOC."""

from __future__ import annotations

import json
from pathlib import Path

ROOT = Path("/workspace/results/phase3a/programs/e")

# Same module body and leaf edit as results/full-suite/scripts/generate_programs.py.
# Scales chosen so non-empty LOC lands on 25000, 50000, and 100000.
SCALES = (
    ("k25", 96, 36),
    ("k50", 193, 36),
    ("k100", 386, 36),
)


def write(path: Path, text: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)


def loc(text: str) -> int:
    return sum(1 for line in text.splitlines() if line.strip())


def module_body(mod_index: int, n_fns: int, salt: int) -> str:
    lines = [
        f"pub fn mix_{mod_index}(mut acc: u64) -> u64 {{",
        f"    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add({salt});",
    ]
    for i in range(n_fns):
        lines.append(f"    acc = helper_{mod_index}_{i}(acc);")
        lines.append(
            f"    acc = acc.rotate_left({(i % 31) + 1}).wrapping_add(acc ^ {1000 + mod_index * 17 + i});"
        )
    lines.append("    acc")
    lines.append("}")
    lines.append("")
    for i in range(n_fns):
        lines.extend(
            [
                f"pub fn helper_{mod_index}_{i}(x: u64) -> u64 {{",
                f"    let y = x.wrapping_mul({3 + (i % 11)}).wrapping_add({mod_index + i});",
                f"    let z = y.rotate_right({(i % 15) + 1}) ^ x;",
                f"    z.wrapping_add(y ^ {mod_index * 31 + i})",
                "}",
                "",
            ]
        )
    return "\n".join(lines)


def write_scale(name: str, n_mods: int, fns_per_mod: int) -> dict:
    base = ROOT / name
    rattle = base / "rattle"
    rust = base / "rust"
    main_lines = [
        f"// matched compile program {name}",
        "mod leaf;",
    ]
    for i in range(n_mods):
        main_lines.append(f"mod m{i};")
    main_lines += [
        "",
        "fn checksum() -> u64 {",
        "    let mut acc = leaf::tweak(leaf::SEED);",
    ]
    for i in range(n_mods):
        main_lines.append(f"    acc = m{i}::mix_{i}(acc);")
        main_lines.append(f"    acc = acc.wrapping_add(m{i}::helper_{i}_0(acc));")
    main_lines += [
        "    acc",
        "}",
        "",
        "fn main() {",
        '    println!("{}", checksum());',
        "}",
        "",
    ]
    main = "\n".join(main_lines)
    leaf = (
        "pub const SEED: u64 = 0x1234_5678_9ABC_DEF0;\n\n"
        "pub fn tweak(x: u64) -> u64 {\n"
        "    x.wrapping_add(SEED)\n"
        "}\n"
    )
    write(rattle / "main.rs", main)
    write(rust / "src" / "main.rs", main)
    write(rattle / "leaf.rs", leaf)
    write(rust / "src" / "leaf.rs", leaf)
    total = loc(main) + loc(leaf)
    for i in range(n_mods):
        body = module_body(i, fns_per_mod, 17 + i)
        write(rattle / f"m{i}.rs", body)
        write(rust / "src" / f"m{i}.rs", body)
        total += loc(body)
    cargo = f"""[package]
name = "{name}"
version = "0.1.0"
edition = "2021"

[profile.dev]
opt-level = 0
debug = true

[profile.release]
opt-level = 3
lto = "fat"
codegen-units = 1
panic = "abort"
"""
    write(rust / "Cargo.toml", cargo)
    return {"name": name, "modules": n_mods, "fns_per_mod": fns_per_mod, "loc": total}


def main() -> None:
    scales = [write_scale(name, mods, fns) for name, mods, fns in SCALES]
    out = Path("/workspace/results/phase3a/raw/experiment-e-scales.json")
    out.write_text(json.dumps(scales, indent=2) + "\n")
    print(json.dumps(scales, indent=2))


if __name__ == "__main__":
    main()
