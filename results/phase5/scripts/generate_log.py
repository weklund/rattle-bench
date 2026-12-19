#!/usr/bin/env python3
"""Write the deterministic 100,000-line logpulse corpus. The file is not committed."""

from __future__ import annotations

import hashlib
import sys
from pathlib import Path

SERVICES = ["checkout", "search", "cart", "billing", "auth", "notify", "inventory", "gateway"]
LEVELS = ["DEBUG", "INFO", "WARN", "ERROR"]
SEED = 20261219
LINES = 100_000


def generate(lines: int = LINES, seed: int = SEED) -> str:
    state = seed

    def rnd() -> int:
        nonlocal state
        state = (state * 6364136223846793005 + 1) & ((1 << 64) - 1)
        return state

    out = []
    for i in range(lines):
        r = rnd()
        service = SERVICES[r % 8]
        level = LEVELS[(r >> 8) % 4]
        if (r >> 16) % 17 == 0:
            level = "ERROR"
        latency = 1 + ((r >> 20) % 400)
        status = 500 if level == "ERROR" and (r >> 30) % 3 == 0 else (200 if (r >> 32) % 11 else 404)
        day = 1 + (i // 4000) % 28
        hour = (i // 200) % 24
        minute = (i // 4) % 60
        second = i % 60
        out.append(
            f"2026-04-{day:02d}T{hour:02d}:{minute:02d}:{second:02d} {level} "
            f"service={service} latency_ms={latency} status={status} msg=req-{i}"
        )
    return "\n".join(out) + "\n"


def main() -> None:
    path = Path(sys.argv[1] if len(sys.argv) > 1 else "/tmp/phase5-logpulse-100k.log")
    text = generate()
    path.write_text(text)
    digest = hashlib.sha256(text.encode()).hexdigest()
    print(f"{path} bytes={path.stat().st_size} sha256={digest}")


if __name__ == "__main__":
    main()
