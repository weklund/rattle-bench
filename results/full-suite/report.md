# Full-suite Experiments A, B, and C

Host: CloudAgent VM. Rattle binary `/tmp/rattle-src/rattle/build/rattle` was present and matched sha256 `f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0`, so the compiler was reused. No rebuild.

Protocol: `protocol/benchmark-protocol.md`. Audit: `analysis/compiler-and-zlib-audit.md`. Raw data: `experiment-a.csv` / `experiment-a.json`, `experiment-b.csv` / `experiment-b.json`, `experiment-c.csv` / `experiment-c.json`. Scripts: `scripts/`. Binary hashes: `binary-hashes.json`. Host: `raw/host-before-a.txt`, `raw/host-after.txt`.

Gate replay: `gate-replay/bad-record.json` failed `outputs_correct` and `zlib_reproduction_tolerance` (`scripts/check_gates.py` exit 1). `gate-replay/good-record.json` passed.

Every headline number below is a median or a geometric mean of per-file medians computed from those raw files. n, p95, p99, IQR, min, max, and MAD are in the JSON summaries.

## Deviations from the pre-registered protocol

- Corpus is Silesia only: 12 files, 211938580 bytes, all `src/z_benchmark_corpus.sha256` hashes matched (`raw/silesia-hashes.json`). The 42-file held-out set, Canterbury, and 32 KiB pieces were not run. Protocol section 3 says a Silesia subset is screening, not a held-out reproduction.
- Rattle zlib drivers are unproved `build --unproved -O3 --whole-program`. `logic/assembly/README.md` says an unproved build runs the `asm fn` reference. Disassembly of all three drivers shows no `zmm` instructions.
- libdeflate 1.26 was built with GCC 13.3.0 and Clang 18.1.3, not the pinned GCC 16.2 / Clang 23.1. Flags: `-O3 -DNDEBUG -march=native -flto`. `scripts/libdeflate-driver/codec.h` adds `#include <stdbool.h>` because GCC 13.3 rejects `-std=gnu23`. No PGO.
- zlib-rs 0.6.8 (`avx512`) and miniz_oxide 0.9.1 used rustc 1.98.0 and `RUSTFLAGS=-C opt-level=3 -C target-cpu=native -C codegen-units=1 -C lto=fat -C panic=abort -C llvm-args=-enable-dfa-jump-thread`. No PGO. The Rust driver uses the same CLI shape as Anthropic's drivers and an in-process timer.
- Repeats: warmup 2, samples 10. `taskset -c 0`. THP was `madvise`. This VM has 4 vCPU and about 15.6 GiB RAM.
- Fresh zlib times are the driver's in-process clock from a one-file process. They include first-touch inside that process. They do not include `exec` wall time.
- Experiment B programs are matched `.rs` sources. Rattle treats a `.rs` file as the Rust dialect with no attribute (`docs/REFERENCE.md`). Scales: small 111 non-empty LOC, medium 2043, large 10373. Protocol also asked for a generic-heavy program, three edit kinds, proved builds, peak RSS, and `--version` startup; those lanes were not run. The user request specified the three scales and one codegen-changing edit.
- Experiment B cargo `--release` uses the crate profile `opt-level=3`, `lto=fat`, `codegen-units=1`, `panic=abort`. It does not set `target-cpu=native`. The direct rustc release lane does.
- Experiment C Rattle lane is unproved dialect `-O3 --whole-program`. Proved plain-Rattle L3 was not built. No `perf` profile run was taken, so limiters below are inferred from assembly and from which lanes moved.
- Parse and sort "unchecked" Rust sources are the same text as the checked sources. Matmul checked and `get_unchecked` sources compiled to byte-identical binaries.

## Experiment A

Warm MiB/s is the geometric mean of per-file medians of in-process driver times. Level 6. All 30240 CSV rows have `sha256_ok=True`. Compressed sizes were identical across repeats.

### Silesia whole files, warm

