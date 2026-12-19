# Phase 4: Experiments H, I, and J

Host: CloudAgent VM, 4 vCPU Intel Xeon, about 15.6 GiB RAM. Branch base is `origin/main` at `8ec23980fa302bca6a3d19b203710c2483109911`.

Reused binaries:

- Rattle compiler `/tmp/rattle-src/rattle/build/rattle` sha256 `f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0`
- `rattle-assembly-proved` sha256 `8cd9c9f6383acd2ce65a82634cf020cef479115abbe2eeae9b266d799378c823`

Tools: GCC 13.3.0, Clang 18.1.3, rustc 1.98.0 (`88d9e12ae 2026-08-18`), libisal-dev 2.31.0-0.1build1. Every Rust build used `rustup run 1.98.0` with `-C opt-level=3 -C lto=fat -C target-cpu=native -C codegen-units=1 -C panic=abort`. The cargo hash build also passed `-C embed-bitcode=yes`, because cargo's release profile sets `embed-bitcode=no`, which fat LTO rejects. Runtime benches used `taskset -c 0`, warmup 2, and 10 samples. Every lane of a workload printed the same checksum.

Headline times below are kernel medians in milliseconds. The 95% interval is a bootstrap interval of the median, seed 20261219, 10000 resamples, in `raw/median-ci95.json`. Ratio intervals are in `raw/ratio-ci95.json`. n, p95, p99, IQR, min, and max are in `raw/phase4.json`.

Gate replay: `gate-replay/bad-record.json` failed `outputs_correct`, `repeats_headline`, and `corpus_hashes`. `gate-replay/good-record.json` and `gate-replay/phase4-record.json` passed `results/full-suite/scripts/check_gates.py`. Corpus hash failures: 0. Manifest: `raw/corpus-manifest.json`.

Whole-binary `objdump` counts in `raw/phase4.json` include symbol names, so a crate named `crc32_scalar` inflated the `crc32` count. The hot-loop counts below come from the kernel `main` disassembly in `raw/hot-loop-audit.json` and from instruction-only scans in `raw/hardware-insn-counts.json`.

## Experiment H: overflow checks, slices, and proofs

### H1. 256×256 `ikj` `i32` multiply

Inputs are `i % 256` and `(i * 3) % 256`, so every product and sum stays inside `i32`. Checksum `272734617600` on every lane.

| Lane | median ms | 95% CI | p95 | `.text` bytes |
|---|---:|---:|---:|---:|
| Rattle dialect checked, `&[i32]` | 14.063 | 14.056–14.074 | 14.094 | 109392 |
| Rattle dialect checked, `&Vec<i32>` | 21.435 | 21.316–21.509 | 21.787 | 109472 |
| Rattle dialect wrapping, `&[i32]` | 1.478 | 1.472–1.486 | 1.505 | 109824 |
| Unproved native `.rt` checked | 1.277 | 1.272–1.282 | 1.288 | 109648 |
| Unproved native `.rt` wrapping | 1.284 | 1.280–1.286 | 1.314 | 109648 |
| Proved native `.rt` | 1.280 | 1.266–1.295 | 1.307 | 109648 |
| rustc release, `&[i32]` | 1.187 | 1.173–1.202 | 1.240 | 245126 |
| rustc overflow-checks, `&[i32]` | 6.208 | 6.188–6.237 | 6.264 | 244102 |
| rustc overflow-checks, `&Vec<i32>` | 6.223 | 6.193–6.241 | 6.257 | 244102 |

Dialect checked slices are 9.516× the wrapping dialect lane (95% CI 9.465–9.558) and 11.852× rustc release (95% CI 11.695–11.994). The proved native lane is 10.986× faster than the dialect checked lane (95% CI 10.852–11.107). rustc with overflow checks is 5.232× rustc release (95% CI 5.161–5.294). The dialect `&Vec<i32>` lane is 1.524× the dialect slice lane (95% CI 1.516–1.529). rustc overflow-checks slice and `&Vec` medians are 6.208 ms and 6.223 ms.

Hot `main` counts:

| Lane | `jo` | `ymm` | `xmm` | `vpmulld` | bounds branch to `out_of_bounds` |
|---|---:|---:|---:|---:|---:|
| Dialect checked `&[i32]` | 6 | 20 | 44 | 0 | 1 |
| Dialect checked `&Vec<i32>` | 8 | 20 | 44 | 0 | 1 |
| Dialect wrapping | 4 | 37 | 50 | 5 | 1 |
| Unproved native checked | 0 | 114 | 38 | 32 | 0 |
| Unproved native wrapping | 0 | 114 | 38 | 32 | 0 |
| Proved native | 0 | 114 | 38 | 32 | 0 |
| rustc release | 0 | 241 | 9 | 32 | 0 |
| rustc overflow-checks, slice | 16 | 64 | 0 | 0 | 0 |
| rustc overflow-checks, `&Vec` | 16 | 64 | 0 | 0 | 0 |

