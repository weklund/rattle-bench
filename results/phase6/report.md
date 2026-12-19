# Phase 6: Experiment N — Rattle formal proof and soundness audit

This audit reused the existing Rattle tree. It did not rebuild the compiler.

- Source: `/tmp/rattle-src/rattle` at commit `3237c1496bb7566637d2bacf51c67d8c984d4e56`
- Compiler: `/tmp/rattle-src/rattle/build/rattle`, sha256 `f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0`
- The Bazel copy of that compiler has the same sha256.
- AnTT checker used for the independent recheck: `/tmp/rattle-src/rattle/build/cargo/release/antt`, which printed `antt 0.0.0 (build src-1cdaee743c7e0d3e0b822a8d11d51727b2d718601d1ad90746df933e35073cc1.bid-a4922842f50a601351933bf9d4dd2dd847669db2)`
- `antt-core` was not present under `/tmp/rattle-src/rattle/build/cargo/release/`, so the slow-kernel recheck described in `antt/README.md` was not run.

Counts below are non-empty lines of text files under `/tmp/rattle-src`. The counter skips `.git`, `target`, `build`, `.lake`, `bazel-*`, symlinks, and binary files. Comments and tests are included unless a row says otherwise. Raw tables are in `results/phase6/raw/n1_tcb_counts.csv` and `results/phase6/raw/n1_tcb_counts.json`.

## How big is the trusted base versus verified code?

Rattle's own threat model says proofs are about MIR. The front end, the driver, AnTT, the machine model, and the `rattle` executable are trusted. The backend source and the library proofs are the verified side. The borrow checker and the proof generator are not trusted, because AnTT checks their output.

| Boundary | Files | Non-empty lines | What the docs say |
|---|---:|---:|---|
| AnTT main kernel `kernels/judge` | 45 | 23,754 | Gives `antt check` verdicts. Excluding `/tests/`: 35 files, 19,343 lines. |
| AnTT proved kernel `kernels/proved` | 81 | 19,087 | Rechecked by `antt-core`. Excluding `/tests/`: 77 files, 18,448 lines. |
| AnTT tables `crates/antt-terms` | 43 | 18,598 | Admit, name, and order items. |
| AnTT wire `crates/antt-bytes` | 12 | 2,452 | Part of the path that hands terms to the kernel. |
| AnTT elaborator `crates/antt-elab` | 608 | 620,051 | Decides which statement a text means. Excluding `/tests/`: 320 files, 290,337 lines. |
| AnTT tactics `crates/antt-tactics` | 190 | 77,685 | Excluding `/tests/`: 189 files, 77,144 lines. |
| AnTT CLI `crates/antt-cli` | 5 | 7,283 | |
| AnTT text/cache support `crates/antt-text` | 67 | 59,983 | Excluding `/tests/`: 33 files, 42,283 lines. |
| AnTT session crate `crates/antt` | 340 | 188,813 | Excluding `/tests/`: 4 files, 77 lines. Most of this crate is tests. |
| Rattle front end, `compiler/` excluding `backend/` and `driver/` | 7,200 | 786,930 | Trusted. Source to MIR and contract reading. Excluding `tests`/`test` directories: 5,582 files, 715,407 lines. |
| Rattle driver `compiler/driver` | 259 | 27,870 | Trusted. Excluding `/tests/`: 173 files, 21,415 lines. |
| x86 model, Lean files | 595 | 76,784 | Tested, not proved to match hardware. |
| x86 model, AnTT files | 579 | 123,894 | Assumed equivalent to the Lean model. |
| Verified backend, all text under `compiler/backend` | 13,465 | 2,121,770 | Includes refinement proofs. |
| Backend proof files (`.antt`) | 10,207 | 1,689,932 | |
| Backend source files | 3,258 | 431,838 | |
| Library, all text under `library/` | 3,473 | 534,352 | Contracts and proofs. |
| Library proof files | 2,122 | 392,426 | |

`antt/mathlib` is 11,485 files and 6,049,150 non-empty lines. It is a checked library, not the checker. It is left out of the trusted-base totals above.

The published AnTT overview counts a smaller kernel figure (judge 17,238 plus wire 8,233, counted 2026-12-16 by `tools/front-page/counts.py`, comments and tests excluded). Those published figures are a different measurement from the raw non-empty counts in this audit.

A rough comparison from the raw counts: the trusted Rattle front end alone is 786,930 non-empty lines, larger than the backend source (431,838) and larger than the main AnTT kernel (23,754). The verified side is dominated by proof text: backend `.antt` files are 1,689,932 lines and library proof files are 392,426 lines.

## What open soundness holes exist today?

These are statements from the checked-out documents, not new bugs found by this audit.

### AnTT

`antt/README.md` says `antt check` trusts the fast kernel, the serializer and other code that pass terms to it, any cache from previous runs, enabled native extensions, `libc`, `num-bigint`, `mimalloc`, and the Rust toolchain. It also trusts that the elaborator and plugins transform source into the intended statement. The slow kernel can recheck a theorem with a fresh cache. The proof of that slow kernel is unpublished.

