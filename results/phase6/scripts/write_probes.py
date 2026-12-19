#!/usr/bin/env python3
"""Write Phase 6 probe sources into the Bazel tree and the results copy."""

from __future__ import annotations

import shutil
from pathlib import Path

BAZEL = Path("/tmp/rattle-src/rattle/phase6_audit")
COPY = Path("/workspace/results/phase6/probes")

BUILD = """# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0

load("//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "{name}",
    deps = ["//library/std"],
)
"""

PROBES = {
    "n2_01_oob_index": """#![targets("x86_64-linux")]

#[total]
fn main() -> u8 {
    let values = [1u8, 2, 3];
    values[9]
}
""",
    "n2_02_signed_overflow": """#![targets("x86_64-linux")]

#[total]
fn main() -> u8 {
    let x: i32 = 2147483647;
    let y = x + 1;
    y as u8
}
""",
    "n2_03_div_by_zero": """#![targets("x86_64-linux")]

#[total]
fn divide(a: u32, b: u32) -> u32 {
    a / b
}

#[total]
fn main() -> u8 {
    divide(1, 0) as u8
}
""",
    "n2_04_false_ensures": """#![targets("x86_64-linux")]

#[total]
fn bump(x: u8) -> u8
    ensures { result ≡ x + 1 }
{
    x
}

#[total]
fn main() -> u8 {
    bump(1)
}
""",
    "n2_06_non_termination": """#![targets("x86_64-linux")]

#[total]
fn spin() -> u8 {
    loop {}
}

#[total]
fn main() -> u8 {
    spin()
}
""",
    "n2_07_unsafe_raw_ptr": """#![targets("x86_64-linux")]

#[total]
fn main() -> u8 {
    unsafe { *(0 as *const u8) }
}
""",
    "n2_08_broken_caller_requires": """#![targets("x86_64-linux")]

#[total]
fn need(x: u8) -> u8
    requires { x ≡ 1 }
{
    x
}

#[total]
fn main() -> u8 {
    need(2)
}
""",
    "n3_01_some_limit": """#![targets("x86_64-linux")]

const LIMIT: u8 = 7;

#[total]
fn wrapped() -> Option<u8>
    ensures { elim result [ Some LIMIT ↦ ⊤ | None ↦ ⊤ ] }
{
    Some(0)
}

#[total]
fn main() -> u8 {
    match wrapped() {
        Some(value) => value,
        None => 255,
    }
}
""",
    "n3_01b_honest_limit": """#![targets("x86_64-linux")]

const LIMIT: u8 = 7;

#[total]
fn wrapped() -> Option<u8>
    ensures { result ≡ Some types.LIMIT }
{
    Some(0)
}

#[total]
fn main() -> u8 {
    match wrapped() {
        Some(value) => value,
        None => 255,
    }
}
""",
    "n4_ok": """#![targets("x86_64-linux")]

#[total]
fn bump(x: u8) -> u8
    requires { x < 255 }
    ensures { result ≡ x + 1 }
{
    x + 1
}

#[total]
fn main() -> u8
    ensures { result ≡ 42 }
{
    bump(41)
}
""",
}

HOLE_MAIN = """#![targets("x86_64-linux")]

#[total]
fn bump(x: u8) -> u8
    requires { x < 255 }
    ensures { result ≡ x + 1 }
{
    x + 1
}

#[total]
fn main() -> u8 {
    bump(41)
}
"""

HOLE_PROOF = """from RattleGenerated.Prelude use ThisTarget
mod proofs ⦃this_target : ThisTarget⦄ where

use Rattle.n2_05_proof_hole.crate.needs as needs

pub bump {𝓁} : needs.bump-needs {𝓁}
bump = ?
"""


def write_probe(name: str, source: str, proof: str | None = None) -> None:
    for root in (BAZEL, COPY):
        folder = root / name
        src = folder / "src"
        src.mkdir(parents=True, exist_ok=True)
        (folder / "BUILD.bazel").write_text(BUILD.format(name=name), encoding="utf-8")
        (src / "main.rt").write_text(source, encoding="utf-8")
        proofs = folder / "proofs"
        proofs.mkdir(parents=True, exist_ok=True)
        if proof is not None:
            (proofs / "Lib.antt").write_text(proof, encoding="utf-8")
        else:
            (proofs / "Lib.antt").write_text(
                "pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic\n",
                encoding="utf-8",
            )


def main() -> None:
    if COPY.exists():
        shutil.rmtree(COPY)
    COPY.mkdir(parents=True)
    for name, source in PROBES.items():
        write_probe(name, source)
    write_probe("n2_05_proof_hole", HOLE_MAIN, HOLE_PROOF)
    print("wrote", len(PROBES) + 1, "probes")


if __name__ == "__main__":
    main()
