# Phase 3A: Experiments D and E

Host: Cloud Agent VM, 4 vCPU, Intel Xeon, about 15.6 GiB RAM, THP `madvise`. Rattle binary `/tmp/rattle-src/rattle/build/rattle` matched sha256 `f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0` and was reused. rustc 1.98.0 (`88d9e12ae 2026-08-18`).

Every headline number below is a median, or a geometric mean of per-file medians, computed from the raw JSON. n, p95, p99, IQR, min, max, and samples are in those files. Warmup 2, samples 10, unless a row says otherwise. Runtime lanes used `taskset -c 0`.

Gate replay: `gate-replay/bad-record.json` failed `outputs_correct` (`scripts/check_gates.py` exit 1, and `results/full-suite/scripts/check_gates.py` exit 1). The D1, D2, and E records passed both checkers. Outputs are in `gate-replay/`.

## Experiment D1 — proved `rattle-assembly`

Proved builds use Bazel. `rattle build` requires `--unproved`, so the proved driver was built with:

```
bazel build //examples/zlib/benchmark/drivers/rattle:driver --define=variant=assembly
```

from `/tmp/rattle-src/rattle`. Exit 0. Bazel elapsed 629.719 s, critical path 530.50 s, wall clock 10:30.42. The verdict note names processor `x86-64-v4+vbmi2+vnni+vpopcntdq`. Binary `/tmp/phase3a-bin/rattle-assembly-proved`, 298168 bytes, sha256 `8cd9c9f6383acd2ce65a82634cf020cef479115abbe2eeae9b266d799378c823`.

`objdump -d` counts 261 `zmm` instruction lines and 3288 `ymm` lines. The five encoder `asm fn` kernels are present as machine code:

| Symbol | `zmm` lines |
|---|---:|
| `blocks::wide::put_wide::asm-code` | 113 |
| `deflate::wide_plan::choose::asm-code` | 46 |
| `deflate::passes::next_pass::asm-code` | 35 |
| `deflate::wide_plan::measure::asm-code` | 17 |
| `deflate::passes::hash_pass::asm-code` | 16 |
| `checksum::block::asm-code` | 34 |

The unproved `rattle-assembly` binary has 0 `zmm` lines (sha256 `396e457f9ff7ed903b90dd9734565449e6599d553996de2d071a2bcc526986fc`). Excerpt: `asm/d1-zmm-kernels.snippet.txt`.

Silesia, 12 files, level 6, warm whole-file encode and common-stream decode against the libdeflate-gcc stream, roundtrip checked. Geomean of file medians, MiB/s:

| Codec | Encode | Decode |
|---|---:|---:|
| rattle-assembly-proved | 158.34 | 1243.26 |
| rattle-faster | 144.32 | 1218.64 |
| rattle-assembly (unproved) | 87.01 | 1236.51 |
| libdeflate-clang | 80.68 | 784.46 |
| libdeflate-gcc | 80.01 | 756.37 |
| zlib-rs 0.6.8 | 61.08 | 540.72 |

Mismatches 0, hash failures 0, repeats 10. Raw: `raw/experiment-d1.json`, `raw/experiment-d1.csv`, `raw/d1-build.json`.

## Experiment D2 — proved native kernels

Native `.rt` sources, proved mode, with AnTT length contracts and loop invariants: `programs/d2/`. Inputs, algorithms, and checksums match Experiment C.

| Kernel | Proved | Checksum |
|---|---|---|
| prefix+search | yes | `51321103 4272634459` |
| sort+hash | yes | `44991253339167 13280983686747408129` |
| matmul n=192 | no | unproved lane matched `3468213.795200` |

Matmul proof failure: `bazel build //phase3a_d2/matmul:matmul` exited 1. The theorem checker reported unproved goals `not_nan_mul-c` and `not_nan_add-c` at `main.rt` line 20, and `not_nan_add-checksum` in `main`. Bounds goals for the slice reads were present in the checker context; the remaining goals are `NotNan` on binary64 multiply and add. The default tactic does not discharge them. Full stderr: `logs/d2-matmul-prove-failure.stderr`. The other two kernels were completed.

### Runtime

Kernel milliseconds, median of 10. Proved and unproved Rattle used `-O3 --whole-program`. Rust used `-C opt-level=3 -C lto=fat -C target-cpu=native -C codegen-units=1 -C panic=abort`.

