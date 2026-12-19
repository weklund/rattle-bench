# Rattle claim audit (Phase 1)

Audited Fri Dec 18, 2026, about 5:15 PM ET. Primary sources only. Nothing was built or benchmarked in this phase.

## 1. Verified sources

| Source | URL | Notes |
|---|---|---|
| Repo (primary release) | https://github.com/anthropics/rattle | Title "GitHub - anthropics/rattle". Created 2026-12-17 15:10 UTC (10:10 AM ET). HEAD commit `3237c1496bb7566637d2bacf51c67d8c984d4e56` on `main`. About 6,614 stars at fetch time. |
| Top README | https://github.com/anthropics/rattle/blob/main/README.md | "Research preview. Not maintained and not accepting contributions." Apache 2.0, Copyright 2026 Anthropic PBC. |
| Rattle folder README | https://github.com/anthropics/rattle/blob/main/rattle/README.md | Build, bootstrap, test instructions |
| zlib example README | https://github.com/anthropics/rattle/blob/main/rattle/examples/zlib/README.md | |
| zlib benchmark README and harness | https://github.com/anthropics/rattle/blob/main/rattle/examples/zlib/benchmark/README.md | Results table, methodology, pinned downloads in `sources.txt` |
| zlib plots | rattle/examples/zlib/plots/{compression,decompression}.svg | Labels extracted from SVG text |
| Ray tracer README | https://github.com/anthropics/rattle/blob/main/rattle/examples/ray_tracer/README.md | |
| Guide | https://github.com/anthropics/rattle/blob/main/rattle/docs/GUIDE.md | Bounds-check and overflow semantics |
| Threat model | https://github.com/anthropics/rattle/blob/main/rattle/docs/THREAT_MODEL.md | |

Not found: an Anthropic blog post or announcement. https://www.anthropic.com/research/rattle and https://www.anthropic.com/news/rattle both returned 404. The GitHub releases and tags pages say there are no releases. Coverage found by search (hackernoon, pasqualepillitteri.it, aiholics, cellcog, TMC Insight) and the X post https://x.com/deedydas/status/2133975876870234409 are secondary and were used only to locate the repo.

Verdict on existence: Rattle is real and is Anthropic's. It is a Rust-like, dependently typed language whose contracts are written in AnTT (a dependent type theory and proof assistant in the same repo), with proofs carried down to x86-64 Linux executable bytes via a formal x86/Linux model.

## 2. Toolchain and benchmark availability

- Source is public. There are no prebuilt binaries or releases. You build from source.
- Requirements (rattle/README.md): x86-64 Linux with AVX2, 16 GiB RAM to use it, gcc, Bazelisk installed as `bazel` (Bazel 9.3.1 per `.bazelversion`), rustup, and network. Bootstrapping "takes four to six hours on 12 cores with 32 GiB of memory" and needs the x86-model folder. Command: `(cd ../antt && rustup target add x86_64-unknown-linux-musl) && ./bootstrap.sh`. A rebuild after edits takes about 45 minutes.
- Full test suites: about 90 and 45 minutes on 12 cores, "allow 32 GiB of memory and 100 GB of disk".
- Target: x86-64 Linux only, no glibc. Bazel monorepo, no package registry.
- zlib benchmark suite is included: `rattle/examples/zlib/benchmark/run.sh` fetches pinned codecs and data, builds, times, and writes `report.md`, `timings.csv`, `machine.txt`. It needs 25 GB of disk, 4 GB of memory per core, THP set to `madvise`, glibc 2.34+, and "about 35 hours of one core" for timings. The three Rattle drivers need Rattle's own build.
- Ray tracer benchmark is NOT included: "the benchmark is not included in this repository", and "these measurements used an earlier version of the compiler".
- No compile-time benchmark (debug build or incremental) is published anywhere in the files read.

## 3. Claims extracted

