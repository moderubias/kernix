# Kernix maintenance invariants

- Monolithic implementations are prohibited. Give each production module one
  responsibility. Keep public facades thin and keep backend dispatch separate
  from numerical policy, storage, kernels and validation. Split by responsibility
  before exceeding 400 physical lines in a Rust file under crates/*/src.
  Do not hide code with include!, generated strings or unrelated catch-all modules.
  Run python tools/check_modularity.py. Keep CPU builds free of GPU dependencies.
- Keep the CPU dependency direction core → ops → facade (dependencies point
  towards core). Optional backends may depend on core and ops, never the facade.
- Preserve the 0.13.0 CPU compatibility floor and the additive 0.14 APIs.
  See docs/API-STABILITY.md. Do not change public items, trait requirements,
  features/defaults or documented shape/stride/error contracts in a patch.
- Preserve Rust 1.86, no_std + alloc, fallible allocation and existing consumers.
- Reproduce numerical defects before fixing them. Preserve ordered reference
  accumulation, finite validation and accuracy budgets during optimization.
- Benchmark the committed source against an exact previous release on the same
  host. Retain raw samples, allocator measurements, source/lock identities and
  regressions. Reject nonfinite validation errors before maximum reductions.
- Work in this repository. Consumer CI/configuration failures belong to the
  consumer repository and do not authorize edits there.
- Publishing or pushing requires explicit user authorization. A skill alone
  does not authorize it.