The dialect checked multiply loop is scalar: `imul`, `jo`, a bounds `jae`, `add`, `jo`. Excerpt: `asm/h1-dialect-checked-hot.txt`. The proved `main` uses `vpmulld` and `vpaddd` and has no `jo`. Excerpt: `asm/h1-proved-hot.txt`.

Proved and unproved native checked `.text` sections are both 109648 bytes and are not byte-identical. sha256 of the `objdump -s -j .text` dump is `6e56ab8a9688cdfb388c9a928e462d7ceda92b5d83589c16ab042015a0295284` for the proved binary and `a839cfad5597e67dcde4e2fc0ff43ed5c272384ff4bd63a4eda03c3e656b88f4` for the unproved native checked binary. After stripping addresses, the two `main` instruction streams are the same 672 instructions.

Proofs do buy back the dialect overflow-check penalty on this kernel: 14.063 ms falls to 1.280 ms. The same recovery is already present in the unproved native checked build at 1.277 ms. On H1, the native compiler removes the overflow branches once the kernel is written in plain `.rt`, and the proof does not change that `main` instruction stream.

### H2. Two-row Levenshtein, 2048×2048

Strings are `b'a' + (i % 7)` and `b'a' + ((i * 3 + 1) % 7)`. Distance `1755` on every lane. The proved `.rt` build closed. The row invariant bounds each stored distance by `max(row, index)`, which keeps `prev[j - 1] + cost` inside `i32` and keeps the stored minimum at most 2048.

| Lane | median ms | 95% CI | p95 | `.text` bytes |
|---|---:|---:|---:|---:|
| Rattle dialect checked, `&[u8]` | 13.114 | 13.108–13.121 | 13.123 | 114080 |
| Rattle dialect checked, `&Vec<u8>` | 13.108 | 13.098–13.164 | 13.722 | 114080 |
| Rattle dialect wrapping | 8.197 | 8.187–8.209 | 8.241 | 114576 |
| Unproved native `.rt` checked | 6.680 | 6.669–6.690 | 6.698 | 112672 |
| Proved native `.rt` | 6.697 | 6.683–6.708 | 6.717 | 112672 |
| rustc release | 13.111 | 13.105–13.124 | 13.133 | 244278 |
| rustc overflow-checks | 13.123 | 13.109–13.129 | 13.143 | 244454 |

Dialect checked is 1.600× dialect wrapping (95% CI 1.597–1.602). Dialect `&[u8]` and `&Vec<u8>` medians are 13.114 ms and 13.108 ms. rustc release and rustc overflow-checks are 13.111 ms and 13.123 ms. The proved lane matches the unproved native checked lane, 6.697 ms and 6.680 ms.

| Lane | `jo` | `ymm` | `xmm` | bounds call |
|---|---:|---:|---:|---:|
| Dialect checked `&[u8]` | 10 | 17 | 26 | 1 |
| Dialect checked `&Vec<u8>` | 10 | 17 | 26 | 1 |
| Dialect wrapping | 0 | 20 | 25 | 1 |
| Unproved native checked | 0 | 29 | 17 | 0 |
| Proved native | 0 | 29 | 17 | 0 |
| rustc release | 0 | 13 | 0 | 0 |
| rustc overflow-checks | 3 | 13 | 0 | 1 |

H2 does not show an 11× overflow-check cliff. The dialect checked lane keeps 10 `jo` instructions and is 1.600× the wrapping dialect lane. rustc overflow checks add 3 `jo` instructions and do not change the median. The proved and unproved native lanes have no `jo` in `main` and run near 6.7 ms.

## Experiment I: layout, `--whole-program`, and by-value returns

### I1. UTF-8 validator and prefix+search

UTF-8 input is 32 MiB, mixed ASCII and multibyte. Checksum `27262978`. Prefix checksum `51321103 4272634459`. The proved UTF-8 source increments the code-point count with `wrapping_add`, because the checker needed that form to discharge the `u64` increment. The count stays far below `2^64`, and the checksum matches the dialect source.