| # | Claim (verbatim gist) | Where | Status as stated | Workload | Numbers | Baseline | Hardware |
|---|---|---|---|---|---|---|---|
| C1 | "aims for 10x faster debug builds than Rust" | Top README, Fast compilation | Stated as an aim, not a result | Debug builds, undefined | None given | Rust, version and flags not given | Not given |
| C2 | "less than 100ms from an edit to a binary in incremental mode" | Top README | Stated as an aim | Incremental build, undefined | <100 ms | None | Not given |
| C3 | "fully verified, self-hosted O3 backend that is competitive with LLVM O3" | Top README, Fast binaries | Asserted, no data in files read | Undefined | None | LLVM O3, version not given | Not given |
| C4 | Verified zlib "decompresses whole files about 1.5x as fast as libdeflate" | Top README, Demos | "preliminary benchmark" | Whole-file decompression | ~1.5x | libdeflate 1.26 | AMD EPYC 9R45 (zlib benchmark README) |
| C5 | zlib held-out, decoding over libdeflate: rattle-lean-zip 0.85, rattle-faster 1.51, rattle-assembly 1.56 | zlib benchmark README table, AMD, warm | Preliminary | 42 held-out files, zlib format | as listed | libdeflate 1.26 | AMD EPYC 9R45 |
| C6 | Same row, fresh processes: 0.84, 1.28, 1.31 | same | Preliminary | same, fresh process | as listed | libdeflate | AMD |
| C7 | Intel held-out decoding over libdeflate, warm: 0.82, 1.41, 1.45; fresh: 0.83, 1.25, 1.27 | same | Preliminary | same | as listed | libdeflate | Intel Xeon 6975P-C |
| C8 | Held-out level 6 compression over libdeflate: 1.02, 1.69, 2.10 (AMD); 1.02, 1.58, 1.73 (Intel) | same | Preliminary | compression at level 6 | as listed | libdeflate | both |
| C9 | Held-out level 1 over ISA-L: 0.60, 1.08, 1.26 (AMD); 0.56, 0.98, 1.00 (Intel) | same | Preliminary | compression level 1 | as listed | ISA-L 2.32.1 | both |
| C10 | Decompression plot (raw format, warm, held-out, AMD), MiB/s of output: rattle-assembly 1880 (1799-1980), rattle-faster 1880 (1801-1977), libdeflate 1179 (1123-1240), isa-l 1071, rattle-lean-zip 1014, zlib-rs 990, zlib-ng 972, miniz_oxide 615, zlib 501, lean-zip-pgo 400, lean-zip 369 | plots/decompression.svg | Preliminary | raw deflate | as listed | several | AMD EPYC 9R45 |
| C11 | Small inputs lose: 4 KiB fresh decoding over libdeflate 0.23, 0.35, 0.36; Canterbury fresh 0.57, 0.91, 0.93 | same table | Stated by Anthropic | small or fresh inputs | as listed | libdeflate | AMD |
| C12 | Ray tracer `fast` "on par with Embree (using AVX-512) on the scenes with millions of spheres and boxes, taking 0.9x to 1.0x as long, and takes 1.2x to 1.6x as long on the small scenes"; BVH build alone "4x to 5x as long on the large scenes" | ray tracer README | Preliminary | 5 scenes, 1280x720, 256 spp | as listed | Embree 4.4 via a vectorized C++ port of their path tracer | "12 vCPUs of a shared Ice Lake Xeon", THP enabled |

Note on C10: 1880 / 1179 = 1.59, which is raw format. The table's zlib-format figure is 1.51 to 1.56. The top-README "about 1.5x" is consistent with either, but it does not say which format.

Rust baselines in the zlib benchmark (only Rust code compared): zlib-rs 0.6.8 and miniz_oxide 0.9.1, built with rustc 1.98.0 (pinned download in sources.txt), flags `-Copt-level=3 -Ctarget-cpu=native -Ccodegen-units=1 -Cpanic=abort -Cllvm-args=-enable-dfa-jump-thread`, `-Clto` on the staticlib crates, profile-guided on parts of Silesia, features `avx512` (zlib-rs) and `simd` (miniz_oxide). These are competent flags. No direct Rattle-vs-Rust application speedup number is published; Rust only appears in the compile-time aim (C1) and as zlib-rs/miniz_oxide competitors in the plots.

zlib baseline C/C++ flags: libdeflate, ISA-L, zlib, zlib-ng built with "GCC 16.2 and Clang 23.1, of which each result has the faster", `-O3 -march=native -flto`, PGO on parts of Silesia.

Rattle side: "O3, with a verdict"; "Our builds have no profile, and only rattle-assembly is for a particular processor" (target `x86-64-v4+vbmi2+vnni+vpopcntdq`).

