# Rattle vs Rust Benchmark Suite

![Rattle vs. Rust Benchmark Scorecard](assets/rattle-vs-rust-scorecard.png)

Independent, reproducible 13-experiment empirical evaluation (Experiments A through M) of Anthropic's systems programming language [Rattle](https://github.com/anthropics/rattle) (`3237c149`) against pinned `rustc 1.98.0` (`88d9e12ae`), `libdeflate 1.26`, `zlib-rs 0.6.8`, and Intel `ISA-L 2.31.0`.

Every benchmark run is pinned to CPU core 0 (except multi-threaded scaling), uses 2 warmups and 10 timed runs, verifies byte-for-byte output integrity, and includes raw CSV/JSON logs and disassembly audits.

## Headline Findings

| Area | Experiment | Measured Result |
|---|---|---|
| **Compile speed (100k LOC)** | B, E | Rattle cold debug **564.7 ms** vs Cargo **4,086.4 ms** (**7.24x**); cold O3 **809.5 ms** vs Cargo fat LTO **6,645.7 ms** (**8.21x**); incremental **49.0 ms** vs **1,353.0 ms** (**27.6x**) |
| **Verified zlib (unseen 121 MiB)** | A, D1, F1, J2 | Proved `rattle-assembly` (261 AVX-512 `zmm` insns) warm decode **1,915 MiB/s** vs `libdeflate` **1,378** (**1.39x**), Intel `ISA-L` **1,173** (**1.63x**), `zlib-rs` **956** (**2.00x**); encode **174** vs PGO `libdeflate` **105 MiB/s** (**1.65x**) |
| **Tiny 4 KiB first-call audit** | F2 | Rattle wins whole-process time (0.65 vs 0.98 ms) and RAM (2.0 vs 3.8 MB); call-1 table alloc costs ~37 us, and call 2 (7.8 us) beats `libdeflate` (9.8 us) |
| **Proved native `.rt` kernels** | D2 | Proof removes bounds branches (0 vs 4 in Rust checked) with identical runtime to unproved, but Bazel incremental proofs jump to ~1.5 s vs ~2 ms unproved |
| **Integer overflow-check cliff** | H1, H2 | Rust-dialect checked `i32` matmul stays scalar (**14.06 ms** slices, **21.44 ms** `&Vec`) vs native `.rt` **1.28 ms** (**11.0x faster**, 32 `vpmulld`) and `rustc` **1.19 ms** |
| **Code layout & large returns** | I1, I2 | `--whole-program` shifts UTF-8 scan by 16% (13.68 vs 15.88 ms); 256-byte by-value return is 1.75x slower in Rattle (12.37 vs 7.08 ms), fixed by an out-param (8.68 vs 8.59 ms) |
| **Memory, cache & threads** | G1, G2, G3 | 4M small `Vec` allocations are **33.9x slower** (22.44 vs 0.66 ms); L3 pointer chase ties; 4-core `std::thread` scales at **99.0%** |
| **Hardware intrinsics** | J1 | No std CRC/SHA intrinsics: scalar CRC32 is **283x slower** than `crc32fast`; scalar SHA-256 is **5.7x slower** than `sha2` (though 2.1x faster than `rustc` scalar) |
| **Language primitives (24 probes)** | K | **22/24 pass** on `rustc`, Rattle `.rs`, and native `.rt` (including real borrow checking, traits, `async`, `macro_rules!`). Fails: `catch_unwind` (stub, aborts SIGILL) and `extern "C"` (needs `--image` link) |
| **613-line Rust CLI rewrite** | L | Unmodified 4-module `logpulse` CLI compiled with **0 edits**, ran **1.45x faster** than `rustc` (29.9 vs 43.3 ms), and shrank **8.7x** (262 KB vs 2.27 MB). Proving in Bazel failed on 11 functions (10 left after auto-tactic) |
| **Formal proof & soundness audit** | N | Prover rejected **8/8** bugs/cheats (`--unproved` compiled all 8); real proved binaries use **0 custom axioms**. Trusted frontend is **787k LOC** (larger than 432k backend source) with **69** known silent-miscompile cases and **8** open AnTT soundness holes |
| **Tooling & safety** | M | No Cargo/crates.io, no LSP/IDE, no linter, no DWARF debug info or backtraces, Linux `x86_64` only. Unproved native `.rt` silently returns `0` on out-of-bounds array indexing |

## Visual Charts

| Compile Speed Scaling | Four-Language Zlib Showdown |
|---|---|
| ![Compile Speed Scaling](assets/chart-compile-scaling.png) | ![Four-Language Zlib Showdown](assets/chart-zlib-languages.png) |

| Runtime Showdown (11 Workloads) | Inside the 11x Integer Math Cliff |
|---|---|
| ![Runtime Showdown](assets/chart-runtime-showdown.png) | ![Inside the 11x Integer Math Cliff](assets/chart-overflow-cliff.png) |

## Reports & Raw Artifacts

- [Claim Audit](claim-audit.md) — line-by-line audit of Anthropic's published Rattle claims
- [Phase 2 Report (Experiments A, B, C)](results/full-suite/report.md) — Silesia zlib, 111–10k LOC compile curve, baseline kernels
- [Phase 3A Report (Experiments D1, D2, E)](results/phase3a/report.md) — Proved AVX-512 zlib, proved native `.rt` kernels, 100k LOC compile curve
- [Phase 3B Report (Experiments F1, F2, G)](results/phase3b/report.md) — Unseen 121 MiB held-out corpus + PGO, 4 KiB startup audit, heap/chase/threads
- [Phase 4 Report (Experiments H, I, J)](results/phase4/report.md) — Integer overflow cliff, code layout & large returns, CRC32/SHA-256 & Intel ISA-L
- [Phase 5 Report (Experiments K, L, M)](results/phase5/report.md) — 24 language probes, 613-line Rust CLI rewrite (`logpulse`), and developer tooling audit
- [Phase 6 Report (Experiment N)](results/phase6/report.md): formal proof and soundness audit
- [TCB Blast Radius and Threat Grammar Analysis](results/phase6/tcb-threat-model.md): assume-breach analysis of Rattle and AnTT trusted components, threat catalog, mitigations, and roadmap

## License

MIT License. See [LICENSE](LICENSE).
