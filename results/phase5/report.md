# Phase 5: rewrite simulation, language primitives, and tooling

Empirical audit of Rattle against `rustc 1.98.0`. Every compile result, diagnostic, and timing below comes from a run on this machine. Nothing here is estimated.

## Setup

| Item | Value |
|---|---|
| Branch base | `origin/main` at `b53e88f` |
| Rattle compiler | `/tmp/rattle-src/rattle/build/rattle` |
| Compiler sha256 | `f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0` |
| Rattle source | `/tmp/rattle-src/rattle` at `3237c1496bb7566637d2bacf51c67d8c984d4e56` |
| Rust | `rustc 1.98.0 (88d9e12ae 2026-08-18)` via `rustup run 1.98.0` |
| Runtime pin | `taskset -c 0`, warmup 2, n=10 |
| Rattle builds | `rattle build --unproved`, cwd `/tmp/rattle-src/rattle` |

The compiler was reused. It was not rebuilt.

The requested path `/tmp/rattle-src/rattle/std/` does not exist. The standard library lives under `library/`:

- `library/core/src/lib.rt` (394 `.rt` files under `library/core/src`)
- `library/alloc/src` (40 `.rt` files)
- `library/std/src/lib.rt` (336 `.rt` files under `library/std/src`)

`library/std/src/lib.rt` exports `collections`, `env`, `fs`, `io`, `net`, `panic`, `rc`, `sync`, `thread`, and `lang`. Collections include `hash_map`, `hash_set`, `btree_map`, and `btree_set` (`library/std/src/collections.rt`). `std::sync::mpsc` is a dialect module at `library/std/src/lang/rust/sync/mpsc.rt`. Native code reaches it as `std::lang::rust::sync::mpsc`. `library/core/src/future.rt` defines `Future`. `library/std/src/panic.rt` defines `catch_unwind`, and its body is `Ok(f())`.

## Experiment K — 24 probes

Harness: `results/phase5/scripts/run_phase5.py`. Sources: `results/phase5/probes/`. Raw results: `results/phase5/raw/experiment_k.json` and `experiment_k.csv`. Per-probe logs: `results/phase5/logs/k_*.log`.

A lane passes only when compile succeeds, the process exits 0, and stdout equals the expected text.

| # | Probe | rustc | Rattle `.rs` | Native `.rt` |
|---|---|---|---|---|
| 1 | generics `<T>` | pass | pass | pass |
| 2 | traits + `impl Trait` | pass | pass | pass |
| 3 | `Box<dyn Trait>` / `&dyn Trait` | pass | pass | pass |
| 4 | associated types | pass | pass | pass |
| 5 | enums + exhaustive `match` | pass | pass | pass |
| 6 | closures `Fn` / `FnMut` / `move` | pass | pass | pass |
| 7 | lifetimes `'a` | pass | pass | pass |
| 8 | const generics `[T; N]` | pass | pass | pass |
| 9 | `Result` + `?` | pass | pass | pass |
| 10 | custom `Drop` order | pass | pass | pass |
| 11 | `panic!` + `catch_unwind` | pass | compile, abort | compile, abort |
| 12 | `Box`, `Rc`, `RefCell` | pass | pass | pass |
| 13 | `thread::spawn` + `Arc<Mutex<T>>` | pass | pass | pass |
| 14 | `mpsc` | pass | pass | pass |
| 15 | `AtomicU64` | pass | pass | pass |
| 16 | `async` / `await` + `Future` | pass | pass | pass |
| 17 | `macro_rules!` | pass | pass | pass |
| 18 | `#[derive(Debug, Clone, PartialEq)]` | pass | pass | pass |
| 19 | `extern "C"` `strlen` | pass | needs `--image` | needs `--image` |
| 20 | `unsafe` raw pointer | pass | pass | pass |
| 21 | `HashMap` + `BTreeMap` + `HashSet` | pass | pass | pass |
| 22 | iterator `filter` / `map` / `fold` | pass | pass | pass |
| 23 | `std::fs` + `std::env::args` | pass | pass | pass |
| 24 | TCP loopback | pass | pass | pass |