| Kernel | Proved Rattle | Unproved Rattle | Rust checked | Rust unchecked | Proved/unproved | 95% CI | Proved/checked | 95% CI |
|---|---:|---:|---:|---:|---:|---|---:|---|
| matmul | — | 1.1405 | 1.0998 | 1.0989 | — | — | — | — |
| prefix+search | 2.6412 | 2.6594 | 2.5949 | 2.5666 | 0.993 | 0.990–1.001 | 1.018 | 1.007–1.026 |
| sort+hash | 3.4031 | 3.4031 | 3.2867 | 3.2906 | 1.000 | 0.997–1.006 | 1.035 | 1.028–1.046 |

Prefix proved/unchecked ratio 1.029 (CI 1.019–1.036). Sort proved/unchecked ratio 1.034 (CI 1.024–1.040). Every lane printed the Experiment C checksum.

Experiment C's `sort_hash_unchecked` source was identical to the checked source. This run rebuilt `programs/d2/rust/sort_hash_unchecked`, which uses `get_unchecked` in the fill loop, the hash loop, and the first-element read. That binary's sha256 is `c1b5e007b49563f0270de5351ae0cf5f4fc8d1cce8345c3e8aa0ea6855ef01e7`. The checked sort binary remains `867cbc92b9d31d0f373e0f5902f6dc116e092f261a78ede2c55dca5f744b9829`.

Checked and unchecked matmul Rust binaries are byte-identical, sha256 `8fc8d24f24b51b156c9561863890157a480105effea0e514e212cb06d86a76d6`.

### Compile time

Milliseconds, median of 10. Unproved lanes are cold `rattle build --unproved`. Proved lanes touch `main.rt` and run `bazel build`. Standard-library proofs were already cached in the workspace, so a proved sample rechecks that kernel and relinks. It is not a cold proof of the standard library.

| Kernel | Unproved debug | Unproved O3 | Proved debug | Proved O3 |
|---|---:|---:|---:|---:|
| matmul | 504.0 | 609.1 | — | — |
| prefix | 489.8 | 611.3 | 1927.7 | 2002.8 |
| sort+hash | 513.0 | 607.4 | 1838.4 | 1949.2 |

Incremental edit toggled a constant the kernel reads. Unproved `rattle build --unproved --incremental` medians: matmul 2.157 ms, prefix 2.134 ms, sort+hash 2.350 ms. Proved incremental used `bazel run //phase3a_d2/NAME:NAME.dev`, which rechecks proofs and does not link: prefix 1561.75 ms, sort+hash 1490.35 ms. Raw: `raw/experiment-d2-incremental.json`.

### Disassembly audit

Hot function is the inlined Rattle `main`, or the Rust user `main` (`*4main4main`). For sort+hash the sort routine is also counted: Rattle `core::slice::sort::unstable::quicksort`, Rust `ipnsort` of `u64`. A bounds-check branch is a conditional jump whose target reaches `panic_bounds_check`, `_panic`, or `_input_bounds`. `jo` counts integer overflow checks. Rattle `<_overflow>` is the stack check. rustc 1.98.0 release builds leave overflow checks off under the flags above. Counts: `raw/experiment-d2-asm.json`. Excerpts: `asm/d2-*-hot.snippet.txt`.

| Kernel | Lane | Bounds-check branches | `panic_bounds_check` calls | `jo` | Stack checks |
|---|---|---:|---:|---:|---:|
| prefix | proved Rattle | 0 | 0 | 0 | 1 |
| prefix | unproved Rattle | 0 | 0 | 0 | 1 |
| prefix | Rust checked | 4 | 1 | 0 | 0 |
| prefix | Rust unchecked | 0 | 0 | 0 | 0 |
| matmul | unproved Rattle | 0 | 0 | 0 | 1 |
| matmul | Rust checked | 0 | 0 | 0 | 0 |
| matmul | Rust unchecked | 0 | 0 | 0 | 0 |
| sort+hash user main | proved Rattle | 0 | 0 | 0 | 1 |
| sort+hash user main | unproved Rattle | 0 | 0 | 0 | 1 |
| sort+hash user main | Rust checked | 0 | 0 | 0 | 0 |
| sort+hash user main | Rust unchecked | 0 | 0 | 0 | 0 |
| sort routine | all four sort lanes | 0 | 0 | 0 | 0 |