| UTF-8 lane | median ms | 95% CI | `.text` bytes | `main` address |
|---|---:|---:|---:|---|
| Rattle unproved `-O3` | 15.969 | 15.687–16.190 | 102896 | `0xf130` |
| Rattle unproved `-O3 --whole-program` | 16.036 | 16.004–16.322 | 105680 | `0x3010` |
| Proved `.rt`, whole-program off | 13.675 | 13.523–14.547 | 101792 | `0x3000` |
| Proved `.rt`, whole-program on | 15.878 | 15.639–16.102 | 104576 | `0x3000` |
| rustc release | 21.039 | 21.033–21.694 | 243798 | `0x10080` |

| prefix+search lane | median ms | 95% CI | `.text` bytes | `main` address |
|---|---:|---:|---:|---|
| Rattle unproved `-O3` | 2.519 | 2.511–2.525 | 106640 | `0xfb00` |
| Rattle unproved `-O3 --whole-program` | 2.543 | 2.531–2.552 | 109264 | `0x3010` |
| Proved `.rt` | 2.609 | 2.592–2.640 | 108208 | `0x3000` |
| rustc release | 2.536 | 2.528–2.542 | 244406 | `0x10120` |

Rattle `.text` sections are aligned to `2**12`. rustc `.text` sections are aligned to `2**4`. Proved `main` starts at a 4096-byte boundary. Unproved `main` starts at a 16-byte boundary.

On UTF-8, `--whole-program` does not speed up the unproved build: 15.969 ms without it and 16.036 ms with it. The proved-versus-unproved order changes with the flag. Without `--whole-program`, proved 13.675 ms is faster than unproved 15.969 ms. With `--whole-program`, proved 15.878 ms and unproved 16.036 ms are close, and the proved interval overlaps the unproved interval. On prefix+search, the four medians sit between 2.519 ms and 2.609 ms. `--whole-program` moves the unproved median from 2.519 ms to 2.543 ms. The proved prefix binary is the slowest of those four.

### I2. 256-byte by-value return

The record is `{ tag: u32, bytes: [u8; 256] }`. The table has 1024 records, and the loop does 2,000,000 lookups. By-value and out-param checksum `1786926400`. The small-enum checksum is `1022942656` and is compared only within that workload.

| Lane | median ms | 95% CI | min | max |
|---|---:|---:|---:|---:|
| Rattle by value | 12.367 | 12.297–12.394 | 12.253 | 12.426 |
| rustc by value | 7.080 | 7.022–10.197 | 6.995 | 10.343 |
| Rattle out-param | 8.680 | 8.663–8.690 | 8.648 | 9.063 |
| rustc out-param | 8.593 | 7.078–10.032 | 7.020 | 10.056 |
| Rattle small enum | 0.966 | 0.963–0.990 | 0.963 | 1.000 |
| rustc small enum | 1.051 | 1.049–1.067 | 1.048 | 1.087 |

Rattle by-value is 1.747× the rustc by-value median (95% CI 1.211–1.761). The wide interval comes from a bimodal rustc sample: six samples near 7.0 ms and four near 10.2 ms. Rattle by-value is 1.425× Rattle out-param (95% CI 1.416–1.429). Neither `main` calls `memcpy`. Both copy the record with `vmovups`. Rattle by-value `main` has 82 `vmovups` instructions and Rattle out-param `main` has 74. The measured by-value gap is 1.747× on the medians, and rustc's by-value median is faster than its out-param median.

## Experiment J: hash kernels and ISA-L

### J1. `crc32` and `sha256`

Search of Rattle `library/` and `examples/` found `asm fn` kernels in the zlib and ray-tracer examples, and no `crc32` or `sha256` std or example kernel. The Rattle lanes are the scalar sources in `programs/j1/`.

CRC buffer: 64 MiB. Checksum `3934261170`. SHA-256 buffer: 32 MiB. Digest `245e4be432961dc68bda4234abed2f922aff97629469db646108ef964b651491`. Hardware lanes use `crc32fast` 1.5.6 and `sha2` 0.10.9.

| Lane | median ms | 95% CI |
|---|---:|---:|
| Rattle scalar CRC | 700.719 | 700.670–702.783 |
| rustc scalar CRC | 368.686 | 368.215–369.390 |
| `crc32fast` `target-cpu=native` | 2.478 | 2.466–2.483 |
| `crc32fast` `x86-64-v3` | 2.464 | 2.456–2.477 |
| Rattle scalar SHA-256 | 123.401 | 122.930–123.737 |
| rustc scalar SHA-256 | 259.196 | 258.834–260.422 |
| `sha2` `target-cpu=native` | 21.567 | 21.558–21.589 |
| `sha2` `x86-64-v3` | 21.583 | 21.579–21.594 |

