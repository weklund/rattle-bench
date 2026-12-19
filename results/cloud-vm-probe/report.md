# Cloud VM probe and Rattle build (Phase 2B)

Probe UTC: 2026-12-19T06:32:14Z. Bench UTC: 2026-12-19T12:38Z. All numbers below come from commands run on this VM. Raw logs live under `raw/` and `logs/`. Machine-readable probe: `vm-manifest.json`.

## 1. Hardware and toolchain

| Item | Measured value |
|---|---|
| `uname -a` | `Linux cursor 6.12.120+ #1 SMP PREEMPT_DYNAMIC Thu Dec 17 16:12:49 UTC 2026 x86_64 x86_64 x86_64 GNU/Linux` |
| OS | Ubuntu 24.04.5 LTS |
| CPU | Intel Xeon Processor, family 6 model 207 stepping 2, KVM guest |
| Topology | 4 CPUs, 1 thread/core, 4 cores/socket, 1 socket |
| SIMD flags present | `avx2`, `avx512f`, `avx512_vbmi2`, `avx512_vnni`, `avx512_vpopcntdq` |
| Guest RAM (`MemTotal`) | 16387308 kB (~15.63 GiB), no swap |
| RAM at first probe | `MemAvailable` 5010800 kB; hypervisor balloon held 10 GiB (`balloon_inflate=2621440`) |
| RAM after Stage 1 | balloon fully deflated (`inflate==deflate==19922862`); `MemAvailable` ~14 GiB; `MemTotal` still ~15.63 GiB |
| Disk | `/dev/vdc` 254G, ~244G available at probe, 236G available after benches |
| THP | `always [madvise] never` |
| rustc / cargo as found | 1.83.0 (90b35a623 2024-11-26) / 1.83.0 |
| rustup as found | 1.29.3; later 1.29.4 after self-update |
| gcc / clang | 13.3.0 / 18.1.3 |
| bazel / bazelisk as found | missing |
| node / bun as found | v22.24.0 / missing |
| python3 | 3.12.3 |

Installed only to attempt the build: GNU `time`, `musl-tools`, bazelisk v1.27.0 (Rattle pins Bazel 9.3.1), bun 1.5.0, `nightly-2026-08-15` (`rustc 1.99.0-nightly (d453bdd8f 2026-08-14)`) plus `x86_64-unknown-linux-musl`. Benches later pinned `rustc 1.98.0 (88d9e12ae 2026-08-18)` because zlib-rs 0.6.8 with `avx512` does not compile on 1.83.0, and Anthropic's zlib harness pins 1.98.0.

Full probe dumps: `raw/hardware.txt`, `raw/toolchain.txt`, `raw/memory-detail.txt`, `raw/prebuild-deps.txt`, `raw/toolchain-after-install.txt`, `raw/toolchain-bench.txt`.

## 2. Build feasibility and Rattle bootstrap

Source: shallow clone of `https://github.com/anthropics/rattle` at `3237c1496bb7566637d2bacf51c67d8c984d4e56` in `/tmp/rattle-src`. GitHub releases for that repo were empty. There is no prebuilt `rattle` binary.

Inspected `rattle/bootstrap.sh`, `rattle/bootstrap/steps.sh`, `rattle/bootstrap/README.md`, `rattle/README.md`, `.bazelversion`, `MODULE.bazel`, and `antt/Cargo.toml`. Documented path is a 4–6 hour bootstrap on 12 cores and 32 GiB. Using the compiler needs 16 GiB. There is no compiler-only fast target that skips Stage 0/1. Stage 1 produces `build/stage1/bootstrap` (no prover). The usable compiler is `build/rattle` after stages 2–5, with stage 4 and stage 5 required to match byte for byte.

This VM has x86-64 + AVX2 and more than 60 GB free disk. Guest-visible RAM is ~15.63 GiB, below the documented 32 GiB bootstrap requirement and below the 16 GiB use recommendation. The build was still attempted with `CARGO_BUILD_JOBS=2` / `JOBS=2`. It did not OOM.

| Stage | Command / output | Wall | `/usr/bin/time -v` max RSS |
|---|---|---|---|
| 0 AnTT musl release, `-j 2` | `build/cargo/x86_64-unknown-linux-musl/release/antt` (59M) | 17:35.57 | 6586324 kB |
| generate_sources | bootstrap prep | 0:03.12 | 186452 kB |
| mounts | `bootstrap/mounts/generate.sh` | 0:12.66 | 4188 kB |
| 1 `compile_with_antt` `JOBS=2` | `build/stage1/bootstrap` (106M) | 4:41:39 | 7645928 kB |
| 2 full compiler | `build/stage2/rattle` (128M) | 38:02.93 | 6224112 kB |
| 3 dev rebuild | `build/stage3/rattle` (104M) | 7:24.25 | 429556 kB |
| 4 O3 | `build/stage4/rattle` (107M) | 4:25.86 | 442180 kB |
| 5 O3 rematch | `build/stage5/rattle` (107M) | 2:54.33 | 441632 kB |

`diff --recursive --brief build/stage4 build/stage5` exited 0. Installed compiler: `build/rattle`, 107M, sha256 `f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0`. Stage 0 started 2026-12-19T06:33:50Z; Stage 5 ended 2026-12-19T12:34:22Z.