The checked Rust prefix search compares the index with `0x1fffff` and branches to `panic_bounds_check` (`asm/d2-prefix-rust_checked-hot.snippet.txt`). The unchecked search does not. Proved and unproved Rattle prefix `main` bodies have the same instruction count, 470, and neither branches to a bounds panic. Rust user `main` still contains `panic_fmt` calls from formatting; those are not counted as bounds checks.

## Experiment E — compile-time curve from 111 LOC to 100k LOC

Matched `.rs` programs. Scales 111, 2043, and 10373 non-empty LOC are the Experiment B programs, remeasured here. New scales: 24877, 50000, and 99987 LOC (`raw/experiment-e-scales.json`). The `leaf::SEED` edit changed stdout, and Rattle, cargo, and rustc agreed before and after the edit at every scale. After 12 toggles the incremental binaries printed the original stdout, which is the even-toggle result. Every 100k cold release probe stayed under 15 s (Rattle 1242 ms, cargo 6675 ms, rustc 6613 ms), so every lane used warmup 2 and n=10.

Median wall milliseconds:

| LOC | Rattle debug | cargo debug | rustc debug | Rattle O3 | cargo release | rustc release | Rattle incremental | cargo incremental |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 111 | 488.11 | 105.60 | 64.01 | 560.66 | 2781.09 | 2739.66 | 17.70 | 73.45 |
| 2043 | 567.08 | 199.34 | 140.05 | 612.44 | 2835.67 | 2831.99 | 19.10 | 94.60 |
| 10373 | 495.22 | 508.61 | 391.69 | 588.51 | 3135.93 | 3114.65 | 21.33 | 186.14 |
| 24877 | 512.50 | 1068.81 | 792.95 | 637.42 | 3625.33 | 3677.35 | 25.85 | 383.09 |
| 50000 | 549.75 | 2091.46 | 1570.73 | 789.06 | 4663.91 | 4663.57 | 32.46 | 689.68 |
| 99987 | 564.66 | 4086.40 | 3151.34 | 809.46 | 6645.73 | 6666.64 | 48.96 | 1352.95 |

Cold-debug crossover versus cargo: cargo's median is lower at 111 and 2043 LOC. At 10373 LOC the Rattle median is lower, 495.22 ms versus 508.61 ms. The sample ranges overlap at that scale (Rattle max 519.95 ms, cargo min 485.10 ms). From 24877 LOC the separation is outside both sample ranges. The first measured scale whose cold-debug median favors Rattle is 10373 LOC. rustc debug stays below Rattle through 10373 LOC and above Rattle from 24877 LOC.

The earlier full-suite remeasure of the same 10373 LOC programs had Rattle cold debug 653.59 ms and cargo 572.31 ms. This run's medians are the ones in the table above.

Binary sizes, bytes:

| LOC | Rattle debug | Rattle O3 | Rattle incremental | cargo debug | cargo release | rustc release |
|---:|---:|---:|---:|---:|---:|---:|
| 111 | 83792 | 86552 | 16937328 | 4534512 | 378480 | 2035432 |
| 2043 | 96480 | 86592 | 16994944 | 4773704 | 378480 | 2035432 |
| 10373 | 150984 | 128560 | 17219360 | 5814928 | 378480 | 2035432 |
| 24877 | 251640 | 216800 | 17616928 | 7613936 | 378464 | 2035432 |
| 50000 | 427936 | 380616 | 18355688 | 10757896 | 378472 | 2035432 |
| 99987 | 788680 | 733256 | 19848336 | 16953472 | 378472 | 2035432 |

The Rattle incremental binary grows with LOC: 16937328 bytes at 111 LOC, 19848336 bytes at 99987 LOC.

Raw: `raw/experiment-e.json`, `raw/experiment-e.csv`.

## Files

- `scripts/d1_silesia_bench.py`, `scripts/d2_kernels.py`, `scripts/d2_incremental.py`, `scripts/d2_asm_audit.py`
- `scripts/generate_e.py`, `scripts/e_compile_bench.py`, `scripts/check_gates.py`, `scripts/stats.py`
- `programs/d2/`, `programs/e/`
- `raw/`, `logs/`, `asm/*.snippet.txt`, `raw/d1-binary-hashes.txt`, `raw/d2-binary-hashes.txt`
