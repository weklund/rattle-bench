# Rattle compiler and zlib benchmark audit (Phase 2A)

Source: `anthropics/rattle` at commit `3237c1496bb7566637d2bacf51c67d8c984d4e56` (committed 2026-12-17 13:59 EST). Files were read through the GitHub API and raw URLs; nothing was cloned. Local copies of the benchmark scripts are in `../src/`. No build or timing was run for this document, so every number below is either quoted from Anthropic's files or read from this box's `/proc` and `df`. Nothing here is a measurement of Rattle.

## 1. Host facts that change the Phase 1 picture

| Item | Value | Source |
|---|---|---|
| CPU | Intel Xeon (generic model string), x86_64, 8 logical CPUs | `lscpu`, `nproc` |
| SIMD | avx2, avx512f/bw/vl, avx512_vbmi, avx512_vbmi2, avx512_vnni, avx512_vpopcntdq present | `/proc/cpuinfo` |
| RAM | 15.6 GiB total, about 13.4 GiB available, no swap | `/proc/meminfo` |
| Disk | `/workspace` 51 GB free, 72% used | `df -h` |
| THP | `always [madvise] never`, so the benchmark's `madvise` requirement holds | sysfs |
| glibc | 2.41 (benchmark needs 2.34 or later) | `ldd --version` |
| Rust on box | rustc 1.85.1 (benchmark pins 1.98.0) | `rustc --version` |

This box is x86-64 and has every AVX-512 feature that `rattle-assembly` asks for (`x86-64-v4+vbmi2+vnni+vpopcntdq`). The blocker is RAM, not architecture. It is a shared container VM, so timings taken here are screening quality only.

## 2. How the compiler is built

### 2.1 `bootstrap.sh` stages

| Stage | Built by | Output |
|---|---|---|
| 0 | Cargo, target `x86_64-unknown-linux-musl` | AnTT (written in Rust) |
| 1 | AnTT runs `reference/stage0/stage0.sh --unproved` | Slow compiler without the prover, from `compiler/cli/bootstrap` |
| 2 | Stage 1 | Full compiler `compiler/cli/rattle`, plus the AnTT image linked in from stage 2 on |
| 3 | Stage 2 | Dev build of the same compiler |
| 4 | Stage 3 | O3 build, guided by checked-in `compiler/cli/rattle/profile.txt` (nothing is measured) |
| 5 | Stage 4 | O3 build again; `diff --recursive` must show stages 4 and 5 equal, byte for byte |

Documented cost: 4 to 6 hours on 12 cores with 32 GiB of memory. `./bootstrap.sh build/rattle` rebuilds from an existing compiler in about 45 minutes; that compiler is then trusted and no stage has a theorem.

Stage 1 parallelism: `steps.sh` sets `JOBS` to the smaller of `nproc` and `MemAvailable / 4.3e6 kB`, because "each job takes up to 4 GiB". On this box that gives `JOBS = 3`.

### 2.2 Is there a lower-RAM or faster path to the `rattle` binary?

- **No prebuilt binary.** The repo has no releases (`gh release list` is empty) and one branch, `main`.
- **No documented way around stage 1.** `reference/stage0/README.md` says: "Resolving `std`'s names takes 17 GB, whatever `JOB_MEMORY` is." Stage 1 runs that reference, so one AnTT process needs about 17 GB. This box has 15.6 GiB total and no swap, so a from-scratch bootstrap is expected to fail or thrash here. `JOB_MEMORY` cannot lower that single step. This is a prediction from the docs, not a tested failure.
- **The only faster path needs an existing `build/rattle`:** `./bootstrap.sh build/rattle`. It skips stage 1, and AnTT is then built with LTO off. It costs about 45 minutes and still runs stages 2 to 5. Its RAM need is not documented. Producing that first binary still needs one machine with 32 GiB or more.
- **Bazel does not build the compiler from nothing.** Bazel builds programs with an existing `rattle`. The documented requirement to use Rattle is 16 GiB of memory and about 10 GB of disk; this box has 15.6 GiB total.
- **Practical route:** build `build/rattle` once on an x86-64 host with at least 32 GiB (a CloudAgent VM if it qualifies), record its SHA-256, and copy only that binary plus the source tree here. Then do program builds on this box. Untested plan.

### 2.3 Debug, O3, and incremental builds

From the usage text in `compiler/cli/src/arguments.rt` and from `bazel/rules.bzl`:

| Mode | How | Notes |
|---|---|---|
| Baseline | `--baseline` | "only the baseline generator, for bootstrapping and testing" |
| Dev ("debug") | default for `build`, `object`, `verdict` | "specializes generic code, inlines small functions and allocates registers, and compiles quickly"; `--fuel` default 1024 |
| O3 | `-O3` | "run every pass, for a release"; optional `--profile FILE`, `--whole-program`, `--no-fallback` |
| Unproved | `rattle build --unproved ...` | `build` checks no proof and requires `--unproved`. One process compiles the whole program; interfaces pass in memory |
| Incremental | `rattle build --unproved --incremental` (or `--watch`) | Reruns for each line of stdin, redoing only what changed. Refused together with `-O3`: "`-O3` takes neither `--incremental` nor `--watch`". So the "<100 ms edit to binary" aim can only describe dev builds. Equivalence to a fresh build "is only tested" |
| Proved | Bazel `rattle_binary`, verdict step | Checks contracts and proofs, then compiles the proved MIR whole. The `.dev` target rechecks only changed proofs and does not link |

An unproved binary links the standard library's code at O3 whatever its own level. So an unproved dev binary is not purely dev code. Binaries carry function names but no line or unwind tables.

### 2.4 Trusted computing base

From `bootstrap/README.md` and `docs/THREAT_MODEL.md`:

- AnTT (kernel, elaborator, cache) and the Rust toolchain that builds it. Nobody has read the AnTT kernel line by line.
- The front end that lowers source to MIR and reads contracts. Trusted to be correct.
- The semantics of MIR, the program logic's definitions, theorem statements, and standard library contracts.
- The x86 and Linux machine model, tested but not proved to match real systems. Assumes x86-64-v3 and Linux 6.18 behavior.
- The driver, Bazel and its caches, and the shell scripts that drive the build.
- The `rattle` executable itself: unverified, statically links AnTT and musl, built without checking proofs. Backend proofs can be rechecked with AnTT alone (`bootstrap/recheck`).
- The borrow checker and proof generator are not trusted, because AnTT checks their output.

Consequence for benchmarking: a `--unproved` build carries no guarantees ("even safe code can corrupt memory"), so every unproved binary we time must pass the same output checks as a proved one. Rattle makes no claims about time or memory use.

## 3. Semantics that decide what "apples-to-apples" means

- Plain Rattle: "Rattle doesn't check for overflows or out of bounds indices at run time. Instead, each of these operators creates a proof obligation."
- Rust dialect (`#![dialect(Rust)]` or `.rs`): "overflows and out of bounds indices panic". Whether the compiler emits runtime checks or discharges them statically is not stated in the files read; check generated assembly before relying on either.
- Panics abort with `SIGILL`, no unwinding. The comparable Rust setting is `panic=abort`.
- Default release Rust keeps bounds checks on slice indexing; overflow checks are off in release. Matching plain Rattle's semantics needs Rust with checks removed or proven unnecessary (`get_unchecked`, iterators, slice patterns), reported as a separate lane.

## 4. The three zlib variants

All three prove the same theorem (`zip/src/lib.rt`). Selected by `bazel build --define=variant=NAME`.

| Variant | Encoder | Decoder | AVX-512 `asm fn` | Processor target |
|---|---|---|---|---|
| `rattle-lean-zip` | `third_party/lean-zip/lean_deflate`, a rewrite of lean-zip's algorithm in Rattle | `third_party/lean-zip/lean_inflate` | none in the lean-zip port (0 `asm fn`) | default x86-64-v3 |
| `rattle-faster` | Anthropic's own `deflate` crate, `Kernels::None` | Anthropic's own `inflate` crate | none used | default x86-64-v3 |
| `rattle-assembly` | same `deflate` crate, `Kernels::Avx512` | same `inflate` crate as `rattle-faster` | 5 in deflate/blocks: `put_wide`, `measure`, `choose`, `hash_pass`, `next_pass` | `x86-64-v4+vbmi2+vnni+vpopcntdq` |

Details:

- The decoder is shared between `faster` and `assembly`. The published decode ratios agree: held-out warm decode over lean-zip-pgo is 4.63 for both. The assembly variant adds nothing to decoding.
- The Adler-32 checksum is `third_party/adler2/checksum`, a port of the Rust crate `adler2`. It has one `asm fn block` written for `x86-64-v4+vbmi2+vnni+vpopcntdq`, with a scalar Rattle body (`rows`) that runs otherwise. Its BUILD file sets `processor = PROCESSOR`, and `PROCESSOR` is the AVX-512 target only for `variant=assembly`. So `rattle-assembly` gets an AVX-512 checksum and the other two get the scalar body. This is inferred from BUILD files; confirm by disassembling the built drivers.
- Rattle-compiled code also uses portable SIMD: `bytes/src/lib.rt` uses `u8x32` compares for match length. SIMD is not exclusive to the assembly variant.
- `lean-zip` vs `faster` is an algorithmic difference. `faster` and `assembly` share one algorithm and differ in kernels and processor target.
- Short inputs: in `deflate/src/lib.rt`, "A short input gets the effort of the next level, since writing its codes takes most of the time" when `level < 10` and `data.len() <= 32768`. This covers the 4 KiB and 32 KiB piece sets. Any compression comparison on pieces must compare output sizes too. Whether the lean-zip port does the same was not checked.
- Bounds checks: all three variants are proved (`#![total]`), and proved plain Rattle code carries no runtime bounds or overflow checks. There is no separate "proof-elided" variant; elision is the default for verified plain Rattle.
- All three benchmark drivers are built by `rattle_binary` with `o3 = True`, `whole_program = True`, `fallback = False`. README: "Our builds have no profile".