| Codec | encode MiB/s | decode own MiB/s | decode libdeflate-gcc stream MiB/s | compressed bytes |
|---|---:|---:|---:|---:|
| rattle-lean-zip | 90.65 | 639.59 | 636.04 | 67862256 |
| rattle-faster | 140.44 | 1151.28 | 1196.08 | 66786481 |
| rattle-assembly | 86.48 | 1169.08 | 1205.58 | 66782836 |
| zlib-rs | 61.15 | 564.80 | 543.29 | 68894702 |
| miniz_oxide | 23.49 | 325.78 | 319.25 | 68098767 |
| libdeflate-gcc | 80.23 | 758.68 | 754.13 | 67510056 |
| libdeflate-clang | 81.36 | 789.82 | 784.00 | 67510056 |

Warm decode of the common libdeflate-gcc stream, ratio to libdeflate-gcc 754.13 MiB/s: lean-zip 0.843, faster 1.586, assembly 1.599. Relative to the published held-out ratios 0.85 / 1.51 / 1.56, those Silesia ratios differ by -0.8%, +5.0%, and +2.5%. That comparison is screening only.

### Silesia whole files, fresh

| Codec | encode MiB/s | decode own MiB/s | decode libdeflate-gcc stream MiB/s |
|---|---:|---:|---:|
| rattle-lean-zip | 86.57 | 459.19 | 481.08 |
| rattle-faster | 141.08 | 739.86 | 787.42 |
| rattle-assembly | 86.05 | 749.82 | 807.13 |
| zlib-rs | 60.56 | 439.63 | 438.19 |
| miniz_oxide | 23.23 | 238.70 | 243.92 |
| libdeflate-gcc | 79.08 | 571.70 | 577.91 |
| libdeflate-clang | 79.43 | 565.58 | 590.10 |

### 4 KiB pieces

48 pieces, 4 per Silesia file, Anthropic's centered offsets. Rattle's faster encoder gives inputs of at most 32 KiB the next level's effort, so piece sizes are not a same-level comparison.

| Codec | warm encode | warm decode own | fresh encode | fresh decode own | compressed bytes |
|---|---:|---:|---:|---:|---:|
| rattle-lean-zip | 54.64 | 246.70 | 11.26 | 69.19 | 93983 |
| rattle-faster | 70.55 | 368.14 | 21.72 | 126.70 | 93185 |
| rattle-assembly | 47.46 | 368.42 | 18.77 | 129.83 | 93285 |
| zlib-rs | 56.66 | 260.25 | 21.40 | 132.00 | 95894 |
| miniz_oxide | 32.61 | 178.88 | 22.53 | 108.54 | 93668 |
| libdeflate-gcc | 83.90 | 371.76 | 77.23 | 289.65 | 93426 |
| libdeflate-clang | 86.57 | 387.79 | 78.76 | 299.29 | 93426 |

Fresh 4 KiB decode is lower for every codec than warm decode. Rattle fresh 4 KiB decode of its own streams is below libdeflate-gcc (126.70 vs 289.65 MiB/s for faster).

`rattle-assembly` unproved encode is slower than `rattle-faster` (86.48 vs 140.44 MiB/s warm whole-file). Decode is close, matching the shared decoder. The assembly variant did not run AVX-512 machine code in this unproved build.

## Experiment B

Median wall milliseconds. Cold cargo and rustc debug used opt-level 0. Incremental edit toggled `leaf::SEED`. A fresh rebuild after that edit changed Rattle stdout from `18312757968837954250` to `12298436832641554874` (`raw/edit-stdout-check.json`). After 12 toggles the recorded incremental stdout equals the original value, which is the even-toggle result. Final Rattle and cargo incremental binaries printed the same value.

| Scale | Rattle debug | cargo debug | rustc debug | Rattle O3 | cargo release | rustc release | Rattle incremental | cargo incremental |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| small | 506.42 | 117.26 | 67.86 | 566.23 | 2772.40 | 2712.28 | 17.14 | 71.89 |
| medium | 488.16 | 171.48 | 125.16 | 548.63 | 2819.31 | 2864.43 | 19.46 | 125.46 |
| large | 653.59 | 572.31 | 406.22 | 652.49 | 3080.92 | 3080.38 | 20.77 | 191.04 |

Cold debug speedup cargo/Rattle: small 0.232, medium 0.351, large 0.876. Rattle incremental medians are all under 100 ms. Cold O3 compile speedup cargo-release/Rattle: 4.90, 5.14, 4.72.