Rattle scalar CRC is 282.786× `crc32fast` native (95% CI 282.208–284.191). Rattle scalar SHA-256 is 5.722× `sha2` native (95% CI 5.699–5.738).

Instruction scan of the finished binaries:

| Binary | `crc32` instructions | `vpclmul*` | `sha256rnds2` |
|---|---:|---:|---:|
| Rattle scalar CRC | 0 | 0 | 0 |
| rustc scalar CRC | 0 | 0 | 0 |
| Rattle scalar SHA-256 | 0 | 0 | 0 |
| rustc scalar SHA-256 | 0 | 0 | 0 |
| hash crate, native | 0 | 117 | 64 |
| hash crate, `x86-64-v3` | 0 | 121 | 32 |

The hardware CRC path on this CPU folds with `vpclmullqlqdq` and `vpclmulhqhqdq`. No `crc32q` instruction is present. The hardware SHA-256 path uses `sha256rnds2`. Rattle CRC is the bit loop with `shr`, `and $0xedb88320`, and `xor`. Excerpts: `asm/j1-rattle-crc-hot.txt` and `asm/j1-hardware-hot.txt`. rustc scalar CRC is also free of `crc32` instructions and is about twice as fast as the Rattle bit loop. rustc scalar SHA-256 is slower than the Rattle scalar SHA-256 and does not emit `sha256rnds2`.

### J2. ISA-L zlib

`libisal-dev` 2.31.0-0.1build1 installed from apt. The driver is `scripts/isal_driver.c`, linked with `-lisal`. ISA-L deflate levels are 0 through 3, so ISA-L encode uses level 3. The other codecs encode at level 6. Decode uses one common libdeflate-clang level-6 stream per file. Round trips of every codec's own stream and of the common stream matched. Mismatches: 0.

Silesia, 12 files. Geometric mean of per-file median MiB/s:

| Codec | encode level | warm encode MiB/s | warm decode MiB/s | compressed bytes |
|---|---:|---:|---:|---:|
| ISA-L | 3 | 316.18 | 689.22 | 75085187 |
| rattle-assembly-proved | 6 | 158.88 | 1260.77 | 66782836 |
| rattle-faster | 6 | 144.10 | 1228.52 | 66786481 |
| libdeflate-clang | 6 | 81.30 | 786.78 | 67510056 |
| zlib-rs | 6 | 61.23 | 540.77 | 68894702 |

Held-out, 13 files:

| Codec | encode level | warm encode MiB/s | warm decode MiB/s | compressed bytes |
|---|---:|---:|---:|---:|
| ISA-L | 3 | 344.93 | 1172.45 | 39795924 |
| rattle-assembly-proved | 6 | 174.36 | 1915.19 | 35573354 |
| rattle-faster | 6 | 174.20 | 1845.62 | 35563658 |
| libdeflate-clang | 6 | 103.57 | 1378.32 | 36422443 |
| zlib-rs | 6 | 77.48 | 955.87 | 37461989 |

Most compressible files, decode MiB/s of the common libdeflate stream, and encode MiB/s of each codec's own level:

| File | ISA-L decode | rattle-assembly-proved decode | ISA-L encode L3 | rattle-assembly-proved encode L6 | ISA-L bytes | rattle bytes |
|---|---:|---:|---:|---:|---:|---:|
| silesia `nci` | 1756.8 | 2405.4 | 375.3 | 193.2 | 3909669 | 3013549 |
| silesia `xml` | 1445.9 | 2413.8 | 343.5 | 195.5 | 914394 | 676633 |
| held-out `text-generated.txt` | 2448.0 | 3406.3 | 453.7 | 235.7 | 680481 | 360220 |
| held-out `logs-app.log` | 2664.1 | 3755.9 | 355.2 | 186.6 | 1380233 | 1087330 |

On these files, and on both corpus geomeans, rattle-assembly-proved decode of the common stream is faster than ISA-L. ISA-L level-3 encode is faster than the level-6 encoders and produces a larger stream. Per-file medians are in `raw/phase4.json`.

## Files

- `scripts/run_phase4.py`, `scripts/stats.py`, `scripts/isal_driver.c`, `scripts/rust-hash/`
- `programs/` sources and proofs
- `raw/phase4.csv`, `raw/phase4.json`, `raw/binary-hashes.txt`, `raw/hot-loop-audit.json`, `raw/median-ci95.json`, `raw/ratio-ci95.json`, `raw/hardware-insn-counts.json`, `raw/corpus-manifest.json`
- `asm/` kernel disassembly and excerpts
- `logs/` build and proof logs