## 5. zlib benchmark mechanics

### 5.1 Pipeline (`run.sh`)

1. Build the three Rattle drivers with Bazel (`--define=variant=lean-zip|faster|assembly`), or install them from `PROGRAMS`.
2. Download every pinned tool, codec, and corpus file in `sources.txt` (SHA-256 checked).
3. `unpack.sh`, `corpus.js`, `build.sh` (each skipped if `NAME.done` exists), then `measure.js`, then `report.js`.
4. Record machine state in `results/machine.txt` before and after: load, MHz, cgroup CPU limits, THP, governor, SHA-256 of every program.

Requirements: x86-64 with AVX2, glibc 2.34 or later, THP `madvise`, 25 GB disk, 4 GB memory per core. Builds about 15 minutes; timings "about 35 hours of one core".

### 5.2 How each competitor is built (`build.sh`)

| Codec | Version | Build |
|---|---|---|
| libdeflate | 1.26 | GCC 16.2 and Clang 23.1 separately, `-O3 -DNDEBUG -march=native -flto=auto`, static, PGO |
| ISA-L | 2.32.1 | same, plus NASM 3.02 |
| zlib | 1.4 (as pinned) | same as libdeflate |
| zlib-ng | 2.3.3 | same, `ZLIB_COMPAT=ON`, plus a GCC build without LTO |
| zlib-rs | 0.6.8 | rustc 1.98.0: `-Copt-level=3 -Ctarget-cpu=native -Ccodegen-units=1 -Cpanic=abort -Cllvm-args=-enable-dfa-jump-thread`, `-Clto` on `libz_rs_sys`, PGO; features `std rust-allocator __internal-api avx512 vpclmulqdq` |
| miniz_oxide | 0.9.1 | same rustc flags, `-Clto` on the driver staticlib, PGO; features `with-alloc simd simd-adler32` |
| lean-zip | 2f7a63f | as shipped, `lake build`, Lean 4.35.0-rc2 |
| lean-zip-pgo | same C from Lake | GCC and Clang with the flags above and PGO |

PGO training: the instrumented builds run the benchmark once (`CORPUS=training FILES= REPEATS=1`) on the first MiB of each Silesia file. The Rust crates link with `gcc -O3 -march=native` and `drivers/main.c`.

Rust baseline quality: competent. O3, native CPU, one codegen unit, LTO on the final static library, PGO, panic=abort, AVX-512 features on. Gaps to check: one rustc version only, and PGO trained on 1 MiB slices of Silesia.

### 5.3 How drivers run

Command line: `DRIVER TASK LEVEL [SIZE FILE]..`. Each driver reads each file, times one call, writes the output to stdout and "nanoseconds length" to stderr.

| Aspect | C/Rust drivers (`main.c`) | Rattle driver | lean-zip driver (Lean) |
|---|---|---|---|
| Clock | `clock_gettime(CLOCK_MONOTONIC)` around the call | `std::time::Instant`, read by system calls; README says this adds one syscall per time | `IO.monoNanosNow` |
| Output buffer | 64 MiB `aligned_alloc(64)`, small pages | `Vec::zeroed(64 MiB)` | allocates each output; `inflateSized` zeroes it |
| Pre-touch | if more than one file follows, `memset(output, 1)`, so warm calls skip page faults; a fresh one-file process leaves pages untouched | same rule via `env::args().nth(5)` | not applicable |
| Library state | allocated once outside timing, in 2 MiB-aligned huge pages (`MADV_HUGEPAGE`), never freed | "Our functions allocate theirs in each call" | Lean allocator, `MIMALLOC_PURGE_DELAY=-1` |
| CPU detection | first call on empty input, outside timing; also loads some code | none; `rattle-assembly` "examines nothing, and fails on the wrong processor" | none |

Anthropic lists these asymmetries. Most favor the competitors (state reuse, huge pages, warm-up call, no profile for Rattle). Two favor Rattle (tuned on Zen 5 and a mix like the held-out set; lean-zip must allocate outputs).

### 5.4 Timing design (`measure.js`, `time-batch.js`)

