# Phase 3B: Experiments F and G

Host: CloudAgent VM, 4 vCPU Intel Xeon, L3 335544320 bytes (320 MiB), about 15.6 GiB RAM. Branch base is `origin/main` at `2054bf070bfae17e54c7702a3df69b01dccfeeae`.

Reused binaries, hashes in `raw/binary-hashes.txt`:

- Rattle compiler `/tmp/rattle-src/rattle/build/rattle` sha256 `f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0`
- `rattle-assembly-proved` sha256 `8cd9c9f6383acd2ce65a82634cf020cef479115abbe2eeae9b266d799378c823`
- `rattle-faster` sha256 `f179ed931ab9c90de26d2d00a7514784503b94ce2f7bc66fce7cfe570172febe`

Tools: GCC 13.3.0, Clang 18.1.3, rustc 1.98.0 (`88d9e12ae 2026-08-18`), llvm-profdata 18.1.3, strace 6.8. The default `rustc` on PATH is 1.83.0; every Rust build used `rustup run 1.98.0`.

Gate replay: `gate-replay/bad-record.json` failed `outputs_correct`, `repeats_headline`, and `corpus_hashes`. `gate-replay/good-record.json`, `f1-record.json`, `f2-record.json`, `f2-followup-record.json`, and `g-record.json` passed `results/full-suite/scripts/check_gates.py`.

Every headline number below is a median or a geometric mean of per-file medians from the raw JSON. n, p95, p99, IQR, min, and max are in those files. Warmup 2, samples 10.

## Experiment F1: held-out corpus and PGO

Local held-out corpus: `/tmp/phase3b-heldout`, 13 files, 121237984 bytes. Manifest with sizes and sha256s: `raw/heldout-manifest.json`. Hash check before the bench: 0 failures. No file hash matches Silesia. The corpus is not committed.

Anthropic `examples/zlib/benchmark/corpus.sha256` lists 42 `corpus/held-out/` paths. Those names are in `raw/anthropic-held-out-list.txt`. The official files were inspected as a list and were not downloaded. Training used only `/tmp/bench-corpus/silesia` (12 files).

PGO builds, recorded in `raw/pgo-build.json`:

- libdeflate 1.26, GCC and Clang: `-O3 -DNDEBUG -march=native -flto -fprofile-generate`, train compress and decompress of every Silesia file, then `-fprofile-use`. Clang profiles were merged with llvm-profdata.
- zlib-rs 0.6.8: rustc 1.98.0, `-C profile-generate` then `-C profile-use`, `target-cpu=native`, avx512, fat LTO, `codegen-units=1`, `panic=abort`.

Each PGO driver round-tripped Silesia `dickens` before the held-out run. Held-out round-trips of every codec's own stream and of the common libdeflate-gcc stream matched. Level 6. Warm whole-file encode and common-stream decode. `taskset -c 0`.

| Codec | warm encode MiB/s | warm decode MiB/s | compressed bytes |
|---|---:|---:|---:|
| rattle-assembly-proved | 174.31 | 1892.99 | 35573354 |
| rattle-faster | 173.19 | 1809.13 | 35563658 |
| libdeflate-gcc | 103.10 | 1304.59 | 36422443 |
| libdeflate-clang | 103.40 | 1326.54 | 36422443 |
| libdeflate-gcc-pgo | 102.00 | 1311.92 | 36422443 |
| libdeflate-clang-pgo | 105.43 | 1312.59 | 36422443 |
| zlib-rs | 77.39 | 926.67 | 37461989 |
| zlib-rs-pgo | 79.70 | 970.08 | 37461989 |

On this held-out corpus, `rattle-assembly-proved` warm encode is 174.31 MiB/s and warm decode of the common stream is 1892.99 MiB/s. The fastest libdeflate lane is Clang PGO encode at 105.43 MiB/s and Clang non-PGO decode at 1326.54 MiB/s. zlib-rs PGO moved encode from 77.39 to 79.70 MiB/s and decode from 926.67 to 970.08 MiB/s. libdeflate PGO changed encode by about 1 to 2 MiB/s and left compressed size unchanged. Raw rows: `raw/experiment-f1.csv`, `raw/experiment-f1.json`.

## Experiment F2: fresh 4 KiB decode

48 Silesia 4 KiB pieces, common libdeflate-gcc streams, one piece per process, `taskset -c 0`, warmup 2, n=10. The driver clock is in-process nanoseconds. Fresh decode geomean of per-file medians, from `raw/experiment-f2.json`:

| Codec | fresh decode MiB/s | median in-process ns | median process wall ns |
|---|---:|---:|---:|
| rattle-assembly-proved | 144.99 | 28706 | 658655 |
| rattle-faster | 143.56 | 28740 | 645998 |
| libdeflate-gcc | 287.49 | 13769 | 984631 |
| zlib-rs | 133.65 | 30144 | 1017824 |

libdeflate-gcc fresh decode is 287.49 / 143.56 = 2.00 times `rattle-faster` on this common-stream run. zlib-rs is 133.65 MiB/s, close to Rattle. Process wall time for a Rattle fresh decode is about 0.65 ms, and for libdeflate about 0.98 ms. The published gap is inside the in-process clock. A `/bin/true` process under the same `taskset` had median wall 782171 ns in the follow-up (`raw/experiment-f2-followup.json`).

`strace -c` on one fresh decode of `dickens@0` (`logs/f2-strace-*.txt`):

| Codec | syscalls | mmap | strace time |
|---|---:|---:|---|
| rattle-assembly-proved | 73 | 14 | 0.000000 s |
| rattle-faster | 73 | 14 | 0.000000 s |
| libdeflate-gcc | 93 | 20 | 0.000000 s |
| zlib-rs | 133 | 24 | 0.000000 s |

`/usr/bin/time -v` (`logs/f2-time-*.txt`): Rattle minor faults 131 and 134, RSS 2016 KiB, major faults 0. libdeflate minor faults 155, RSS 3800 KiB. zlib-rs minor faults 189, RSS 2220 KiB. Rattle uses fewer syscalls, fewer minor faults, and less RSS than libdeflate, and its process wall time is lower. Syscalls, faults, and RSS do not account for the in-process gap.

Two calls in one process, median across the 48 pieces, one pass after the timed set (`raw/experiment-f2.json`):

| Codec | first call ns | second call ns |
|---|---:|---:|
| rattle-assembly-proved | 36948.5 | 9438.0 |
| rattle-faster | 39271.0 | 10058.0 |
| libdeflate-gcc | 12528.0 | 9557.5 |
| zlib-rs | 32387.5 | 15004.5 |

The second Rattle call is about 9.4 to 10.1 µs, next to libdeflate's second call at 9.6 µs. The fresh gap is the first timed call.

Follow-up, warmup 2 and n=10, with a libdeflate driver rebuilt from the same sources and the same `libdeflate.a`, except the untimed empty decompress was removed (`libdeflate-gcc-nodummy`, sha256 `d2aefc9f221c449a88759579bc31d7ee0b9965562333ef84c2d60901c41b0c9c`):

| Codec | fresh decode MiB/s | first call ns | second call ns |
|---|---:|---:|---:|
| rattle-assembly-proved | 128.80 | 36292 | 7794 |
| rattle-faster | 125.55 | 37751 | 8230 |
| libdeflate-gcc | 285.40 | 12637 | 9368 |
| libdeflate-gcc-nodummy | 201.70 | 19025 | 9768 |
| zlib-rs | 124.05 | 31985 | 15179 |

Anthropic's C driver allocates the decompressor and runs one empty decode before the timer (`results/phase3b/scripts/libdeflate-driver/main.c`). Removing that dummy call drops libdeflate fresh decode from 285.40 to 201.70 MiB/s and raises the first timed call from 12637 ns to 19025 ns. The second call stays near 9.4 to 9.8 µs. Rattle `zip::decompress` allocates its tables on the call (`examples/zlib/zip/src/lib.rt`). After that first call, Rattle's second call is slightly faster than libdeflate's second call.

The remaining first-call gap against the no-dummy libdeflate driver is 37751 ns versus 19025 ns for `rattle-faster`. On the follow-up fresh geomean, libdeflate without the dummy call is 201.70 / 125.55 = 1.61 times `rattle-faster`. The stock driver's dummy call accounts for the rest of the measured 2.00 to 2.27 times gap. zlib-rs has no dummy call, and its follow-up fresh decode is 124.05 MiB/s, beside `rattle-faster` at 125.55 MiB/s.

The first F2 run and the follow-up differ for Rattle fresh decode (143.56 versus 125.55 MiB/s for `rattle-faster`). Both sets are recorded. libdeflate stayed near 286 MiB/s in both runs.

## Experiment G