## 4. Methodological notes and red flags

1. The compile-speed claims viral posts repeat as results (10x faster debug builds, <100 ms edit to binary) are phrased by Anthropic as aims ("aims for"). No measurement is published.
2. "Competitive with LLVM O3" has no supporting numbers in the files read.
3. The zlib numbers are labeled "preliminary". Runs were on "two machines that other programs were using": AMD load 30 to 47 on 96 cores, Intel load 46 to 98 on 192 threads. Four repeats on AMD, three on Intel (default REPEATS is 5). Anthropic says speeds "moved by about 5% either way between repeats".
4. Tuning leakage, disclosed by Anthropic: tuned on Zen 5 and on a mix like the held-out set. "we timed most of them before the last changes to the codec and to this benchmark. One change came from those timings: our functions used to allocate their output, which made decompress slower than libdeflate." So the held-out set influenced at least one design decision.
5. Headline is selective on input size and process mode. Whole files, warm processes favor Rattle (1.51 to 1.56x). Fresh processes drop to 1.28 to 1.31x. Fresh 4 KiB pieces are 0.35 to 0.36x, where "every codec but lean-zip is faster than all of ours".
6. Per-call allocation difference: competitors "reuse their state, which is in huge pages. Our functions allocate theirs in each call", listed as favoring the others.
7. Rattle's default language semantics differ from Rust's: "Rattle doesn't check for overflows or out of bounds indices at run time. Instead, each of these operators creates a proof obligation." In proved builds the check is discharged statically, so verified Rattle binaries carry no bounds or overflow checks. A fair Rust comparison must state whether Rust keeps its release-mode checks or uses `get_unchecked`/wrapping. The Rust dialect instead panics on overflow and out-of-bounds, like Rust.
8. The ray tracer baseline was "tuned ... separately for each scene", Rattle `fast` was "one program ... tuned on all five". Hardware was a shared Ice Lake Xeon, median of at least three runs, ratios vary about 10%. Not reproducible from the repo as shipped.
9. Trust caveats (not performance, but relevant): the frontend from source to MIR is trusted; the `rattle` executable is not itself verified; proofs end at a model of x86 and Linux "whose match with the real ones is tested, not proved"; `--unproved` builds carry no guarantees.
10. Build cost is large relative to this box (see section 5).

## 5. Local box snapshot (read-only)

```
/dev/vdb  188G  154G  25G  87%  /workspace
CPU: Intel(R) Xeon(R) Processor, family 6 model 207, 8 vCPU (1 thread/core), KVM guest
     flags include avx2, avx512f, avx512_vbmi2, avx512_vnni, avx512_vpopcntdq (meets x86-64-v4 requirement for rattle-assembly)
RAM: 15 GiB total, about 13 GiB available, no swap
Kernel: Linux 6.12.115+ x86_64, Debian GNU/Linux 13 (trixie)
THP: always [madvise] never
rustc 1.85.1 (Debian), cargo 1.85.1; no rustup
gcc 14.2.0; clang, g++, llvm-config: missing
bazel/bazelisk: missing; rattle: missing
python3 3.13.5, node v22.20.0, bun present, git 2.47.3
/workspace/rattle-bench did not exist before this audit
```

## 6. Blockers

- RAM: 15 GiB on the box versus 32 GiB required to bootstrap Rattle and run its tests. Building Rattle here is not viable as documented.
- Disk: 25 GB free versus 10 GB for the toolchain, 25 GB for the zlib benchmark work dir, and up to 100 GB for the full test suites.
- Missing: rustup, Bazelisk, clang. The C++ library is not needed for Rattle itself but GCC 14.2 is older than the 16.2 used by Anthropic.
- Hardware differs from Anthropic's (EPYC 9R45 Zen 5, Xeon 6975P-C), and this is a shared KVM guest, so absolute numbers will not match; ratios may.
- Needs Wes: whether to request a build and benchmark run on DGX Spark via Lab DGX Spark Ops (Spark is ARM; Rattle targets x86-64 Linux only, so Spark cannot run Rattle binaries natively), or another x86-64 machine with 32 GiB+ RAM and 100 GB+ disk. Also confirmation of the GitHub source-of-truth repo.

Local copies of the source documents fetched for this audit are in `/workspace/rattle-bench/src/` (about 488 KB).