- Inputs: `corpus/*/*`, sorted by size descending, filtered by the `FILES` regex. At least two files are required because one batch warms up on another.
- Batches: files are dealt like cards, largest first, into `min(1 + ceil(total / 64 MiB), n)` batches, shuffled by seed. A warm batch is about 60 MiB.
- Warm: the process first codes another batch's files under 12 MiB, then the measured batch. Fresh: one process per file.
- Experiments: warm zlib, warm raw, fresh zlib. No fresh raw.
- Repeats: default `REPEATS=5`. Published runs used 4 (AMD) and 3 (Intel).
- Within a repeat, a task runs up to 3 times if under a 1 second deadline, so an input gets 5 to 15 samples.
- Codecs run one after another on one core pinned with `taskset -c`; `CORES` may list cores that share no cache. Task order is shuffled per repeat and batch.
- Every timed output is checked: compression output is inflated with Node zlib and compared with the original; decoder output is compared directly. Each decoder must refuse a stream with a corrupted checksum, checked before timing.
- Decoders run on streams from ten encoders and levels: isa-l:1, lean-zip:6, libdeflate:1/6/12, rattle-faster:6, zlib:6/9, zlib-ng:1/6.
- No process codes the same file twice, except a file and a piece of it.
- Memory is not measured.

### 5.5 Statistics (`report.js`)

- Per input and repeat: median of that repeat's samples, converted to MiB/s of uncompressed data.
- Per input: median over repeats. Per codec: geometric mean over inputs. Also a byte-weighted "Total".
- Reported spread is the min to max of per-repeat geometric means. No p95, p99, IQR, or confidence interval.
- Where a codec has several builds (GCC, Clang, no-LTO), the fastest build is picked per row. That favors competitors but is selection on the measured data.
- "Beaten" counts inputs where another codec is faster with output at most 1% longer.

### 5.6 Corpus

- Held out: 42 files from 36 packages, cut at 32 MiB. Kinds: binaries, genomics, JSON, PNG pixels, web text, misc.
- Pieces: from each file, 4 pieces of 4 KiB and 2 pieces of 32 KiB, centered at evenly spaced positions. So 168 files of 4 KiB and 84 of 32 KiB.
- Silesia (12 files) and Canterbury (11 files), which Anthropic tuned on.
- `corpus.sha256` pins 65 whole files. Training set: first MiB of each Silesia file.
- Disclosure: "We didn't tune on them, though we timed most of them before the last changes to the codec and to this benchmark. One change came from those timings: our functions used to allocate their output".

## 6. Apples-to-apples vs apples-to-oranges

| Comparison | Verdict | Why |
|---|---|---|
| Rattle zlib vs libdeflate, ISA-L, zlib, zlib-ng, whole files, warm | Mostly fair, with known offsets both ways | Same driver protocol, same buffers, outputs checked. Offsets listed in 5.3 |
| Rattle zlib vs zlib-rs and miniz_oxide | Mostly fair on the codec, not a language comparison | Both Rust codecs are tuned libraries behind the C driver; this measures library implementations, not Rattle vs Rust as languages |
| Fresh processes, small inputs | Not comparable without adjustment | Fresh Rattle pays per-call state allocation and first-touch; C drivers reuse state and ran a warm-up call. Fresh 4 KiB decode is 0.23x to 0.36x of libdeflate |
| 4 KiB and 32 KiB compression | Check sizes first | Short-input level bump (section 4) may change the level actually used |
| `rattle-assembly` vs others | ISA-specific | Needs AVX-512 with VBMI2, VNNI, VPOPCNTDQ |
| Decode `faster` vs `assembly` | Same decoder | Differences come from noise or the checksum, not decoder assembly |
| Plain Rattle semantics vs default Rust | Different safety checks | Rattle has no runtime bounds or overflow checks; default Rust keeps bounds checks. Report both Rust lanes |
| Compile speed claims (10x debug, <100 ms incremental) | No data published | Aims only; incremental refuses `-O3` |

Published headline numbers to reproduce (held-out, AMD EPYC 9R45, warm, zlib format, ratio to libdeflate), in the order lean-zip / faster / assembly: decode 0.85 / 1.51 / 1.56; level 6 compression 1.02 / 1.69 / 2.10. Fresh decode: 0.84 / 1.28 / 1.31. Fresh 4 KiB decode: 0.23 / 0.35 / 0.36. Intel Xeon 6975P-C held-out warm decode: 0.82 / 1.41 / 1.45. Source: benchmark README, "Results (preliminary)". Anthropic reports about 5% drift between repeats.

## 7. Open questions to settle by running, not reading

1. Does the scalar Adler-32 body really run in `rattle-lean-zip` and `rattle-faster`? Disassemble the three drivers.
2. Does the Rust dialect emit runtime bounds checks? Disassemble a dialect build.
3. Peak RSS of stages 2 to 5 when rebuilding from an existing compiler.
4. Whether an available CloudAgent VM has 32 GiB RAM and x86-64.