`antt/docs/overview.md` says:

- No person has read the main kernel line by line.
- The main kernel and the elaborator are days old.
- Eight ways to a false statement are open. Two of them are classes, and a stale yes remains.
- The cache is the weakest part.
- `antt report` lists cached items, axioms, holes, extensions, and interface files.
- For a verdict of record, use an empty cache folder or `--no-cache`.

`antt/docs/soundness-record.md` lists the eight open false-statement rows:

| Row | What is still open |
|---|---|
| E291 | A file behind a deep link, in a closed folder, or below a module that does not parse can be missed, so a mount or a leftover interface can stand over it. |
| C116 | What AnTT fills in under an allowed axiom (tactic term, instance, implicit argument, `unfold`) can differ between runs and give a false statement. |
| C93 | A changed axiom can pass the link through steps that were not run again. An interface overwritten in place can also let a false statement through. |
| E280 | A name, operator, fixity, or import can be read otherwise than the rules say, and give a false statement under an allowed axiom. |
| E273 | A host plugin path can make an allowed axiom read otherwise. |
| C104 | A facade or a pass-through module can omit an axiom from the printed list. |
| C117 | A host plugin fallback can make an axiom read otherwise from run to run. |
| C125 | If old step parts cannot be moved away, an allowed axiom over a plugin fallback can read otherwise. |

The same record marks the main-kernel false admissions J2, J3, J4, and J5 as fixed on December 11 and December 14. Those four were closed proofs of false. The overview table says 8 false-statement issues remain open, and that users have met 0 of them.

AnTT does not treat a successful `antt check` as a check of its own implementation. The overview says the proved-kernel theorem is unpublished, covers that kernel's own rules, and is not a proof that the main kernel is consistent.

### Rattle front end and contracts

`rattle/docs/THREAT_MODEL.md` says the front end is best effort and silently miscompiles some programs. A verdict is about the MIR the front end produced. The details page lists the known cases. The silent-miscompile list under `THREAT_MODEL_DETAILS.md` ("It silently runs other code than you would expect") contains 69 bullet items, counted from that file. Later sections list further unproved-build memory bugs and unsafe-code dangling-pointer cases.

Known contract holes that this audit retested are in the next sections. The docs also list stale caches, custom axioms, editing during a build, and unlinked libraries as known holes.

## Did the prover catch the adversarial probes?

Yes. All eight Bazel proved builds failed. The same eight files all compiled with `rattle build --unproved`. Commands, exit codes, and logs are in `results/phase6/raw/n2_probes.json` and `results/phase6/logs/`.

| Probe | Bazel proved | First proved error | `--unproved` build | Unproved run |
|---|---|---|---|---|
| `n2_01_oob_index` | exit 1, 1.699 s | `error: `main` has goals that its tactic doesn't prove` (goal `9 < 3`) | exit 0 | exit 50, no stdout, no stderr |
| `n2_02_signed_overflow` | exit 1, 1.630 s | `error: `main` has goals that its tactic doesn't prove` (goal asks for `2147483648 ≤ 2147483647`) | exit 0 | exit 0, no stdout, no stderr |
| `n2_03_div_by_zero` | exit 1, 1.441 s | `error: `divide` has goals that its tactic doesn't prove` (goal `0 < args.b`) | exit 0 | exit -8, `SIGFPE` |
| `n2_04_false_ensures` | exit 1, 1.589 s | `error: `bump` has goals that its tactic doesn't prove` (goal `result ≡ x + 1` with `result = args.x`) | exit 0 | exit 1 |
| `n2_05_proof_hole` | exit 1, 1.689 s | `error: this hole needs `needs.bump-needs {𝓁}`` | exit 0 | exit 42 |
| `n2_06_non_termination` | exit 1, 1.471 s | `error: `spin` has goals that proofs/ doesn't answer` (includes `loop-smaller`) | exit 0 | still running at the 3 s timeout |
| `n2_07_unsafe_raw_ptr` | exit 1, 1.727 s | `error: no proof can be generated yet for a cast from a number to a pointer, or of a function pointer` | exit 0 | exit -11, `SIGSEGV` |
| `n2_08_broken_caller_requires` | exit 1, 1.640 s | `error: `main` has goals that its tactic doesn't prove` (goal `x ≡ 1` where `x = 2`) | exit 0 | exit 2 |

The prover rejected every probe. The unproved builds did not. Out-of-bounds indexing returned status 50 and printed nothing. Signed overflow returned status 0. Division by zero died with `SIGFPE`. The false postcondition returned 1. The proof-hole program is otherwise correct, and unproved mode returned 42 because unproved mode does not read `proofs/`. The `#[total]` loop did not finish within 3 seconds. The null pointer dereference died with `SIGSEGV`. The caller that passed 2 to a function requiring 1 returned 2.

A correct control, `n4_ok`, built in proved mode (exit 0, 4.616 s) and returned 42.

## Did the documented threat-model traps reproduce?