`#[test]` is separate from the TCP run. `rustc --test` ran `adds ... ok`. `rattle test-list` wrote `c68bed0a6bed0b63 k24tests::adds` for both the dialect file and the native file. There is no `rattle test` step. The runner is described in `tests/runner/README.md` and uses Bazel `rattle_test`.

### Negative checks

All three lanes rejected these programs:

- use after move: dialect says `this value may have been moved` (`logs/k_neg_07_use_after_move_dialect.log`)
- two live `&mut`: dialect says `this is mutably borrowed while it is already borrowed` (`logs/k_neg_07_alias_mut_dialect.log`)
- non-exhaustive match: covered again in Experiment M

### What the failures mean

**Probe 11.** `catch_unwind` exists in `library/std/src/panic.rt` and the call compiles. It does not catch. Dialect stderr is `panicked at .../11_panic_catch.rs:3:9: boom` and the process dies with status -4 (SIGILL, exit 132). Native stderr is empty and the status is also -4. `tests/dialect/README.md` says a dialect panic aborts. rustc prints `true` and exits 0.

**Probe 19.** rustc runs `strlen` and prints `6`. Both Rattle lanes stop at build with:

```
error: the program calls foreign code through `strlen`, so it needs an `--image`
```

`compiler/backend/abi/ffi/README.md` documents the image link (`rattle imports`, `cc`, `rattle link --image`). `rattle build` alone does not produce that executable. `docs/REFERENCE.md` also says `#[link]` is refused.

**Native API differences that the probes had to follow.** These constructs exist, with a different surface from Rust:

- Native `Mutex::lock` returns `MutexGuard` directly (`library/std/src/sync/mutex.rt`). There is no `unwrap`.
- Native `JoinHandle::join` returns `T` (`library/std/src/thread.rt`).
- Native structs and generic closures need `Drop` (`#[derive(Drop)]`, or `F: Drop`).
- Native `main` that prints needs `#[unconfined]`.
- `std::sync::mpsc` is absent from native `library/std/src/sync.rt`. The probe used `std::lang::rust::sync::mpsc`.

## Experiment L — logpulse

App: `results/phase5/logpulse/`. Four modules, 613 lines of idiomatic Rust: `model.rs`, `parser.rs`, `index.rs`, `main.rs`. It reads a log, parses with `Result`/`?` and a typed `ParseError`, aggregates with `HashMap`, a trait, iterators, a closure, and sorting, and prints one JSON line plus a checksum.

Corpus: 100,000 lines, 8,052,386 bytes, sha256 `ced8d39e0c8830c9a6eaec251a83616f721e62013ad400d0dcda3721bc01b5dd`. Generator: `results/phase5/scripts/generate_log.py`. The corpus itself is not committed.

Stdout sha256, identical on all three lanes: `3cc31e8e85d42fce2fb33b1fdab9ce85f4d577f057d4c32c7ccbba396dfdd530`. Stderr is also identical: `services=8 slowest=search p95=380`.

### L1 — drop-in dialect compile

The unmodified Rust sources compiled with `rattle build --unproved -O3`. Error count: **0**. The build printed only `note: this build checks no proof, so no theorem covers it`. Log: `results/phase5/logs/l1-drop-in.stderr`.

### L2 — dialect port

No rewrite was required. `results/phase5/logpulse/dialect/` is a copy of the Rust sources. LOC diff: 0. No Rust idiom was removed or hand-rolled for the dialect build.

O3 Rattle builds used `-O3 --whole-program`. rustc O3 used `-C opt-level=3 -C lto=fat -C target-cpu=native`. Cold-build samples are fresh processes, n=10. Times are seconds.

