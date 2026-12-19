#!/usr/bin/env python3
"""Count bounds-check, panic, and overflow sites in D2 hot functions.

Rust LTO leaves the crate entry as `main` and the user program as `*4main4main`.
Rattle -O3 inlines the kernels into `prefix::main`, `sort_hash::main`,
`sorthash::main`, and `matmul::main`.
"""

from __future__ import annotations

import json
import re
import subprocess
from pathlib import Path

BIN = Path("/tmp/phase3a-bin")
OUT = Path("/workspace/results/phase3a/asm")
RAW = Path("/workspace/results/phase3a/raw")

PANIC_MARKERS = (
    "panic_bounds_check",
    "panic_fmt",
    "panic_const",
    "_panic",
    "_input_bounds",
    "index out of bounds",
)


def disasm(binary: Path) -> list[str]:
    text = subprocess.check_output(
        ["objdump", "-d", "--no-show-raw-insn", str(binary)], text=True, errors="replace"
    )
    return text.splitlines()


def functions(lines: list[str]) -> dict[str, list[str]]:
    starts = []
    for i, line in enumerate(lines):
        if re.match(r"^[0-9a-f]+ <.+>:$", line):
            starts.append(i)
    bodies = {}
    for idx, start in enumerate(starts):
        end = starts[idx + 1] if idx + 1 < len(starts) else len(lines)
        header = lines[start]
        bodies[header] = lines[start:end]
    return bodies


def pick(bodies: dict[str, list[str]], pred) -> tuple[str, list[str]]:
    hits = [(name, body) for name, body in bodies.items() if pred(name)]
    if len(hits) != 1:
        raise RuntimeError(f"expected one function, got {[h[0] for h in hits]}")
    return hits[0]


def addr_of(line: str) -> int | None:
    match = re.match(r"\s*([0-9a-f]+):", line)
    return int(match.group(1), 16) if match else None


def branch_target(line: str) -> int | None:
    match = re.search(r"\b(?:j[a-z]+|call)\s+([0-9a-f]+)\b", line)
    return int(match.group(1), 16) if match else None


def audit(body: list[str]) -> dict:
    by_addr = {}
    for line in body:
        addr = addr_of(line)
        if addr is not None:
            by_addr[addr] = line

    def reaches_panic(target: int) -> bool:
        # A bounds check is a branch to a short block that calls a panic helper.
        seen = 0
        addr = target
        while addr in by_addr and seen < 8:
            line = by_addr[addr]
            # Bounds checks land on panic_bounds_check or Rattle _input_bounds/_panic.
            # panic_fmt and allocation ud2 are not array-bounds checks.
            if "panic_bounds_check" in line or "_input_bounds" in line or re.search(r"<_panic>", line):
                return True
            if re.search(r"\b(ret|jmp)\b", line) and "panic" not in line:
                return False
            addr += 1
            # objdump addresses are not contiguous by 1; walk the next recorded lines.
            later = [a for a in by_addr if a > addr_of(line)]
            if not later:
                return False
            addr = min(later)
            seen += 1
        return False

    bounds_branches = []
    overflow_branches = []
    panic_calls = []
    stack_overflow = []
    for line in body:
        if re.search(r"\bcall\b", line) and any(marker in line for marker in PANIC_MARKERS):
            panic_calls.append(line.strip())
        if re.search(r"\bjo\b", line):
            overflow_branches.append(line.strip())
        if "<_overflow>" in line:
            stack_overflow.append(line.strip())
        # Conditional branches only. A later jmp to ud2 is the panic tail, not a check.
        if re.search(r"\bj(?!mp)[a-z]+\b", line):
            target = branch_target(line)
            if target is not None and reaches_panic(target):
                bounds_branches.append(line.strip())
            if "<_input_bounds>" in line or "<_panic>" in line:
                if line.strip() not in bounds_branches:
                    bounds_branches.append(line.strip())
    return {
        "instructions": sum(1 for line in body if addr_of(line) is not None),
        "bounds_check_branches": len(bounds_branches),
        "panic_calls": len(panic_calls),
        "panic_bounds_check_calls": sum(1 for line in panic_calls if "panic_bounds_check" in line),
        "jo_overflow_checks": len(overflow_branches),
        "stack_overflow_checks": len(stack_overflow),
        "ud2": sum(1 for line in body if re.search(r"\bud2\b", line)),
        "bounds_check_branch_lines": bounds_branches,
        "panic_call_lines": panic_calls,
        "jo_lines": overflow_branches,
        "stack_overflow_lines": stack_overflow,
    }


def rust_user_main(bodies: dict[str, list[str]]) -> tuple[str, list[str]]:
    return pick(bodies, lambda name: name.endswith("4main4main>:"))


