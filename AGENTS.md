# Kernix maintenance invariants

- The public API of all three crates is frozen at 0.13.0. See
  [docs/API-STABILITY.md](docs/API-STABILITY.md). Do not add, remove, rename or
  change public items, trait requirements, features/defaults or documented
  shape/stride/error contracts in a bugfix or performance patch.
- Preserve Rust 1.86, no_std + alloc, fallible allocation and existing consumers.
- Reproduce numerical defects before fixing them. Preserve ordered reference
  accumulation, finite validation and accuracy budgets during optimization.
- Benchmark the committed source against an exact previous release on the same
  host. Retain raw samples, allocator measurements, source/lock identities and
  regressions. Reject nonfinite validation errors before maximum reductions.
- Work in this repository. Consumer CI/configuration failures belong to the
  consumer repository and do not authorize edits there.
- Publishing or pushing requires explicit user authorization; a skill alone
  does not authorize it.
