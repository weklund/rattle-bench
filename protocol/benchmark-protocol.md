# Pre-registered benchmark protocol: Rattle vs Rust

Status: registered, nothing run. This file is committed before any measurement. Changes after the first run must be a new dated section that says what changed and why.

Source under test: `anthropics/rattle` at `3237c1496bb7566637d2bacf51c67d8c984d4e56`. Background: `../claim-audit.md`, `../analysis/compiler-and-zlib-audit.md`.

Method follows the benchmark-checklist skill (limiter, tuning, limits, errors, repeatability, relevance, work happened) and the lab-pre-register-experiment skill (hypothesis, single change, frozen inputs, metrics and repeats, correctness gate, prediction and stop rule). This repo has no `graph/research-graph.json`, no gates schema, and no dataset manifests yet, so the gate set below is written as a table and a JSON block, and manifests will be added when the corpus is downloaded.

## 0. Claims under test

| ID | Claim (Anthropic's wording) | Status in sources |
|---|---|---|
| C1 | "aims for 10x faster debug builds than Rust" | aim, no data |
| C2 | "less than 100ms from an edit to a binary in incremental mode" | aim, no data |
| C3 | verified O3 backend "competitive with LLVM O3" | asserted, no data |
| C4 | zlib decode about 1.5x libdeflate (held-out, warm: 1.51x faster, 1.56x assembly) | preliminary data, reproducible suite in repo |

## 1. Host and environment

| Item | Plan |
|---|---|
| Build host for `rattle` | x86-64 Linux with at least 32 GiB RAM. The shared box has 15.6 GiB and stage 1 needs about 17 GB for one step, so bootstrap does not run here. Candidate: CloudAgent VM, specs to be checked first |
| Program builds and screening runs | shared box: x86-64 Xeon, 8 vCPU, AVX-512 with vbmi2/vnni/vpopcntdq, 51 GB free disk, THP madvise. Screening quality only, because it is shared |
| Headline runs | an idle x86-64 host, chosen later. No DGX Spark (ARM, and not ours to use) |
| Record per run | `lscpu`, `nproc`, `uptime`, `/proc/meminfo`, kernel, glibc, THP, governor if visible, cgroup CPU and memory limits, SHA-256 of every binary, exact command lines |
| Pinning | `taskset` to one core; record load average before and after; if load exceeds 1.0 per core beyond the benchmark, interleave sides and flag the run |
| Disk | check `df -h /workspace` before each fetch or build; delete `target/`, Bazel output bases and bootstrap `build/stage*` after hashes and results are recorded |

Toolchain pins:

| Tool | Version |
|---|---|
| Rattle | commit above, built by `bootstrap.sh`, record SHA-256 of `build/rattle` |
| rustc / cargo for zlib reproduction | 1.98.0, as pinned in `sources.txt` |
| rustc / cargo for compile-time and runtime workloads | 1.98.0 as primary; also the latest stable on the run date, recorded. Box default 1.85.1 is not used for headline numbers |
| GCC / Clang for zlib | 16.2 / 23.1, from the benchmark's pinned downloads |
| bun | 1.4.5, as pinned |

## 2. Common measurement rules

1. **Correctness gate first.** Every timed output is checked against a reference before its time is kept. Any mismatch, crash, or nonzero exit fails the run; failed runs are logged, not dropped silently.
2. **Repeats.** Screening: at least 5 measured repeats per side. Headline: at least 10 per side, interleaved A, B, A, B so drift hits both sides. Compile-time runs: at least 10.
3. **Warmup.** Discard the first repeat of each process series only where the protocol says cold start is not the thing measured. Cold and warm are reported separately, never mixed.
4. **Statistics.** Report n, median, p95, p99, IQR (p75 minus p25), min, max, and median absolute deviation. Never report a best run. Ratios use medians, with a bootstrap 95% interval over repeats (10,000 resamples, fixed seed 20261219).
5. **Decision rule.** A difference smaller than the pooled run-to-run spread (compare the gap with the IQR of each side) is "no measurable difference". Close calls get a Mann-Whitney rank-sum test, alpha 0.05.
6. **Limiter.** For each headline number, name the limiter from a separate profile run (`perf stat`, `perf record` where permitted) that is not itself reported as a timing.
7. **Assembly check.** When a result is surprising, or when a lane claims checks were removed, inspect generated assembly or IR and record what was found.
8. **Raw data.** Keep every sample in CSV or JSON under `results/<experiment>/`, with a manifest of SHA-256 hashes. Keep files lean.

## 3. Experiment A: reproduce Anthropic's zlib suite

**Hypothesis.** Running the unmodified suite on comparable x86-64 hardware gives held-out warm decode ratios to libdeflate within 10% of the published 0.85 / 1.51 / 1.56 (lean-zip / faster / assembly).

**Single change.** None versus Anthropic's published run, except hardware. Any deviation (fewer repeats, subset of files through `FILES`) is recorded as a deviation.

**Frozen inputs.** Corpus built by `corpus.js` and checked by `corpus.sha256` (65 whole files). Codecs and tools pinned by `sources.txt`. Record SHA-256 of the three Rattle drivers.

**Procedure.**
1. Build `rattle` on the 32 GiB host. Build the three drivers: `bazel build --define=variant=V //examples/zlib/benchmark/drivers/rattle:driver` for V in lean-zip, faster, assembly.
2. Run `./run.sh WORK` with `PROGRAMS` pointing at those drivers, `REPEATS=5`, `CORES` set to idle cores that share no cache.
3. Also run subsets with `FILES` for screening on the shared box: `held-out`, and the 4 KiB pieces. Screening runs do not count as reproduction.
4. Disassemble the three drivers to settle whether the scalar or AVX-512 Adler-32 body is present in each.

**Cells to report.** Whole-file held-out, warm and fresh; 4 KiB pieces, warm and fresh; 32 KiB pieces; Silesia and Canterbury as secondary. Formats: zlib, and raw for warm.

**Metrics.** MiB/s of uncompressed data per codec; ratio to libdeflate and to zlib-rs; compressed size as percent of input for encoders.

**Statistics.** Keep Anthropic's own summary (median over repeats of medians, geometric mean over inputs) so numbers line up, and add n, p95, p99, IQR over all raw samples per input and per codec.

**Correctness gate.** Every timed output round-trips (suite checks this); every decoder rejects the corrupted-checksum stream; compressed sizes match across repeats except ISA-L.

**Prediction and stop rule.** Supports reproduction if each ratio is within 10% of published and the ordering lean-zip < faster <= assembly holds for compression. Refutes if any headline ratio differs by more than 10% and the difference exceeds run-to-run spread. Stop and report if the corpus hash check fails, THP is not madvise, or drivers fail to build.

**Known caveats carried into the report.** Shared hosts in the original; 3 to 4 repeats there; tuning leakage disclosed by Anthropic; per-call allocation in Rattle vs reused state in C drivers; short-input level bump for inputs up to 32 KiB.

## 4. Experiment B: matched compile time

**Hypotheses.**
- B1 (C1): Rattle dev builds are at least 10x faster than `cargo build` dev builds of the same program.
- B2 (C2): Rattle incremental dev rebuild after a one-line edit produces a binary in under 100 ms median.
- B3: Rattle proved builds (with proofs) and O3 builds are reported separately, because neither is a "debug build".

**Single change.** Language and compiler only. Same program semantics, same machine, same source size class.

**Programs.** At least four, each written twice with the same algorithm and data structures:
1. Small: one file, a few hundred lines (hello plus argument parsing and a loop).
2. Medium: about 3,000 lines across several crates or modules.
3. Large: a port of a real program of 10,000 lines or more, or Rattle's own compiler crates where both can be built.
4. Generic-heavy: exercises monomorphization.

Programs must compile in both languages from equivalent source. Rattle accepts a Rust dialect, so prefer dialect sources derived from the Rust sources, and record every line that had to change.

**Lanes.**

| Lane | Rattle | Rust |
|---|---|---|
| Cold dev | `rattle build --unproved` (dev default), empty output dir | `cargo build` dev profile, empty `target/`, no incremental cache |
| Cold dev, proved | Bazel proved build of the same program | not applicable; report as extra |
| Cold release | `rattle build --unproved -O3`, and proved O3 via Bazel | `cargo build --release`; plus LTO, codegen-units=1, target-cpu=native as a tuned lane |
| Incremental edit to binary | `rattle build --unproved --incremental`, time from sending a line on stdin to the `ok` reply | `cargo build` with incremental on (dev default), time from `cargo` start to exit; also a daemon-style lane if one is used |
| Incremental, no-op | rebuild with no change | same |

Incremental is unavailable with `-O3` in Rattle, so B2 is dev-only by construction.

**Edits.** Three fixed edits per program: change a constant in a leaf function; add a function; change a public signature. Same edit in both languages. Report each separately.

**Timing.** Wall clock from process start to exit, measured by a harness that uses a monotonic clock; for `--incremental`, from writing the trigger line to reading `ok`. Include process startup for both, and report it separately by timing `--version` or an empty invocation. Record peak RSS with `/usr/bin/time -v` in a separate run.

**Controls.** Page cache: cold-cache runs drop caches only if permitted, otherwise run warm-cache and say so. Bazel overhead: time both `rattle build` directly and the Bazel path, because Bazel startup is not compiler time. Rust lanes use identical `CARGO_HOME` state after one priming fetch; dependencies must be cached for both.

**Metrics.** Median wall time, p95, p99, IQR, n; speedup = Rust median / Rattle median per lane.

**Correctness gate.** Output binary runs and matches expected output on a fixed input; incremental output must match a fresh build's behavior on the same input (byte equality recorded, not required, because builds may embed paths).

**Prediction and stop rule.** B1 supported if dev speedup median is at least 10 with the interval above 1. B2 supported if incremental median is under 100 ms. If the first screening run shows Rattle dev slower than Rust dev, still complete the lanes; do not stop early on an unfavorable result. Stop only on build failure or correctness failure.

## 5. Experiment C: matched runtime workloads

**Hypothesis (C3).** Rattle O3 binaries are within 10% of tuned Rust release binaries on compute and memory-bound workloads, when both sides have equivalent bounds and overflow semantics.

**Single change.** Language and compiler. Algorithm, data, allocator behavior where controllable, and semantics lane held fixed.

**Workloads.**

| Class | Workloads | Limiter expected |
|---|---|---|
| Compute | integer hashing loop, mandelbrot, n-body or matmul in scalar and SIMD form | CPU core |
| Memory-bound | streaming sum, memcpy-like copy, pointer-chasing over a shuffled index array larger than LLC | DRAM or cache bandwidth |
| Allocation-heavy | binary tree allocation and free, hash map insert and grow, string building | allocator |
| Startup and binary size | size of stripped binary on disk, plus startup time of the small program | not a speed claim; descriptive |

Each workload checks its result against a reference value computed independently.

**Semantics lanes.** Report every workload in these lanes, never merged:

| Lane | Rust | Rattle |
|---|---|---|
| L1 checked | default release: bounds checks on, overflow checks off | Rattle Rust dialect, if it keeps panicking checks (verify in assembly) |
| L2 overflow-checked | release with `-C overflow-checks=on` | dialect, same caveat |
| L3 unchecked or proven | `get_unchecked`, iterators, or slice patterns that remove checks; confirm in assembly | plain Rattle, proved, no runtime checks |
| L4 unproved Rattle | n/a | `--unproved` builds, only if they pass the correctness gate |

If the dialect turns out to have no runtime checks, L1 and L2 have no Rattle counterpart and the comparison is reported as L3 only, with that stated.

**Rust tuning.** Pinned rustc; `--release`; lanes with and without `-C lto=fat -C codegen-units=1 -C target-cpu=native`; `panic=abort` to match Rattle's abort on panic. Report the best tuned Rust lane as the baseline, and say which flags it used. Rattle lanes: dev, `-O3`, `-O3 --whole-program`, proved O3.

**Allocator.** Record the allocator each binary uses. Rust: system allocator by default, plus a mimalloc lane if Rattle uses a mimalloc-style allocator (README says the allocator design follows mimalloc). Allocation-heavy results are only comparable within the same allocator class.

**Measurement.** Each process times its own kernel with a monotonic clock after setup, and prints the result so it cannot be optimized away. Also measure whole-process wall time. At least 10 interleaved repeats per lane. Report throughput with units.

**Correctness gate.** Result equals reference exactly for integer workloads, within a stated tolerance for floating point; exit code 0.

**Prediction and stop rule.** C3 supported if Rattle O3 median is at most 1.10x Rust tuned median in L3 on compute and memory-bound workloads. Refuted if slower by more than 10% beyond spread. Stop on correctness failure.

## 6. Gates

```gates
{
  "gates": [
    {"key": "outputs_correct", "direction": "equal", "threshold": 0, "unit": "mismatches", "basis": "all timed outputs vs reference", "role": "decisive"},
    {"key": "repeats_screening", "direction": "at_least", "threshold": 5, "unit": "repeats_per_side", "basis": "measured repeats", "role": "sanity"},
    {"key": "repeats_headline", "direction": "at_least", "threshold": 10, "unit": "repeats_per_side", "basis": "measured repeats", "role": "sanity"},
    {"key": "zlib_reproduction_tolerance", "direction": "at_most", "threshold": 10, "unit": "percent_difference_from_published", "basis": "held-out warm decode ratio to libdeflate", "role": "decisive"},
    {"key": "b1_debug_speedup", "direction": "at_least", "threshold": 10, "unit": "ratio_rust_over_rattle", "basis": "cold dev build median", "role": "decisive"},
    {"key": "b2_incremental_latency", "direction": "at_most", "threshold": 100, "unit": "ms", "basis": "incremental dev edit to binary median", "role": "decisive"},
    {"key": "c3_o3_parity", "direction": "at_most", "threshold": 1.10, "unit": "ratio_rattle_over_rust", "basis": "O3 median, lane L3", "role": "decisive"},
    {"key": "corpus_hashes", "direction": "equal", "threshold": 0, "unit": "hash_failures", "basis": "corpus.sha256 and sources.txt", "role": "sanity"}
  ]
}
```

Gate proof that they can fail: no earlier run exists to replay, so before the first headline run, feed the checker a synthetic record with one mismatch and one ratio outside tolerance and confirm it reports failure. Save that output under `results/gate-replay/`.

## 7. Verdict categories for the scorecard

- **Verified speedup:** reproduced within spread, correctness gate passed, limiter named.
- **Methodology artifact:** difference explained by tuning, semantics, driver asymmetry, or selection.
- **Unverified:** no data, cannot run, or inconclusive under the rules above.

## 8. Order of execution

1. Settle the build host (32 GiB x86-64). Build `rattle`, record SHA-256.
2. Experiment A screening on the shared box with `FILES`, then full A on an idle host.
3. Experiment B, then C.
4. Scorecard in `results/`.