### Misleading `Some LIMIT` contract

Yes. `n3_01_some_limit` writes:

```text
ensures { elim result [ Some LIMIT ↦ ⊤ | None ↦ ⊤ ] }
```

and returns `Some(0)` while `LIMIT` is 7. Bazel proved mode accepted it: exit 0, 3.765 s, and the build log contains no `warning` line. The unproved binary returned 0, which is the value that is not `LIMIT`.

The honest contract `ensures { result ≡ Some types.LIMIT }` was rejected: exit 1, 1.492 s, `error: `wrapped` has goals that its tactic doesn't prove`, with the goal showing `result = option-Option-make-Some ℕ 0`.

This matches `THREAT_MODEL.md`: `Some LIMIT` in a pattern binds a new variable and matches any `Some`, and the compiler accepts that with no warning.

### FFI axioms

Yes. `bazel build //tests/ffi/verdict:verdict` succeeded in 10.381 s and wrote `bazel-bin/tests/ffi/verdict/verdict.verdict.axioms`. A copy is `results/phase6/raw/n3_ffi_verdict.verdict.axioms`. The file lists seven axioms:

- `verdict::reversed`
- `verdict::address_of`
- `verdict::start_adding`
- `verdict::stop_adding`
- `verdict::htons`
- `verdict::swap_bytes`
- `verdict::reverse_bits`

The file ends with: "No theorem covers the executable. It also trusts the backend, the link, libc and all other code in the image." That is the claim in `THREAT_MODEL.md`.

### Axiom audit of real proved binaries

`bazel build //examples/zlib/benchmark/drivers/rattle:driver --define=variant=assembly` succeeded in 0.726 s from cache. The cached build printed no axiom lines. A fresh rerun of the verdict command also exited 0 in 5.173 s and printed only:

```text
note: this verdict is for `--processor x86-64-v4+vbmi2+vnni+vpopcntdq`, which needs VBMI too, and says nothing of others
```

No `driver.verdict.axioms` file was written. In `driver.theorem`, every `--@ axioms` marker is `--@ axioms []` (30 markers), `"axiom":true` occurs 0 times, and `"axiom":false` occurs 121 times.

`bazel build //examples/exprc/cli` succeeded in 35.574 s. The build log contains no axiom line, and no `cli.verdict.axioms` file was written. `cli.theorem` has 30 `--@ axioms []` markers, 0 `"axiom":true`, and 138 `"axiom":false`.

The `n4_ok` theorem has the same pattern: 30 empty axiom markers, 0 true, 102 false.

So these three proved binaries report no custom axioms. The FFI test is the case that does report axioms, and it says no theorem covers the executable.

## Does independent AnTT rechecking pass and catch tampering?

The proved pipeline checks proofs, and a one-byte change is rejected. The details:

- `rattle theorem` for `n4_ok` was rerun to a fresh output. Exit 0, 2.437 s, empty stdout and stderr. `strace` of that run shows only the `rattle` process. AnTT is invoked inside that binary, not as a separate `antt` executable.
- A standalone `antt check --no-cache` of `phase6_audit/n4_ok/proofs/Lib.antt` exited 2 because that file has no `antt-project.json`. The crate proof is not a standalone AnTT library.
- The independent checker was run on a library that the verdict command actually loads: `antt/lib/native`, whose project mounts `std`. Command: `antt check --no-cache .` in `/tmp/rattle-src/antt/lib/native`. Exit 0, 1.304 s. The log ends with `2 libraries checked together: 121 module(s), 3601 declaration(s) admitted, 0 not, in 1.28 s`.
- `antt report --no-cache .` on the same library exited 0. The JSON verdict is `accepted`. Summed module axiom counts are 0, and summed `with_holes` counts are 0. `trust.assumed` is empty. `trust.clean` is false because the project enables the native extension `nat`. The check log says that extension answered in the checks of 1,900 kernel items.
- A copy of `antt/lib` was made with symlinks followed. One byte of `native/src/Compare.antt` was changed, index 524, from 101 (`e`) to 100 (`d`). `antt check --no-cache .` exited 1 in 1.149 s. The first error is `./src/Compare.antt:21:21: Scope: `falsd` is not in scope; did you mean `false`? (in `is_le`)`.
- Changing the `n4_ok` contract from `result ≡ 42` to `result ≡ 43` made the theorem step exit 1 in 1.807 s: `error: `main` has goals that its tactic doesn't prove`, with the goal showing `known.bump.result` = 42.
- Changing one byte of `proofs/Lib.antt`, `default_tactic` to `default_tactib`, made the theorem step exit 1 in 1.478 s: `error: `bump` has goals that proofs/ doesn't answer`.
- Both source files were restored after the tamper runs. The control binary still returns 42.

The slow kernel `antt-core` was not available in the reused build, so this audit did not recheck the native library with the proved kernel.

## Files

- Probes: `results/phase6/probes/`
- Scripts: `results/phase6/scripts/`
- Raw tables: `results/phase6/raw/`
- Logs: `results/phase6/logs/`