def rattle_main(bodies: dict[str, list[str]], symbol: str) -> tuple[str, list[str]]:
    return pick(bodies, lambda name: name.endswith(f"<{symbol}>:"))


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    targets = {
        "matmul": {
            "rattle_unproved": (BIN / "d2-matmul-unproved-o3", "rattle", "matmul::main"),
            "rust_checked": (BIN / "d2-matmul-rust-checked", "rust", None),
            "rust_unchecked": (BIN / "d2-matmul-rust-unchecked", "rust", None),
        },
        "prefix": {
            "rattle_proved": (BIN / "d2-prefix-proved-o3", "rattle", "prefix::main"),
            "rattle_unproved": (BIN / "d2-prefix-unproved-o3", "rattle", "prefix::main"),
            "rust_checked": (BIN / "d2-prefix-rust-checked", "rust", None),
            "rust_unchecked": (BIN / "d2-prefix-rust-unchecked", "rust", None),
        },
        "sort_hash": {
            "rattle_proved": (BIN / "d2-sort_hash-proved-o3", "rattle", "sort_hash::main"),
            "rattle_unproved": (BIN / "d2-sort_hash-unproved-o3", "rattle", "sorthash::main"),
            "rust_checked": (BIN / "d2-sort_hash-rust-checked", "rust", None),
            "rust_unchecked": (BIN / "d2-sort_hash-rust-unchecked", "rust", None),
        },
    }
    report = {
        "method": (
            "Hot function is the inlined Rattle main or the Rust user main. "
            "A bounds-check branch is a conditional jump whose target reaches a panic helper "
            "within a few instructions, or a jump to _panic or _input_bounds. "
            "jo counts integer overflow checks. Rattle <_overflow> is the stack check, counted separately. "
            "rustc 1.98.0 release builds leave overflow-checks off, matching the requested flags."
        )
    }
    for kernel, lanes in targets.items():
        report[kernel] = {}
        for lane, (binary, kind, symbol) in lanes.items():
            bodies = functions(disasm(binary))
            if kind == "rust":
                name, body = rust_user_main(bodies)
            else:
                name, body = rattle_main(bodies, symbol)
            dest = OUT / f"d2-{kernel}-{lane}-hot.objdump.txt"
            dest.write_text("\n".join(body) + "\n")
            info = audit(body)
            info["symbol"] = name
            info["binary"] = str(binary)
            report[kernel][lane] = info
            if kernel == "sort_hash":
                if kind == "rust":
                    sort_name, sort_body = pick(
                        bodies, lambda header: "7ipnsorty" in header
                    )
                else:
                    sort_name, sort_body = pick(
                        bodies, lambda header: "core::slice::sort::unstable::quicksort" in header
                    )
                sort_info = audit(sort_body)
                sort_info["symbol"] = sort_name
                report[kernel][lane]["sort_hot"] = sort_info
                (OUT / f"d2-{kernel}-{lane}-sort.objdump.txt").write_text("\n".join(sort_body) + "\n")
            # Short excerpt: first bounds-check branch, else the first backward loop branch.
            excerpt = []
            lines = body
            anchor = None
            for i, line in enumerate(lines):
                if line.strip() in info["bounds_check_branch_lines"]:
                    anchor = i
                    break
            if anchor is None:
                for i, line in enumerate(lines):
                    if re.search(r"\b(jne|jb|jae)\b", line):
                        anchor = i
                        break
            if anchor is not None:
                excerpt = lines[max(0, anchor - 8) : anchor + 6]
            (OUT / f"d2-{kernel}-{lane}-hot.snippet.txt").write_text(
                "\n".join(excerpt) + ("\n" if excerpt else "(no branch window)\n")
            )
    (RAW / "experiment-d2-asm.json").write_text(json.dumps(report, indent=2) + "\n")
    brief = {}
    for kernel, lanes in report.items():
        if kernel == "method":
            continue
        brief[kernel] = {
            lane: {
                "instructions": info["instructions"],
                "bounds_check_branches": info["bounds_check_branches"],
                "panic_calls": info["panic_calls"],
                "panic_bounds_check_calls": info["panic_bounds_check_calls"],
                "sort_bounds_check_branches": info.get("sort_hot", {}).get("bounds_check_branches"),
                "sort_panic_bounds_check_calls": info.get("sort_hot", {}).get("panic_bounds_check_calls"),
                "sort_jo_overflow_checks": info.get("sort_hot", {}).get("jo_overflow_checks"),
                "jo_overflow_checks": info["jo_overflow_checks"],
                "stack_overflow_checks": info["stack_overflow_checks"],
            }
            for lane, info in lanes.items()
        }
    print(json.dumps(brief, indent=2))


if __name__ == "__main__":
    main()