Stage 1 printed the documented note that 11 float helpers were not compiled. No OOM killer events were recorded in the stage logs.

Smoke tests after the compiler existed:

- `tests/programs/hello` unproved build printed `hello` after adding `core` to the crate deps.
- `tests/first_programs/bank` unproved build ran and printed the expected account totals.
- `examples/zlib` faster variant compiled with the CLI as unproved `-O3 --whole-program` (compress 0.67s, peak RSS 295504 kB). Roundtrip of a local 1 MiB file succeeded. These zlib binaries are unproved builds, not proved verdict builds. Bazel was not required for this CLI path.

## 3. Compile-time benchmark

Program: `tests/first_programs/bank`, a small matched program (`#![dialect(Rust)]` source compiled by Rattle; the same file with that attribute stripped compiled by cargo). Script: `scripts/compile_bench.py`. Warmup 2, samples 12. Rattle flags: `build --unproved` (dev/debug default). Rust: `rustup run 1.98.0 cargo build` with the default dev profile (`opt-level=0`, `debug=true`) and no extra `RUSTFLAGS`. Incremental Rattle keeps one `--incremental` process and times a one-line comment toggle plus rebuild. Incremental cargo times `cargo build` after the same edit.

| Bench | median ms | p95 ms | p99 ms | min ms | max ms | variance ms² | stdev ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| Rattle cold debug | 470.281 | 488.423 | 495.456 | 462.657 | 497.214 | 106.892 | 10.339 |
| cargo 1.98.0 cold debug | 159.023 | 163.586 | 166.459 | 152.264 | 167.178 | 12.733 | 3.568 |
| Rattle incremental edit | 1.341 | 1.409 | 1.416 | 1.314 | 1.417 | 0.00119 | 0.0346 |
| cargo 1.98.0 incremental edit | 95.364 | 101.870 | 103.823 | 92.055 | 104.311 | 10.972 | 3.312 |

On this small program, cargo cold debug was faster than Rattle cold debug (median 159 ms vs 470 ms). Rattle incremental edit-to-binary was faster than cargo (median 1.34 ms vs 95.4 ms) and under 100 ms. Both incremental binaries were executed after the timed runs and printed the same bank output.

Binary sizes after the bench: Rattle cold 153576 bytes, Rattle incremental 16952480 bytes, cargo debug 4699816 bytes. The incremental Rattle output is much larger than the cold Rattle output; that size difference is recorded here and was not investigated further.

Raw samples: `compile-bench.csv`, `compile-bench.json`.

## 4. zlib subset

Local 1 MiB inputs only: a patterned file and an xorshift file. No 25 GB corpus download. Level 6. Warmup 2, samples 12. Each timed call is a CLI process reading stdin and writing stdout, so the times include process start. Both codecs used the same timing method. Roundtrip equality was checked on every sample.

Rattle side: faster variant, unproved `-O3 --whole-program`. zlib-rs side: crate 0.6.8, feature `avx512`, driver in `scripts/zlibrs-driver/`, built with rustc 1.98.0 and `RUSTFLAGS="-C opt-level=3 -C target-cpu=native -C lto=fat -C codegen-units=1 -C panic=abort"` plus the matching Cargo release profile. Driver build wall 6.08s, peak RSS 208684 kB.

Throughput below is input MiB / median seconds.

| Input | Codec | compressed bytes | encode median MiB/s | decode median MiB/s |
|---|---|---:|---:|---:|
| patterned 1 MiB | Rattle faster unproved O3 | 9053 | 268.763 | 638.598 |
| patterned 1 MiB | zlib-rs 0.6.8 | 29037 | 214.437 | 664.243 |
| xorshift 1 MiB | Rattle faster unproved O3 | 1048667 | 197.920 | 606.123 |
| xorshift 1 MiB | zlib-rs 0.6.8 | 1048905 | 43.787 | 475.657 |

Encode/decode time summaries (seconds), including p95/p99/min/max/variance, are in `zlib-subset.json`. Per-run rows are in `zlib-subset.csv`.

On these two 1 MiB files, Rattle's unproved faster O3 CLI had higher median encode throughput than zlib-rs. Decode medians were close on the patterned file (638.6 vs 664.2 MiB/s) and higher for Rattle on the xorshift file (606.1 vs 475.7 MiB/s). Compressed sizes differ, especially on the patterned file. This is a small local subset, not Anthropic's held-out 42-file harness.

## 5. What this run did not do

- Did not run the proved zlib verdict build or the assembly variant.
- Did not download Silesia/Canterbury or the 25 GB zlib corpus.
- Did not run Rattle's full test suites.
- Did not recheck backend proofs with AnTT alone.
- Compile-time comparison is one small program on 4 vCPUs, not a large crate graph.

## 6. Files

- `vm-manifest.json`, `binary-hashes.json`
- `report.md` (this file)
- `compile-bench.csv`, `compile-bench.json`
- `zlib-subset.csv`, `zlib-subset.json`
- `scripts/compile_bench.py`, `scripts/zlib_bench.py`, `scripts/zlibrs-driver/`
- `raw/`, `logs/`