| Build | median | p95 | IQR |
|---|---:|---:|---:|
| rustc debug | 0.2449 | 0.3015 | 0.0363 |
| rustc O3 | 3.7307 | 3.8825 | 0.1027 |
| dialect debug | 0.5052 | 0.5353 | 0.0166 |
| dialect O3 | 0.8266 | 0.8695 | 0.0358 |
| native debug | 0.5066 | 0.5423 | 0.0251 |
| native O3 | 0.8014 | 0.8560 | 0.0242 |

Incremental rebuild after one edit, n=10:

| Lane | median | p95 | IQR | What was timed |
|---|---:|---:|---:|---|
| rustc debug | 0.1969 | 0.2024 | 0.0026 | fresh `rustc` process after a comment edit |
| dialect `--incremental` | 0.0012 | 0.0013 | 0.0000 | warm session, one stdin line, after adding a function |
| native `--incremental` | 0.0012 | 0.0013 | 0.0010 | same protocol |

The Rattle incremental figure is a warm `rattle build --incremental` session (`docs/REFERENCE.md`: rebuild on Enter, redo only what the edit reaches). It is not a fresh process. A deliberate syntax error in that session returned `failed`, so the session does recheck the edit.

Binary size of the O3 executables:

| Lane | bytes |
|---|---:|
| rustc | 2,269,560 |
| dialect | 262,272 |
| native | 257,728 |

Runtime on the 100,000-line corpus, warmup 2, n=10, CPU 0:

| Lane | median s | p95 s | IQR s |
|---|---:|---:|---:|
| rustc | 0.0433 | 0.0443 | 0.0003 |
| dialect | 0.0299 | 0.0311 | 0.0003 |
| native | 0.0302 | 0.0312 | 0.0003 |

Raw samples: `results/phase5/raw/experiment_l.json`.

### L3 — native port and proof

Native sources are `results/phase5/logpulse/native/`, 616 lines. The port kept the same modules and output. Changes from the Rust sources:

- `main.rt` adds `#![targets("x86_64-linux")]` and `#[unconfined]` on `usage` and `main`.
- Declared structs add `Drop` to their derives.
- `aggregate` adds `F: Drop` on the closure parameter.

`rattle build --unproved -O3 --whole-program` produced stdout and stderr identical to rustc.

Proof did not succeed.

1. An outside Bazel module modeled on `tests/outside` failed before any theorem check: `external/rattle+/bazel/hash_library.sh: No such file or directory`. Log: `logs/l3-bazel-outside.log`.
2. In the Rattle tree, `bazel build //phase5_logpulse:logpulse` typechecked and then failed the theorem. 11 functions had goals that `proofs/` did not answer, including overflow of `total + 1`, float casts in `to_json`, and index goals in the parser. Log: `logs/l3-bazel-proof.log`.
3. Adding the default tactic line that the compiler printed, `pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic`, left 10 functions unproved. `parser-validate_timestamp` was the one the tactic closed. Log: `logs/l3-bazel-proof-auto.log`. Summary: `raw/l3-proof.json`.

The unproved native binary is the one that was benchmarked. No theorem covers it (`docs/GUIDE.md`).

## Experiment M — tooling

Raw: `results/phase5/raw/experiment_m.json`. Help text: `results/phase5/logs/rattle-help.txt`.

### CLI and packages

`rattle --help`, `rattle build --help`, and bare `rattle` print the same usage: `rattle STEP --crate-name NAME --output FILE [OPTION]... INPUT...`. Steps are `build`, `interface`, `codegen-interface`, `shims`, `mir`, `bodies`, `export`, `object`, `imports`, `link`, `interpret`, `expand`, `logic`, `contracts`, `theorem`, `typing`, `verdict`, and `test-list`. There is no `test` step and no Cargo subcommand.

The repository root has `MODULE.bazel` and no `Cargo.toml`. `docs/REFERENCE.md` says there is no package manager. `cargo build` of a local package succeeded with rustc. Passing that `Cargo.toml` to `rattle build` failed with `error: expected NAME=PATH, and found .../Cargo.toml`.

### Editor, format, lint, docs, tests

