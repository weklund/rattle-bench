# Scorecard: Rattle vs Rust

Measurements are from this CloudAgent VM on 2026-12-19. Rattle commit `3237c1496bb7566637d2bacf51c67d8c984d4e56`, compiler sha256 `f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0`. Full tables: `results/full-suite/report.md`.

## Verified speedups

| Claim or comparison | Measurement | Pointer |
|---|---|---|
| C2: incremental edit to binary under 100 ms | Rattle `--incremental` median 17.14 / 19.46 / 20.77 ms on small / medium / large after a codegen-changing `SEED` edit. A fresh rebuild of the edited small program changed stdout. cargo incremental medians 71.89 / 125.46 / 191.04 ms. | `results/full-suite/experiment-b.json`, `results/full-suite/raw/edit-stdout-check.json` |
| Cold O3 compile vs cargo `--release` with fat LTO | Rattle `-O3 --whole-program` median 566.23 / 548.63 / 652.49 ms vs cargo release 2772.40 / 2819.31 / 3080.92 ms. This is compile time, separate from the debug-build claim. | `results/full-suite/experiment-b.json` |
| Silesia warm decode, unproved faster/assembly vs libdeflate-gcc | Common-stream decode geomean 1196.08 and 1205.58 MiB/s vs 754.13 MiB/s, ratios 1.586 and 1.599. | `results/full-suite/experiment-a.json` |
| Silesia warm encode, unproved faster vs the other codecs in this run | 140.44 MiB/s vs libdeflate-gcc 80.23, zlib-rs 61.15, miniz_oxide 23.49. Compressed bytes 66786481 vs libdeflate 67510056. | `results/full-suite/experiment-a.json`, `results/full-suite/experiment-a.csv` |
| Parse kernel | Rattle dialect O3 median 0.2216 ms vs rustc 1.98.0 checked 0.3918 ms, ratio 0.566. | `results/full-suite/experiment-c.json` |
| C3 within 10% on prefix and sort vs checked rustc | Ratios Rattle/Rust: prefix 1.004 (CI 0.991–1.010), sort 1.036 (CI 1.028–1.042). | `results/full-suite/experiment-c.json` |

## Methodology artifacts and caveats

- Held-out C4 ratios were not remeasured. Experiment A used Silesia, unproved Rattle drivers, no PGO, and GCC 13.3 / Clang 18.1. Protocol section 3 treats Silesia as secondary screening.
- Unproved `rattle-assembly` runs `asm fn` references. Its binary has no `zmm` instructions, and its warm encode rate is 86.48 MiB/s, below `rattle-faster` at 140.44 MiB/s.
- 4 KiB compression is not same-level: Rattle raises effort for inputs of at most 32 KiB. Piece compressed-byte totals are in the report.
- Fresh zlib times use the driver clock inside a one-file process. Fresh 4 KiB decode stayed lower than warm decode for every codec. Rattle faster fresh 4 KiB own-stream decode was 126.70 MiB/s vs libdeflate-gcc 289.65 MiB/s.
- Rattle incremental output binaries were 16.9–17.2 MB, versus 84–151 KB for a cold Rattle debug build of the same program.
- Parse speedup coincides with different allocators and format implementations. Checked and unchecked Rust parse sources are identical, and their times match.
- Matmul checked and `get_unchecked` Rust sources produced byte-identical binaries. The checked kernel already had bounds checks elided. Both kernels use AVX2 `ymm`. Rust `main` is more heavily unrolled (313 `ymm` instructions vs 25).
- Prefix checked vs unchecked Rust medians are 2.6044 vs 2.6177 ms. Removing the search bounds check did not produce a measurable speedup on this input.
- Dialect Rattle keeps runtime bounds and overflow checks. The prefix search loop checks the index before the load.
- Whole rustc binaries contain `zmm` in libcore/std helpers. The measured user `main` functions contain no `zmm`.
- Experiment B cargo release did not set `target-cpu=native`. Direct rustc release did.
- This VM has 4 vCPU and about 15.6 GiB RAM. No `perf` limiter profile was recorded.
- Phase 2B already measured the small `bank` program: cargo cold debug median 159 ms vs Rattle 470 ms (`results/cloud-vm-probe/report.md`).

## Falsified or unverified claims

| ID | Claim | Verdict | Evidence |
|---|---|---|---|
| C1 | aims for 10x faster debug builds than Rust | Falsified on these matched programs | Cold debug cargo/Rattle ratios 0.232, 0.351, 0.876. Rattle was slower than both `cargo build` and direct `rustc` at every scale. |
| C2 | less than 100 ms edit to binary | Supported on these three programs | Incremental medians 17.14, 19.46, 20.77 ms. |
| C3 | O3 competitive with LLVM O3 | Supported within 10% on prefix and sort vs checked rustc 1.98.0. Matmul median ratio 1.089 is inside 10%, and the CI 1.054–1.132 crosses 1.10. Parse is faster, with the runtime caveat above. Not a proved-backend measurement. | Unproved dialect `-O3 --whole-program`. |
| C4 | zlib decode about 1.5x libdeflate on held-out warm files | Unverified as a held-out reproduction | Silesia warm common-stream ratios 0.843 / 1.586 / 1.599 for lean-zip / faster / assembly differ from the published 0.85 / 1.51 / 1.56 by -0.8% / +5.0% / +2.5%, on a different corpus and build. |

## Repro

```sh
# corpus expected at /tmp/bench-corpus after the fetch recorded in results/full-suite/raw/silesia-hashes.json
python3 results/full-suite/scripts/zlib_corpus_bench.py
python3 results/full-suite/scripts/generate_programs.py
python3 results/full-suite/scripts/compile_scale_bench.py
python3 results/full-suite/scripts/runtime_bench.py
python3 results/full-suite/scripts/check_gates.py results/full-suite/gate-replay/bad-record.json
python3 results/full-suite/scripts/inspect_asm.py
```

Drivers and compilers must be rebuilt if `/tmp/full-suite-bin` is absent. Build notes are in `results/full-suite/report.md`. The Rattle compiler used here is `/tmp/rattle-src/rattle/build/rattle`.
