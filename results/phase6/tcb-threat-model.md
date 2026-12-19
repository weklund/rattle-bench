# Rattle TCB: Blast Radius ("Assume Breach") and Threat Grammar Analysis

Companion to the [Phase 6 Proof and Soundness Audit](report.md) (Experiment N). This report adds no new measurements. Every count, exit code, row ID and quote below comes from the Phase 6 artifacts in this folder, from \`src/rattle_docs_THREAT_MODEL.md\`, or from the doc extracts in \`logs/n1_doc_extract.txt\`. Where a claim is Anthropic's own statement rather than something we reproduced, the text says so.

- Rattle source audited in Phase 6: commit \`3237c1496bb7566637d2bacf51c67d8c984d4e56\`
- Compiler binary: \`build/rattle\`, sha256 \`f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0\`
- Method: the two transferable parts of a standard threat-model-writer workflow, **trust boundaries with an assume-breach blast radius** and **strict threat grammar statements**, followed by layered mitigations. The cloud and AWS parts of that workflow (service inventories, IAM, OWASP web categories) do not apply to a compiler and proof checker and are left out.

## 0. Executive summary

1. **The prover does its job on ordinary mistakes.** In N2, proved mode rejected 8 of 8 broken programs (out-of-bounds index, signed overflow, divide by zero, false \`ensures\`, proof hole, non-terminating \`#[total]\` loop, unsafe null dereference, broken caller \`requires\`). In N4, a one-byte change to a library file, a contract change from 42 to 43, and a one-byte change to a proof file were all rejected.
2. **The trust base is far larger than the kernel.** The trusted Rattle front end is 7,200 files and 786,930 non-empty lines (5,582 files and 715,407 lines excluding \`tests\`/\`test\` directories). That is larger than the verified backend source (3,258 files, 431,838 lines) and about 33 times the main AnTT kernel (45 files, 23,754 lines; 35 files, 19,343 lines excluding \`/tests/\`).
3. **The worst threats are silent and global.** A bug in the front end, the AnTT elaborator, the AnTT cache or mounts, the AnTT kernel, or the \`rattle\` binary itself can produce a verified-looking verdict for a program that does not do what its source says. Nothing downstream catches it, because every later stage checks the MIR or the terms it was handed.
4. **Two documented traps reproduced on demand.** \`Some LIMIT\` in a contract pattern bound a fresh variable and passed proved mode with 0 warning lines (N3). The FFI verdict \`//tests/ffi/verdict:verdict\` listed 7 axioms and ended with "No theorem covers the executable." (N3).
5. **Real proved binaries were clean, within what we could check.** Proved zlib (assembly variant), \`exprc\`, and the \`n4_ok\` control reported 0 \`"axiom":true\` markers. The independent \`antt check --no-cache\` of \`antt/lib/native\` admitted 3,601 declarations in 121 modules with 0 axioms and 0 holes, but \`trust.clean\` was false because the native extension \`nat\` answered in the checks of 1,900 kernel items. The slow proved kernel \`antt-core\` was not in the reused build, so no proved-kernel recheck was run.

**Bottom line:** the end-to-end guarantee is conditional on a trusted base that is large, young, and partly self-described as unaudited. The cheapest large reductions in risk are procedural and detective (clean-cache verdicts of record, axiom-file gates, warnings on misleading contract patterns, and a differential check of the front end), not new proofs.

## 1. Evidence base and its limits

| Artifact | What it contributes |
|---|---|
| \`report.md\` | Phase 6 narrative, TCB table, N2, N3, N4 results |
| \`raw/n1_tcb_counts.json\`, \`raw/n1_tcb_counts.csv\` | Files and non-empty lines per trust boundary |
| \`raw/n1_summary.json\` | Front end totals with and without test directories |
| \`raw/n1_frontend_bug_count.txt\` | \`section_start_line=285\`, \`bullet_count=69\` for the silent-miscompile list in \`THREAT_MODEL_DETAILS.md\` |
| \`logs/n1_doc_extract.txt\` | Extracted passages from \`antt/docs/overview.md\`, \`antt/docs/soundness-record.md\`, \`antt/README.md\`, \`rattle/docs/THREAT_MODEL.md\`, \`rattle/docs/THREAT_MODEL_DETAILS.md\` |
| \`raw/n2_probes.csv\` | 8 adversarial probes, proved vs \`--unproved\` |
| \`raw/n3_n4_summary.json\`, \`raw/n3_ffi_verdict.verdict.axioms\` | \`Some LIMIT\`, FFI axioms, axiom audit, recheck and tamper tests |
| \`../phase5/report.md\` | Experiment M: unproved native \`.rt\` out-of-bounds read |

Limits that bound every conclusion here:

- **The Rattle source tree is no longer on this box** (\`/tmp/rattle-src\` is gone). The 69 front end bug bullets were counted in Phase 6 but their text is not in the extract, so this report cites the count and the one example in \`THREAT_MODEL.md\` ("picking a different method than you would expect") and does not describe individual bugs.
- **The 8 open AnTT rows are documentation, not our findings.** Phase 6 read them from \`antt/docs/soundness-record.md\`. We did not reproduce any of them.
- **No \`antt-core\` recheck.** The proved kernel was not present, so the strongest independent check Anthropic recommends was not exercised.
- **Counting rules differ from Anthropic's.** Our counts are non-empty lines including comments and tests unless stated. The published AnTT overview gives judge 17,238 plus wire 8,233, counted on 2026-12-16 with comments and tests excluded. Do not mix the two.
- The JSON field \`code_nonempty_loc\` counts files with code extensions. It is not the excluding-tests count, so excluding-tests figures below are taken from \`report.md\` and \`n1_summary.json\`.

## 2. Part 1: Trust boundaries and assume-breach blast radius

### 2.1 Blast radius scale

| Label | Meaning |
|---|---|
| \`SINGLE_CRATE\` | Only the crate or library that contains the fault can carry a wrong theorem. A whole-program verdict may still catch it. |
| \`WHOLE_BINARY\` | One executable's guarantees (memory safety, \`main\`'s contract, termination) can be void, while other verified binaries are unaffected. |
| \`ALL_VERIFIED_BINARIES\` | Every proved binary built with the affected toolchain can lose its guarantee, but the failure is bounded to programs or inputs that hit the fault. |
| \`SILENT_GLOBAL_SOUNDNESS_BREAK\` | A false statement can be accepted as proved, with a normal-looking verdict and no warning, for any program the attacker or accident can shape. The printed evidence (verdict, axiom list) may look clean. |

### 2.2 Trust status labels

- \`TRUSTED / UNVERIFIED\`: the guarantee assumes this code is correct, and nothing checks it.
- \`UNTRUSTED / CHECKED\`: this code may be wrong or adversarial, but a checker validates its output.
- \`VERIFIED\`: this code's source carries a machine-checked proof, relative to the definitions and models it is stated over.

### 2.3 Node table

| # | Node | Size (files, non-empty lines) | Trust status | Assume-breach blast radius | Guarantees that fall | Phase 6 or doc evidence |
|---|---|---|---|---|---|---|
| 1 | Program source, contracts, \`specs/\`, \`lemmas/\` | n/a (user input) | Reviewed by the human; not checked for meaning | \`WHOLE_BINARY\` | Functional correctness as the human reads it | N3: \`ensures { elim result [ Some LIMIT ↦ ⊤ \| None ↦ ⊤ ] }\` accepted, exit 0, 0 warning lines, while the function returned \`Some(0)\` with \`LIMIT = 7\` |
| 2 | Rattle front end (source to MIR, contract reading), \`compiler/\` excluding \`backend/\` and \`driver/\` | 7,200 files, 786,930 lines; excluding \`tests\`/\`test\`: 5,582 files, 715,407 lines | \`TRUSTED / UNVERIFIED\` | \`ALL_VERIFIED_BINARIES\` (silent for affected programs) | Everything, because the proof is about the MIR produced, not the source read | \`THREAT_MODEL.md\`: front end "silently miscompiles some programs". \`n1_frontend_bug_count.txt\`: 69 bullets in the silent-miscompile list. Details page: comparison with an independent compiler on about 26,000 generated programs and 14,000 inference tests found "dozens of bugs, including miscompilations" |
| 3 | Borrow checker and proof generator | not counted separately in N1 | \`UNTRUSTED / CHECKED\` (with one documented caveat) | \`SINGLE_CRATE\` for the documented caveat | Normally nothing: bad output is rejected | N2 probes with wrong programs were rejected. Details page: a returned closure's contract assumes lifetime bounds picked by the borrow checker and \`closures/nested.rt\`, which its maker's theorem does not show |
| 4 | Rattle driver, \`compiler/driver\` | 259 files, 27,870 lines; excluding \`/tests/\`: 173 files, 21,415 lines | \`TRUSTED / UNVERIFIED\` | \`ALL_VERIFIED_BINARIES\` | That the verdict belongs to the crates compiled, that errors are heeded, and that the axiom list is written | Details page trusted-parts table: the prover's steps and command line are trusted for "that what AnTT accepted is the verdict's crates", writing the executable and writing the verdict's axioms |
| 5 | AnTT elaborator, \`crates/antt-elab\` | 608 files, 620,051 lines; excluding \`/tests/\`: 320 files, 290,337 lines | \`TRUSTED / UNVERIFIED\` | \`SILENT_GLOBAL_SOUNDNESS_BREAK\` | That the statement proved is the statement written | Overview: elaborator core "as new as the main kernel". Soundness record row E30 (open, as designed): a pattern's word can bind a variable where a constructor was meant, and the warning misses some cases |
| 6 | AnTT cache, mounts and interface files (\`crates/antt-text\` holds the text and cache support) | \`antt-text\`: 67 files, 59,983 lines; excluding \`/tests/\`: 33 files, 42,283 lines | \`TRUSTED / UNVERIFIED\` | \`SILENT_GLOBAL_SOUNDNESS_BREAK\` | That a yes refers to today's sources | Details page: AnTT calls the cache its weakest part and reports that over half of the false statements it is known to have accepted came through the cache. Open rows E291, C93 |
| 7 | AnTT main kernel \`kernels/judge\`, term tables \`crates/antt-terms\`, wire \`crates/antt-bytes\` | judge: 45 files, 23,754 lines (excluding \`/tests/\`: 35 files, 19,343 lines); tables: 43 files, 18,598 lines; wire: 12 files, 2,452 lines | \`TRUSTED / UNVERIFIED\` | \`SILENT_GLOBAL_SOUNDNESS_BREAK\` | Every \`antt check\` verdict | Overview: no person has read the main kernel line by line; both kernels "only days old". Rows J2 to J5 (main-kernel false admissions) fixed Dec 11 and Dec 14 |
| 8 | AnTT native extensions (\`crates/antt-native\`) | 30 files, 3,336 lines | \`TRUSTED / UNVERIFIED\` when enabled | \`ALL_VERIFIED_BINARIES\` that use the extension | Kernel answers computed by native code | N4: \`trust.clean\` false because \`nat\` "answered in the checks of 1,900 kernel items". \`antt/README.md\` lists enabled native extensions in what \`antt check\` trusts |
| 9 | AnTT proved kernel \`kernels/proved\` and \`antt-core\` | proved: 81 files, 19,087 lines (excluding \`/tests/\`: 77 files, 18,448 lines); \`antt-core\` driver: 20 files, 4,471 lines | Independent recheck path; its Lean soundness proof is unpublished | Detective control, not on the default verdict path | Nothing by itself; its absence removes a check | N4: \`antt-core\` not present in the reused build, so not run |
| 10 | Tactics \`crates/antt-tactics\` | 190 files, 77,685 lines; excluding \`/tests/\`: 189 files, 77,144 lines | Mostly \`UNTRUSTED / CHECKED\`: the kernel checks the terms tactics produce. Inferred content inside an allowed axiom is the exception | \`SILENT_GLOBAL_SOUNDNESS_BREAK\` when inference sits in or beneath an allowed axiom | Meaning of custom axioms | Overview line 56 of the extract: an elaborator or tactic fault cannot get an ill-typed term past a sound kernel, but "it can change which statement is proved". Row C116 |
| 11 | Logic definitions and theorem statements, \`rattle.logic\` | 2,111 files, 351,612 lines | \`TRUSTED / UNVERIFIED\` (statements are read, not proved) | \`ALL_VERIFIED_BINARIES\` | What "meets its contract" and "no undefined behavior" formally mean | \`THREAT_MODEL.md\`: definitions trusted, including standard library contracts that rule out heap overflows, use after free and double frees |
| 12 | Verified backend, \`compiler/backend\` | all text: 13,465 files, 2,121,770 lines; source: 3,258 files, 431,838 lines; \`.antt\` proofs: 10,207 files, 1,689,932 lines | \`VERIFIED\` (source, relative to MIR semantics and the machine model) | \`ALL_VERIFIED_BINARIES\` if the proof or its statement is wrong | MIR to machine-code preservation | Details page: the December 2026 AI audit found no miscompilation in a proved build's backend without foreign code, and did not cover AnTT or the x86-64 model |
| 13 | x86-64 and Linux model | Lean: 595 files, 76,784 lines; AnTT: 579 files, 123,894 lines | \`TRUSTED / UNVERIFIED\` (tested, not proved against hardware) | \`ALL_VERIFIED_BINARIES\` on affected hardware or kernel states | That proved machine code behaves on the real CPU and kernel as modeled | \`THREAT_MODEL.md\`: Lean version tested, often on an emulated processor, not proven to match real systems; AnTT version assumed equivalent; model known to miss some rare executions |
| 14 | \`rattle\` executable and bootstrap, \`rattle.bootstrap\` | 253 files, 44,512 lines | \`TRUSTED / UNVERIFIED\` | \`SILENT_GLOBAL_SOUNDNESS_BREAK\` | The compiler binary acts as its verified source does | Details page: backend proof is of its source; "the binary that you run is built with no verdict". \`rattle\`'s own verdict is the weaker foreign-code kind and lists AnTT's functions as "about 140 axioms"; the bootstrap's binary is not made by that verdict |
| 15 | Bazel, build rules and caches, \`rattle.bazel\` | 28 files, 1,970 lines | \`TRUSTED / UNVERIFIED\` | \`ALL_VERIFIED_BINARIES\` | That cached results match current sources | \`THREAT_MODEL.md\`: Bazel, build rules, caches and SHA-256 trusted; prechecked proofs add trust in whatever produced them. Details page: a hostile Bazel module can make any claim pass |
| 16 | Linker, libc, foreign code | not counted (outside the tree or unverified) | \`TRUSTED / UNVERIFIED\` when present | \`WHOLE_BINARY\` | Everything for that binary if any FFI axiom is false | N3: 7 axioms in \`n3_ffi_verdict.verdict.axioms\`, closing line "No theorem covers the executable. It also trusts the backend, the link, libc and all other code in the image." |
| 17 | Build mode flag \`--unproved\` | n/a | No guarantee claimed | \`WHOLE_BINARY\` | All guarantees, by design | N2: all 8 broken programs compiled with exit 0. Experiment M: native \`--unproved\` out-of-bounds read exited 0 and printed \`0\` |

Library figures for context: \`library/\` holds 3,473 files and 534,352 lines, of which proof files are 2,122 files and 392,426 lines. Standard library contracts are trusted statements (node 11). \`antt/mathlib\` (11,485 files, 6,049,150 lines) is a checked library, not part of the checker.

### 2.4 Trust-boundary flow

\`\`\`mermaid
flowchart TD
    SRC["Program source and contracts<br/>human reviews meaning"]
    FE["Rattle front end: source to MIR, contract reading<br/>TRUSTED, 786,930 lines"]
    PG["Borrow checker and proof generator<br/>UNTRUSTED, output checked"]
    DRV["Driver and prover steps<br/>TRUSTED, 27,870 lines"]
    ELAB["AnTT elaborator<br/>TRUSTED, 620,051 lines"]
    CACHE["AnTT cache, mounts, interfaces<br/>TRUSTED, weakest part per AnTT"]
    KER["AnTT main kernel judge plus tables and wire<br/>TRUSTED, 23,754 lines kernel"]
    NAT["Native extensions, e.g. nat<br/>TRUSTED when enabled"]
    CORE["antt-core proved kernel recheck<br/>detective, not run in Phase 6"]
    BE["Verified backend<br/>VERIFIED source, 431,838 lines"]
    MODEL["x86-64 and Linux model<br/>TRUSTED, tested not proved"]
    BIN["rattle executable and bootstrap<br/>TRUSTED, built with no verdict"]
    BAZEL["Bazel, rules, caches<br/>TRUSTED"]
    LINK["Linker, libc, foreign code<br/>TRUSTED when FFI present"]
    EXE["Final executable"]

    SRC --> FE --> PG --> DRV --> ELAB
    ELAB --> CACHE --> KER
    NAT --> KER
    KER -. optional recheck .-> CORE
    DRV --> BE --> EXE
    MODEL --> BE
    LINK --> EXE
    BIN -. runs .-> FE
    BIN -. runs .-> DRV
    BIN -. contains .-> KER
    BAZEL -. orchestrates .-> DRV

    classDef trusted fill:#f8d7da,stroke:#a00,color:#000;
    classDef checked fill:#d4edda,stroke:#080,color:#000;
    classDef verified fill:#cce5ff,stroke:#004085,color:#000;
    class FE,DRV,ELAB,CACHE,KER,NAT,MODEL,BIN,BAZEL,LINK trusted;
    class PG,CORE checked;
    class BE verified;
\`\`\`

Choke points, in order of concern:

1. **Front end (node 2).** Largest trusted component. A wrong MIR is proved correctly.
2. **AnTT elaborator plus cache and mounts (nodes 5 and 6).** Decide which statement is proved and whether a yes is current.
3. **\`rattle\` binary (node 14).** Runs every stage above and is itself unverified.
4. **Kernel and native extensions (nodes 7 and 8).** Smallest trusted checker, but young and unread line by line.
5. **Machine model and linker or FFI (nodes 13 and 16).** Sit between the proof and the real machine.

### 2.5 Assume-breach walkthroughs

- **Assume the front end is breached.** Source says method A, MIR calls method B. The proof generator proves B's MIR, AnTT checks that proof, the backend compiles B correctly, and the verdict says verified. The human reviewed A. Blast radius: every program that hits the bug. Evidence: 69 listed silent-miscompile cases (documented, not reproduced by us).
- **Assume the cache is breached.** A yes from an earlier state of the sources is reused. The kernel correctly checks terms that no longer correspond to the current text. Blast radius: silent and global. Evidence: Anthropic's statement that it used an earlier stale-cache fault to verify a false contract by running prover steps by hand, and that the ways found are now refused, "but there may be others".
- **Assume a custom axiom is misread.** The axiom prints as its true reading while proofs use its false one. Blast radius: silent and global for builds that allow that axiom. Evidence: Anthropic's statement that a contrived axiom verified a false contract, "including under Bazel". Our axiom audit found 0 custom axioms in proved zlib, \`exprc\` and \`n4_ok\`, so those three binaries are outside this path as built.
- **Assume the kernel is breached.** Any term can be admitted. Blast radius: silent and global. Evidence: four main-kernel false admissions (J2 to J5) were found and fixed on Dec 11 and Dec 14, which shows the class is real and recent.
- **Assume an FFI axiom is false.** One false axiom voids every guarantee of that binary, memory safety included (details page). Blast radius: that binary. Evidence: N3 FFI verdict lists 7 axioms.
- **Assume \`--unproved\` is used in place of a proved build.** No guarantee applies, even to safe code. Blast radius: that binary. Evidence: N2 and Experiment M.

## 3. Part 2: Threat grammar catalog

Format: "A **[threat source]** who **[preconditions]** can **[action]** which leads to **[impact]** of **[asset]**, resulting in **[consequence]**."

Impact words are adapted from STRIDE to proof systems: **Spoofing** (a verdict or axiom list presents a claim as checked when it is not), **Tampering** (the proved statement or program differs from the one written), **Repudiation** (no record shows what was actually checked), **Information disclosure** (not central here), **Denial of service** (progress or availability lost), **Elevation** (unproved or foreign code gains the trust of proved code).

Evidence labels: **REPRODUCED** means Phase 6 or Phase 5 ran it. **DOCUMENTED** means Anthropic states it and we did not reproduce it.

### CRITICAL

**T1. Stale cache or overwritten interface accepts a false theorem** (rows E291, C93). DOCUMENTED.
A **stale build state, or a careless or adversarial author of library files** who **has a kept AnTT cache, a leftover interface, or steps that were not run again after an axiom or library changed, or a file behind a deep link, in a closed folder, or below a module that does not parse** can **get a yes that rests on an earlier or different reading of the sources** which leads to **spoofing and tampering** of **the verdict for a proved binary**, resulting in **a false contract verified with a normal-looking verdict**.
Evidence: C93 says a link holds an axiom by its name alone, so "⊥ is accepted with empty caches", narrowed on Dec 13 to steps not run again and to hosts. E291 says a path AnTT cannot look at lets "a mount [be] served another library's folder, or an interface stand for a text that is there". \`THREAT_MODEL.md\` says Anthropic used an earlier stale-cache fault to verify a false contract by hand.

**T2. Inferred custom axiom, plugin fallback, or hidden axiom omission** (rows C116, E280, E273, C104, C117, C125). DOCUMENTED.
A **contrived or careless custom axiom, or a host plugin** who **relies on something AnTT fills in (a tactic term, instance, implicit argument, or \`unfold\`) in or beneath an allowed axiom, or on a plugin fallback, a missing library root file, or a facade that passes names on** can **make the axiom read differently between runs, steps, or library orders, or leave it off the printed axiom list** which leads to **spoofing and tampering** of **the axiom list and the verdict**, resulting in **a false axiom proving any contract while the printed type reads as true**.
Evidence: C116 is a class where "⊥ is accepted in one run and refused in another". C104: an axiom "that nobody accepted passes unlisted". Details page: such an axiom gave a false verdict "which printed the axiom's true reading while the proofs used its false one", and a contrived axiom verified a false contract "including under Bazel".

**T3. Trusted front end silently miscompiles.** DOCUMENTED.
A **front end bug (or an author who happens to write a program that triggers one)** who **writes source that the front end lowers to different MIR than the source means, or reads a contract differently** can **have the wrong program or statement proved and compiled with no error** which leads to **tampering** of **the link between reviewed source and verified MIR**, resulting in **a verified binary that does something other than its reviewed source, while memory-safety of the MIR may still hold**.
Evidence: \`THREAT_MODEL.md\`: "silently miscompiles some programs, for example by picking a different method than you would expect". 69 bullets in the silent-miscompile list (\`n1_frontend_bug_count.txt\`). Front end is 786,930 non-empty lines. The December 2026 AI audit found about 40 front end bugs and says some are still open and unlisted.

**T4. Soundness bug in the unaudited fast kernel or a native extension.** DOCUMENTED (history), with N4 observation.
A **kernel or native-extension bug** who **meets a term or computation that the new kernel mishandles** can **admit an ill-typed or false term** which leads to **elevation and spoofing** of **every \`antt check\` verdict**, resulting in **false theorems accepted across all proved binaries**.
Evidence: overview says no person has read the main kernel line by line and both kernels are "only days old". J2 to J5 were main-kernel false admissions fixed Dec 11 and Dec 14; the Phase 6 report describes them as closed proofs of false. \`antt/README.md\` notes hosts must build with \`overflow-checks = true\` so wrapping arithmetic does not yield proofs of ⊥. N4: the \`nat\` extension answered in the checks of 1,900 kernel items, and \`trust.clean\` was false.

**T5. Unverified foreign code axiom voids all binary guarantees.** REPRODUCED (N3).
A **foreign function (C, libc, or other linked code), or an author who writes its contract** who **links foreign code into a proved program** can **behave differently from the axiom written for it** which leads to **elevation** of **unverified code into the proved binary's trusted base**, resulting in **loss of every guarantee for that executable, memory safety included, if the axiom is false**.
Evidence: \`//tests/ffi/verdict:verdict\` built (exit 0, 10.381 s) and listed 7 axioms: \`verdict::reversed\`, \`verdict::address_of\`, \`verdict::start_adding\`, \`verdict::stop_adding\`, \`verdict::htons\`, \`verdict::swap_bytes\`, \`verdict::reverse_bits\`. The file says each also assumes its result is valid at its type and that it does not exit unless unconfined, and ends "No theorem covers the executable." Note that \`swap_bytes\` is declared with \`#[link_name = "htons"]\`, so the axiom name and the linked symbol differ, which is exactly why the details page says to read the printed lines.

### HIGH

**T6. Misleading or vacuous contract passes with no warning.** REPRODUCED (N3).
A **careless or adversarial contract author** who **writes an uppercase name such as \`LIMIT\` inside a pattern like \`Some LIMIT\`** can **bind a fresh variable that matches any \`Some\`** which leads to **spoofing** of **the contract a reviewer reads**, resulting in **a proved program whose verified contract says less than it appears to**.
Evidence: \`n3_01_some_limit\` passed Bazel proved mode, exit 0, 3.765 s, 0 warning lines, returning \`Some(0)\` with \`LIMIT = 7\`. The honest form \`ensures { result ≡ Some types.LIMIT }\` was rejected, exit 1, 1.492 s. Soundness record E30 notes the related AnTT warning misses some cases.

**T7. \`--unproved\` builds skip safety checks silently on native \`.rt\`.** REPRODUCED (N2, Experiment M).
A **developer or build script** who **builds with \`rattle build --unproved\`, or ships an unproved binary believing safe code is still checked** can **run code with no bounds or overflow checks and no proof** which leads to **tampering and elevation** of **program memory and outputs**, resulting in **silent wrong results instead of a trap**.
Evidence: N2 unproved out-of-bounds index exited 50 with no output; signed overflow exited 0; divide by zero died with SIGFPE; null dereference died with SIGSEGV; the \`#[total]\` loop was still running at the 3 s timeout. Experiment M: native \`--unproved\` out-of-bounds read exited 0 and printed \`0\`, while the dialect aborted with SIGILL and \`rustc\` exited 101 with a message.

**T8. Unverified \`rattle\` binary, bootstrap, and Bazel caches.** DOCUMENTED.
A **bootstrap or toolchain fault, a corrupted cache, or a hostile Bazel module** who **controls how the compiler binary or cached build outputs are produced** can **produce a compiler or verdict that does not match the verified source, or reuse results that no longer match** which leads to **tampering and spoofing** of **every verdict the binary issues**, resulting in **proofs accepted that the verified source would reject**.
Evidence: details page: the backend's proof is of its source and "the binary that you run is built with no verdict"; the bootstrap is trusted not to "give a compiler that doesn't match its source, and that can pass any proof, its own included". \`rattle\`'s own verdict lists AnTT as foreign code with about 140 axioms. A hostile Bazel module "can make any claim pass". N4: \`strace\` of \`rattle theorem\` showed only the \`rattle\` process, so AnTT runs inside that binary.

### MEDIUM

**T9. x86-64 and Linux model diverges from the real machine.** DOCUMENTED.
A **hardware erratum, microcode difference, different kernel release, or unusual process environment** who **runs a proved binary outside the model's assumptions** can **produce behavior the model does not describe** which leads to **tampering** of **the step from proved machine code to real execution**, resulting in **guarantees that do not hold on that run**.
Evidence: \`THREAT_MODEL.md\` assumes x86-64-v3 and Linux 6.18 behavior; nothing checks these at run time; assumptions include no debugger, never opening special files such as \`/proc\`, descriptors 0, 1 and 2 open, no blocking seccomp filter, and only certain signals. The model is known to miss some rare executions. The Lean model is 76,784 lines and the AnTT model 123,894 lines.

**T10. Stack overflow satisfies any postcondition.** DOCUMENTED.
A **program with deep or unbounded call depth, or a caller that lowers the stack limit** who **overflows the stack** can **abort before producing a result** which leads to **denial of service** of **progress**, resulting in **a contract that holds vacuously because the program never finishes**.
Evidence: \`THREAT_MODEL.md\`: the backend's theorem allows a stack overflow at any call, so a program that overflows its stack "immediately satisfies any contract", and you still need to run it to know it makes progress.

**T11. Edits during verification, stale \`.axioms\` files, and unlinked libraries.** DOCUMENTED.
A **developer editing during a build, a tool overwriting outputs, or a consumer of a library that builds on its own** who **relies on a result produced while files changed, on an \`.axioms\` file on disk, or on a library's contracts before a whole-program verdict** can **use a verdict or contract that describes other text or assumes unproved modules** which leads to **tampering and repudiation** of **the record of what was verified**, resulting in **reliance on a false or outdated claim**.
Evidence: \`THREAT_MODEL.md\` lists editing during a build and unlinked libraries as known holes. Details page: a stale \`.axioms\` file can be left if another tool writes over a verdict's executable, and a library that builds may still have a false contract because its proofs assume contracts of unproved modules.

### Coverage check

| Class | Threats |
|---|---|
| AnTT cache, mounts, interfaces | T1, T11 |
| AnTT axioms, plugins, printed lists | T2 |
| Front end lowering and contract reading | T3, T6 |
| Kernel and native extensions | T4 |
| FFI and linker | T5 |
| Build mode | T7 |
| Compiler binary, bootstrap, build system | T8 |
| Machine model | T9 |
| Resource exhaustion semantics | T10 |
| Library and build workflow | T11 |

## 4. Part 3: Layered mitigations

These are recommendations for Anthropic or an adopter. None has been implemented or tested by us.

### T1. Stale cache or overwritten interface (CRITICAL)

- **Preventative:** Make verdicts of record use a fresh cache. AnTT's overview already says: for a verdict of record, use an empty cache folder of its own or \`--no-cache\`. Add a Bazel rule or flag that forces this for release verdicts. Write interface files by replace-not-overwrite, since the overview warns that ⊥ can pass if an interface or record was overwritten in place while read.
- **Detective:** Run \`antt report --no-cache\` and fail if it lists cached items or interface files from other builds. Compare verdicts from a warm cache and a clean cache in CI. Recheck with \`antt-core\` where available (not available in our Phase 6 build).
- **Corrective:** After any library change or move, delete old files and all checked files including each step's \`.cache\` folder, and rebuild every step, as \`THREAT_MODEL.md\` instructs. Rebuild verdicts of record in a clean chroot or fresh checkout.

### T2. Inferred custom axiom, plugin fallback, hidden omission (CRITICAL)

- **Preventative:** Prefer zero custom axioms. Our audit found 0 in proved zlib, \`exprc\` and \`n4_ok\`, so this is achievable for real programs. Where a custom axiom is needed, write out every inferred part explicitly and list libraries in the same order everywhere, as Anthropic advises. Disallow host plugins in verdicts of record.
- **Detective:** CI gate that fails when \`NAME.verdict.axioms\` exists and is non-empty, unless each axiom is on an allowlist that a human signed off. Print axioms with \`antt print --standalone\` style expansion and diff them across two library orders.
- **Corrective:** Treat any axiom-bearing verdict as conditional. Re-verify after pinning library order, and withdraw the verified label if the axiom list changes between builds.

### T3. Front end silent miscompilation (CRITICAL)

- **Preventative:** Shrink the trusted front end over time by verifying lowering passes, or by narrowing the accepted language for verified builds. Until then, freeze the front end version per release and track the 69 listed cases as regression tests.
- **Detective:** Differential testing of the front end against an independent compiler and a MIR interpreter. Anthropic already compared against an independent compiler on about 26,000 generated programs and 14,000 inference tests; extend generation to floats, threads, linear types and lifetime parameters, which that generator did not make. Add an independent MIR pretty-printer so a reviewer can read the MIR that was actually proved. Fuzz with programs seeded from the listed miscompile patterns.
- **Corrective:** When a miscompile is found, re-verify every released binary built with the affected front end, and publish which programs are affected.

### T4. Kernel or native extension bug (CRITICAL)

- **Preventative:** Keep native extensions off for verdicts of record where possible, or require \`--allow-native-ext\` to be explicit and logged. Build AnTT with \`overflow-checks = true\`.
- **Detective:** Recheck with the proved kernel through \`antt-core\`. Cross-check with an independently written checker. Require \`trust.clean\` true, or a reviewed explanation, in \`antt report\` output.
- **Corrective:** Maintain a public soundness record with fix dates (Anthropic already does) and re-verify released binaries after each kernel fix.

### T5. Foreign code axioms (CRITICAL)

- **Preventative:** Keep foreign code out of verified binaries where possible. Where needed, give imports precise clauses, prefer \`&mut\` parameters over raw pointers, and use \`requires*\` for memory, as the details page advises.
- **Detective:** Fail CI on any non-empty \`*.verdict.axioms\` unless allowlisted. Review each printed axiom with its type and relied-on definitions, including \`link_name\` aliases. Go by printed axioms rather than the \`.axioms\` file, which can be stale.
- **Corrective:** Isolate foreign code in a separate process with a narrow, checked interface instead of in-process \`extern "C"\`, so a fault cannot corrupt proved memory directly.

### T6. Misleading contract (HIGH)

- **Preventative:** Warn or error on uppercase or constant-like names that bind a fresh variable in contract patterns. E30 shows a warning exists in AnTT but misses some cases, so close those gaps.
- **Detective:** Add a contract lint that prints the elaborated contract, with resolved names, for review. Require reviewers to sign off on elaborated contracts, not source text.
- **Corrective:** Add each reproduced misleading pattern to a regression suite. Our \`n3_01_some_limit\` and \`n3_01b_honest_limit\` probes in \`probes/\` can serve as seeds.

### T7. \`--unproved\` builds (HIGH)

- **Preventative:** Make \`--unproved\` print a prominent banner in the binary's startup or at least in build output, and refuse it in release profiles by default.
- **Detective:** CI gate that fails if a shipped artifact was built with \`--unproved\`. Record build mode in the binary or a manifest.
- **Corrective:** Keep runtime checks on in unproved native builds where feasible, so out-of-bounds reads trap as the dialect does instead of returning \`0\`.

### T8. Compiler binary, bootstrap, Bazel (HIGH)

- **Preventative:** Pin the \`rattle\` binary by sha256 (Phase 6 recorded \`f33002fb...\`). Do not depend on untrusted Bazel modules; copy untrusted library files under your own build file, as the details page advises.
- **Detective:** Rebuild the compiler independently and compare binaries or verdicts. Use the bootstrap recheck, noting the details page says it covers only the \`verified\` that it builds.
- **Corrective:** Rebuild from a clean checkout and empty caches when a verdict is disputed.

### T9 to T11 (MEDIUM)

- **T9:** Run proved binaries on the assumed CPU and kernel; add startup checks for descriptors 0, 1 and 2 and seccomp where practical; keep hardware errata in the release checklist.
- **T10:** Test for progress on real inputs and bound recursion depth; document stack limits for setuid or constrained deployments.
- **T11:** Do not edit during verification; rely on printed axioms; rely on library contracts only from a verified whole program.

## 5. Part 4: Priority roadmap

Ranking uses **blast radius x likelihood**. Both are qualitative judgments from the evidence above, not measured rates. Likelihood notes: the 8 open AnTT rows are described by the overview as unmet by users (0 met), and most need made-up texts or builds, which lowers their likelihood. Front end miscompiles and misleading contracts are ordinary-code risks, which raises theirs.

| Rank | Item | Threats | Blast radius | Likelihood (qualitative) | Why here |
|---|---|---|---|---|---|
| 1 | Launch blocker: clean-cache verdicts of record plus \`antt report\` gate | T1, T11 | Silent global | Low to medium; cache is AnTT's weakest part by its own account | Procedural, cheap, directly targets the documented weakest part |
| 2 | Launch blocker: axiom gate on \`*.verdict.axioms\` and no custom axioms or plugins by default | T2, T5 | Silent global (T2), whole binary (T5) | Low for T2 without custom axioms; certain loss of end-to-end theorem for T5 | Cheap CI check; real proved binaries already have 0 custom axioms |
| 3 | Launch blocker: front end differential testing and MIR review output | T3 | All verified binaries, silent | Medium; 69 listed cases, more found by every search per Anthropic | Largest trusted component; biggest TCB reduction per unit of review effort comes from shrinking or independently checking it |
| 4 | Launch blocker: ban or flag \`--unproved\` artifacts | T7 | Whole binary | Medium; easy to do by accident | Trivial to enforce; silent wrong results observed |
| 5 | Pre-production: contract lints and elaborated-contract printing | T6 | Whole binary | Medium; reproduced with no warning | Small compiler change, removes a reviewer trap |
| 6 | Pre-production: proved-kernel recheck with \`antt-core\` and kernel audit | T4 | Silent global | Low; recent kernel bugs were fixed quickly | Needs \`antt-core\` built and the unpublished proof reviewed |
| 7 | Pre-production: pinned, reproducible compiler binary | T8 | Silent global | Low | Supply-chain hygiene |
| 8 | Research: prove the front end, publish the proved-kernel proof, validate the machine model on real hardware | T3, T4, T9 | Global | Low | Largest long-term TCB reduction, highest cost |
| 9 | Research: progress guarantees or stack-usage analysis | T10 | Whole binary | Low to medium | Closes vacuous satisfaction |

**Biggest TCB reduction per engineering dollar:** ranks 1, 2 and 4 are configuration and CI gates. Rank 3 is the largest structural gain, because the front end (786,930 lines) is bigger than the verified backend source (431,838 lines) and sits before every proof.

## 6. What would change this assessment

- Running \`antt-core\` rechecks on the proved binaries.
- Reproducing any of the 8 open AnTT rows.
- Recovering the text of the 69 front end cases and classifying them by whether they break memory safety or only functional behavior.
- An independent line-by-line review of \`kernels/judge\`.

## 7. Sources

- \`results/phase6/report.md\`
- \`results/phase6/logs/n1_doc_extract.txt\`
- \`results/phase6/raw/n1_tcb_counts.json\`, \`n1_summary.json\`, \`n1_frontend_bug_count.txt\`
- \`results/phase6/raw/n2_probes.csv\`
- \`results/phase6/raw/n3_n4_summary.json\`, \`n3_ffi_verdict.verdict.axioms\`
- \`results/phase6/probes/n3_01_some_limit/\`
- \`results/phase5/report.md\` (Experiment M)
- \`src/rattle_docs_THREAT_MODEL.md\`