Rattle: `build --unproved -O3 --whole-program`. Rust: `rustc 1.98.0 -C opt-level=3 -C lto=fat -C target-cpu=native -C codegen-units=1 -C panic=abort`. Sources are matched dialect `.rs` under `programs/`. Kernel time is the program's own `Instant` clock. Checksums matched on every lane that ran. Warmup 2, n=10. Raw: `raw/experiment-g.csv`, `raw/experiment-g.json`.

### G1 parse, format, and allocation

Experiment C timed only the parse loop. Format ran before `Instant::now`. That split was measured again.

| Workload | Rattle median ms | Rust median ms | Rattle / Rust |
|---|---:|---:|---:|
| parse (`split_whitespace`) | 0.2225 | 0.3542 | 0.628 |
| format with `format!` | 0.9679 | 1.4554 | 0.665 |
| format, manual digits, one reserve | 0.1916 | 0.2411 | 0.795 |
| parse of a preallocated byte buffer | 0.1606 | 0.1724 | 0.931 |
| parse, Rust bump allocator | — | 0.3365 | — |
| 4e6 small `Vec` allocations | 22.4441 | 0.6615 | 33.93 |
| same allocations, Rust bump allocator | — | 85.8778 | — |

Parse checksum `36998467` on every parse lane. Format length `173269`. Allocation checksum `24000022000000`.

The parse ratio on this run is 0.628, with bootstrap 95% interval 0.605 to 0.639. Format is outside that timer, and format itself is also faster on Rattle (0.665). Replacing `split_whitespace` with a walk over a preallocated byte buffer shrinks the parse ratio to 0.931. A Rust bump allocator moves parse from 0.3542 ms to 0.3365 ms and leaves most of the gap to Rattle's 0.2225 ms. The parse gap tracks string splitting more than it tracks the allocator.

The allocation-heavy lane goes the other way. Rattle takes 22.44 ms for 4 million small `Vec` allocations. Rust glibc takes 0.6615 ms. The Rust bump allocator takes 85.88 ms on the same checksum. Rattle's heap is the slow lane on this churn workload.

### G2 pointer chase

`taskset -c 0`. 40 million chase steps. Working set is a `u32` next-array.

This host's L3 is 320 MiB, so the requested 32 to 64 MiB set fits in L3. The in-L3 lane uses 12582912 nodes, 48 MiB of `u32` entries. The past-L3 lane uses 100663296 nodes, 384 MiB of `u32` entries.

| Lane | nodes | Rattle median ms | Rust median ms | Rattle / Rust | ratio 95% interval |
|---|---:|---:|---:|---:|---|
| fits in L3 | 12582912 | 2220.85 | 2190.96 | 1.014 | 0.997 to 1.024 |
| larger than L3 | 100663296 | 5666.23 | 4624.25 | 1.225 | 0.881 to 1.346 |

Both lanes printed the same final index on Rattle and Rust (`10796620` in L3, `85259071` past L3). Inside L3 the medians are within 1.4%, and the interval includes 1. Past L3 the median ratio is 1.225, and the interval is wide: Rattle IQR 744 ms, Rust IQR 1549 ms, Rust max 7525 ms. The past-L3 median favors Rust, and the samples overlap.

### G3 threads

Rattle std exposes `std::thread::spawn` and `JoinHandle::join` (`library/std/src/thread.rt`). The dialect program `programs/g3_thread_repro/main.rs` compiled and printed `7`. The matched workload `programs/g3_threads/main.rs` also compiled.

Each thread runs 8 million xorshift steps. Total work grows with the thread count, so wall time staying flat is the scaling check. Efficiency here is wall time at 1 thread divided by wall time at n threads. Threads were unpinned so they could use the 4 vCPUs. Checksums matched across languages at each thread count.

| Threads | Rattle wall median ms | Rust wall median ms | Rattle efficiency | Rust efficiency |
|---|---:|---:|---:|---:|
| 1 | 17.875 | 18.316 | 1.000 | 1.000 |
| 2 | 17.861 | 18.303 | 1.001 | 1.001 |
| 4 | 18.047 | 18.466 | 0.990 | 0.992 |

Rattle wall time at 4 threads is 18.047 ms, against 17.875 ms at 1 thread. Scaling efficiency is 0.990. Rust efficiency at 4 threads is 0.992. Both runtimes kept wall time nearly constant while total work rose from 8 million to 32 million steps.

## Artifacts

- Scripts: `scripts/`
- Raw: `raw/`
- Logs: `logs/`, including PGO, F1, F2, strace, and `/usr/bin/time -v`
- Programs: `programs/`
- Held-out bytes and compiled binaries stay outside the commit
