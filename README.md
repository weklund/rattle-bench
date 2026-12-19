# rattle-bench

Reproducible claim audit and apples-to-apples benchmarks comparing Anthropic's [Rattle](https://github.com/anthropics/rattle) language against idiomatic optimized Rust.

## Structure
- `claim-audit.md`: Phase 1 primary-source claim inventory, methodology audit, and red flags.
- `src/`: Snapshot of primary docs fetched from `anthropics/rattle` at commit `3237c1496bb7566637d2bacf51c67d8c984d4e56`.
- `protocol/`: Pre-registered benchmark protocol, workload definitions, and harness scripts (in progress).
- `results/`: Raw JSON/CSV timings, hardware/compiler manifests, and verified scorecards (in progress).