| Tool | Finding |
|---|---|
| Formatter | `tools/format/README.md`: `bazel run //tools/format/cli:rattle_format` |
| Frame / profile tools | `tools/frames`, `tools/tracer`, `tools/profile`, `tools/stack-depth` |
| LSP | no file matched `language.server`, `lsp-server`, or `tower-lsp` |
| Tree-sitter | no match |
| VS Code plugin | no match |
| Linter | no Rattle linter. `clippy` hits are Rust toolchain pins and `allow(clippy::...)` in compiler sources |
| Doc generator | no `rustdoc` match. Docs are the markdown under `docs/` |
| Test runner | `#[test]` plus `rattle test-list` and Bazel `rattle_test` (`tests/runner/README.md`) |

### Debug and crash

`readelf -S` on the rustc debug binary shows `.debug_info`, `.debug_line`, `.debug_abbrev`, `.debug_aranges`, `.debug_ranges`, and `.debug_str`. The dialect and native Rattle binaries have no `.debug_*` sections. `docs/REFERENCE.md` says executables name their functions and have no line or unwind tables.

`gdb` is not installed. `nm` shows `crashd::main` in the dialect binary. `addr2line -e` of that symbol prints `crashd::main` and `??:?`.

Out-of-bounds index `values[9]` on a 3-element array:

| Lane | status | stderr / stdout |
|---|---|---|
| rustc | 101 | `index out of bounds: the len is 3 but the index is 9`, with file and line, and a note to set `RUST_BACKTRACE=1` |
| dialect | -4 (SIGILL) | `panicked at /tmp/phase5-m/crash.rs:4:20:` then `index out of bounds`. No backtrace |
| native `--unproved` | 0 | stdout `0`, empty stderr. The access was not rejected at run time |

`docs/GUIDE.md` says `rattle build --unproved` makes no guarantees, even for safe code. The dialect panic path is the one that checks the index.

### Targets

`rattle --help` documents `--processor` as `x86-64-v3` (default) or `x86-64-v4+vbmi2+vnni+vpopcntdq` (`compiler/cli/src/arguments.rt`). Compiler crates declare `#![targets("x86_64-linux")]`, including `compiler/driver/src/lib.rt`. `compiler/proving/prover/src/target.rt` names `RattleLanguage.Target.x86_64`.

`logic/semantics/README.md` discusses aarch64 as a future backend concern (`aarch64 will need its LSE instructions`, and aarch64 lacks some syscalls such as `open`). `MODULE.bazel` downloads aarch64 Rust nightlies for the bootstrap toolchain. No compiler or doc file named an `x86_64-windows` or `apple-darwin` target triple. The search for `macos` under the Rattle tree returned no hits.

### Diagnostics

Five bugs, verbatim files in `results/phase5/diagnostics/`.

| Bug | rustc | Rattle dialect |
|---|---|---|
| type mismatch | `error[E0308]: mismatched types`, `expected u32, found &str` | `error: expected u32, found &str` |
| undefined variable | `error[E0425]: cannot find value missing in this scope` | `nothing named missing is in scope` |
| use after move | `error[E0382]: borrow of moved value: text` | `this value may have been moved`, with the move site |
| non-exhaustive match | `error[E0004]: non-exhaustive patterns: Token::Word not covered` | `this match doesn't cover Token::Word` |
| syntax error | `this file contains an unclosed delimiter` | `expected a pattern` at the `{` |

Rattle diagnostics include a span and a caret. They do not include rustc-style error codes or `--explain` links.

## Artifacts

- `results/phase5/scripts/` — probe writer, K harness, log generator, L benches, M audit
- `results/phase5/probes/` — 24 probes in three lanes, plus negative sources
- `results/phase5/logpulse/` — rust, dialect, and native sources
- `results/phase5/raw/` — JSON and CSV
- `results/phase5/logs/` — compiler help, crashes, `readelf`, proof logs
- `results/phase5/diagnostics/` — side-by-side diagnostics
