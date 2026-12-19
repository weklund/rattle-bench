#!/usr/bin/env python3
"""Build a local held-out zlib corpus that does not include Silesia."""

from __future__ import annotations

import hashlib
import json
import os
import shutil
from pathlib import Path

OUT = Path("/tmp/phase3b-heldout")
MANIFEST = Path("/workspace/results/phase3b/raw/heldout-manifest.json")
SILESIA = Path("/tmp/bench-corpus/silesia")
TARGET = 10 * 1024 * 1024


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def write(name: str, data: bytes, kind: str, origin: str) -> dict:
    path = OUT / name
    path.write_bytes(data)
    return {
        "name": name,
        "kind": kind,
        "origin": origin,
        "bytes": len(data),
        "sha256": sha256_bytes(data),
    }


def xorshift(n: int, seed: int) -> bytes:
    out = bytearray(n)
    x = seed & 0xFFFFFFFFFFFFFFFF
    for i in range(n):
        x ^= (x << 13) & 0xFFFFFFFFFFFFFFFF
        x ^= x >> 7
        x ^= (x << 17) & 0xFFFFFFFFFFFFFFFF
        out[i] = x & 0xFF
    return bytes(out)


def repeat_to(seed: bytes, n: int) -> bytes:
    if not seed:
        raise ValueError("empty seed")
    return (seed * ((n // len(seed)) + 1))[:n]


def concat_files(paths: list[Path], limit: int) -> tuple[bytes, list[str]]:
    chunks = []
    used = []
    total = 0
    for path in paths:
        data = path.read_bytes()
        if not data:
            continue
        chunks.append(data)
        used.append(str(path))
        total += len(data)
        if total >= limit:
            break
    blob = b"".join(chunks)[:limit]
    return blob, used


def main() -> None:
    if OUT.exists():
        shutil.rmtree(OUT)
    OUT.mkdir(parents=True)
    rows = []

    rows.append(
        write(
            "elf-libc.so.6",
            Path("/lib/x86_64-linux-gnu/libc.so.6").read_bytes(),
            "elf",
            "/lib/x86_64-linux-gnu/libc.so.6",
        )
    )
    rows.append(write("elf-gcc-13", Path("/usr/bin/gcc-13").read_bytes(), "elf", "/usr/bin/gcc-13"))
    rows.append(
        write(
            "elf-rustc",
            Path("/usr/local/rustup/toolchains/1.98.0-x86_64-unknown-linux-gnu/bin/rustc").read_bytes(),
            "elf",
            "rustc 1.98.0 binary",
        )
    )

    elfs = []
    for folder in (Path("/usr/bin"), Path("/usr/lib/llvm-18/bin")):
        if folder.exists():
            for path in sorted(folder.iterdir()):
                if path.is_file() and os.access(path, os.X_OK) and path.stat().st_size > 200_000:
                    elfs.append(path)
    blob, used = concat_files(elfs, 16 * 1024 * 1024)
    rows.append(write("elf-system-bundle.bin", blob, "elf", "concatenated system ELFs: " + ",".join(used[:12])))

    sources = sorted(Path("/tmp/rattle-src/rattle/compiler").rglob("*.rt"))
    blob, used = concat_files(sources, 16 * 1024 * 1024)
    rows.append(write("source-rattle-compiler.rt", blob, "source", "concatenated rattle compiler .rt files"))

    # Deterministic text, JSON, XML, CSV, and logs. None of these bytes come from Silesia.
    words = [f"token{i:04d}" for i in range(256)]
    prose = []
    prose_len = 0
    x = 1
    while prose_len < TARGET:
        x = (x * 1103515245 + 12345) & 0x7FFFFFFF
        piece = words[x % len(words)] + ("." if x % 17 == 0 else " ")
        prose.append(piece)
        prose_len += len(piece)
        if x % 23 == 0:
            prose.append("\n")
            prose_len += 1
    rows.append(write("text-generated.txt", "".join(prose).encode()[:TARGET], "text", "deterministic word stream"))

    json_parts = ["[\n"]
    json_len = 2
    i = 0
    while json_len < TARGET:
        piece = f'  {{"id":{i},"name":"item-{i % 997}","ok":{str(i % 2 == 0).lower()},"score":{(i * 17) % 1000}}},\n'
        json_parts.append(piece)
        json_len += len(piece)
        i += 1
    json_parts.append('  {"id":-1}\n]\n')
    rows.append(write("json-records.json", "".join(json_parts).encode()[:TARGET], "json", "deterministic JSON records"))

    xml_parts = ["<rows>\n"]
    xml_len = len(xml_parts[0])
    i = 0
    while xml_len < TARGET:
        piece = f'  <row id="{i}"><name>item-{i % 991}</name><n>{(i * 13) % 500}</n></row>\n'
        xml_parts.append(piece)
        xml_len += len(piece)
        i += 1
    xml_parts.append("</rows>\n")
    rows.append(write("xml-records.xml", "".join(xml_parts).encode()[:TARGET], "xml", "deterministic XML records"))

    csv_parts = ["id,name,score,flag\n"]
    csv_len = len(csv_parts[0])
    i = 0
    while csv_len < TARGET:
        piece = f"{i},item-{i % 983},{(i * 19) % 10000},{i % 2}\n"
        csv_parts.append(piece)
        csv_len += len(piece)
        i += 1
    rows.append(write("csv-metrics.csv", "".join(csv_parts).encode()[:TARGET], "csv", "deterministic CSV rows"))

    log_parts = []
    log_len = 0
    i = 0
    while log_len < TARGET:
        piece = (
            f"2026-12-19T00:00:{i % 60:02d}Z level={'INFO' if i % 5 else 'WARN'} worker={i % 8} msg=event-{i % 4096} code={(i * 7) % 1000}\n"
        )
        log_parts.append(piece)
        log_len += len(piece)
        i += 1
    rows.append(write("logs-app.log", "".join(log_parts).encode()[:TARGET], "log", "deterministic log lines"))

    rows.append(write("random-xorshift.bin", xorshift(TARGET, 0xC0FFEE1234), "incompressible", "xorshift64"))

    mixed = bytearray()
    block = 4096
    rnd = xorshift(TARGET, 99)
    text = repeat_to(b"compressible-block-", TARGET)
    while len(mixed) < TARGET:
        if (len(mixed) // block) % 2 == 0:
            mixed.extend(text[len(mixed) : len(mixed) + block])
        else:
            mixed.extend(rnd[len(mixed) : len(mixed) + block])
    rows.append(write("mixed-blocks.bin", bytes(mixed[:TARGET]), "mixed", "alternating text and xorshift blocks"))

    html_parts = ["<html><body>\n"]
    html_len = len(html_parts[0])
    i = 0
    while html_len < TARGET:
        piece = f"<p class=\"c{i % 11}\">paragraph {i} value {(i * 29) % 10007}</p>\n"
        html_parts.append(piece)
        html_len += len(piece)
        i += 1
    html_parts.append("</body></html>\n")
    rows.append(write("html-pages.html", "".join(html_parts).encode()[:TARGET], "html", "deterministic HTML"))

    silesia_hashes = {sha256_file(p) for p in SILESIA.iterdir() if p.is_file()}
    overlap = [r["name"] for r in rows if r["sha256"] in silesia_hashes]
    total = sum(r["bytes"] for r in rows)
    manifest = {
        "corpus": str(OUT),
        "files": len(rows),
        "bytes": total,
        "silesia_hash_overlap": overlap,
        "note": (
            "Local held-out corpus. Not Silesia and not Anthropic's 42-file held-out set. "
            "Anthropic's list is recorded in raw/anthropic-held-out-list.txt and was inspected, not downloaded."
        ),
        "entries": rows,
    }
    if overlap:
        raise SystemExit(f"held-out corpus overlaps Silesia: {overlap}")
    if len(rows) < 12 or total < 100 * 1024 * 1024:
        raise SystemExit(f"corpus too small: {len(rows)} files, {total} bytes")
    MANIFEST.write_text(json.dumps(manifest, indent=2) + "\n")
    print(json.dumps({"files": len(rows), "bytes": total, "overlap": overlap}, indent=2))


if __name__ == "__main__":
    main()