Binary sizes, bytes:

| Scale | Rattle debug | Rattle O3 | Rattle incremental | cargo debug | cargo release | rustc release |
|---|---:|---:|---:|---:|---:|---:|
| small | 83792 | 86552 | 16937328 | 4534520 | 378480 | 2035432 |
| medium | 96480 | 86592 | 16994944 | 4773704 | 378480 | 2035432 |
| large | 150984 | 128560 | 17219360 | 5814928 | 378480 | 2035432 |

## Experiment C

Kernel milliseconds, median of 10 samples after 2 warmups, pinned to CPU 0. All lanes printed the same result string for a workload.

| Workload | Rattle | Rust checked | Rust unchecked | Rattle/checked | 95% CI | Rattle/unchecked | 95% CI |
|---|---:|---:|---:|---:|---|---:|---|
| matmul n=192 | 1.1730 | 1.0770 | 1.1062 | 1.089 | 1.054–1.132 | 1.060 | 0.920–1.138 |
| prefix+search | 2.6138 | 2.6044 | 2.6177 | 1.004 | 0.991–1.010 | 0.999 | 0.990–1.014 |
| parse | 0.2216 | 0.3918 | 0.3919 | 0.566 | 0.560–0.595 | 0.565 | 0.561–0.596 |
| sort+hash | 3.3930 | 3.2751 | 3.2778 | 1.036 | 1.028–1.042 | 1.035 | 1.026–1.041 |

Rattle binaries were 136104–170000 bytes. rustc LTO binaries were about 2.07–2.17 MB.

### Assembly and root causes

Details: `asm/inspection-summary.txt` and the snippets beside it.

- Dialect Rattle keeps runtime bounds and overflow checks. The prefix, matmul, parse, and sort binaries contain `index out of bounds`. Prefix, matmul, and parse binaries contain `attempt to add with overflow`. The prefix-sum scalar tail checks the index (`asm/rattle-prefix-sum-loop.snippet.txt`). The binary-search loop compares the index with the length and branches to a fail path before the load (`asm/rattle-prefix-search.snippet.txt`).
- Checked Rust prefix search compares the index with `0x1fffff` before the load. Unchecked Rust search loads with no index compare. Those two Rust lanes still timed within 0.5% of each other, and Rattle timed within 0.4% of checked Rust. On this 8 MiB prefix array the bounds check was not the limiter.
- Matmul: rustc compiled the checked source and the `get_unchecked` source to the same sha256 `8fc8d24f24b51b156c9561863890157a480105effea0e514e212cb06d86a76d6`. The checked `main` contains no `panic_bounds_check` call. Both Rattle and Rust matmul kernels use `vmulpd` on `ymm`. Neither user `main` contains `zmm`. Rust `main` has 313 `ymm` instructions; Rattle `main` has 25. The 8.9% Rattle slowdown versus checked Rust matches a less unrolled AVX2 kernel, with a cold Rattle bounds-fail path still present. The bootstrap interval for Rattle/checked is 1.054–1.132, so the median is inside 10% and the interval crosses 1.10.
- Parse: Rattle median 0.222 ms versus Rust 0.392 ms. Rust `main` calls `format_inner` while building the text. The Rattle binary uses `heap::allocate` and its own formatter. Checked and unchecked Rust parse sources are identical, and their times match. The gap is a runtime-library difference.
- Sort+hash: Rattle is 3.6% slower than checked Rust. Both user mains have no bounds-fail call. Rattle `main` has 15 `ymm` instructions; Rust `main` has none. The sources for the checked and unchecked Rust lanes are identical, and the binaries are byte-identical.

## Files

- `scripts/zlib_corpus_bench.py`, `scripts/compile_scale_bench.py`, `scripts/runtime_bench.py`
- `scripts/generate_programs.py`, `scripts/check_gates.py`, `scripts/stats.py`, `scripts/inspect_asm.py`
- `scripts/libdeflate-driver/`, `scripts/rust-codec-driver/`
- `programs/`, `asm/*.snippet.txt`, `asm/inspection-summary.txt`, `asm/strings-bounds.txt`
- `binary-hashes.json`, `raw/silesia-hashes.json`, `raw/edit-stdout-check.json`
