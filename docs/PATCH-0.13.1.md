# 0.13.1 patch plan and work log

Contract: keep the public 0.13.0 API, feature names and Rust 1.86/no_std support.
Fix demonstrated defects; benchmark performance changes against exact 0.13.0.
No claim of eliminating every possible defect or winning on every workload.

- [x] Reproduce and fix benchmark validators accepting NaN; keep raw historical evidence immutable.
- [x] Reproduce loss underflow; fix MSE reduction without changing its overflow/error contract.
- [x] Optimize CSR heap advancement and contiguous nonzero counting; retain bounded scratch and ordered sums.
- [x] Freeze API compatibility at v0.13.0 with a patch-level CI gate.
- [x] Run feature, portability, lint, harness, Python, API and packaging checks.
- [x] Commit source; measure clean source and exact registry baseline, then frozen paired processes.
- [x] Retain Markdown/HTML/PDF/raw evidence; publish patch crates and verify downloads.
- [x] Publish the GitHub release and complete current patch evidence bundle.

## Investigation

- Started at 2505a78 (0.13.0); user-owned untracked .serena/ and scripts/ are preserved.
- Initial benchmark/report Python suite: 40 tests passed, 2 skipped.
- Sparse, prepared-solve, transpose, independent-GEMM and contraction checks can hide NaN via f64::max.
- CSR multiplication pops then pushes each stream head, repairing the heap twice.
- MSE allocates a full difference tensor and divides each squared term before summing; repeated subnormal squares can all disappear.
- crapper, dryer and mutator tools are unavailable in this session; no results are claimed for them.

## Verified changes

- MSE regressions: two tests failed on the original zero result; all three pass after the scaled reduction. Contiguous inputs avoid a full difference allocation; arbitrary strides keep checked fallback.
- Harness regressions: sparse, minimum-norm and training-gradient NaN tests all failed before the validator fix; ordinary harness now passes 14 tests, allocation harness passes 9.
- CSR order regression passes before/after heap change, including cancellation and usize::MAX output width with a zero fill-in limit; full sparse suite passes 12 tests.
- Original all-feature suite passed; changed source all-feature suite passed. Python benchmark suite: 40 tests, 2 skipped.
- The screenshot's build-script permission failure is outside Kernix. Further consumer-repository work was stopped at the user's direction; the patch does not claim to fix that consumer's CI.

## Release evidence

- Committed/pushed source 0f31778; signed and verified tag v0.13.1.
- Final suites: default 587, all features 593, no defaults 579. Ordinary/allocation harness: 14/9. Rust 1.86 and Wasm checks passed.
- Both patch API profiles pass against fixed v0.13.0 on clean source. All three packages passed workspace publish verification, uploaded, and were downloaded/compared with their declared source.
- Published registry consumer: five Rust 1.86 no_std tests plus stable Wasm check; all three registry versions exactly 0.13.1.
- Candidate: 175 observations over all 51 workloads. Baseline: all 51 Kernix operations; unchanged peers measured in candidate only. Nine process pairs cover 12 affected/guard workloads.
- CSR product paired latency ratio 0.720; construction 0.963. Retained dense guard losses: f32 GEMM 1.009, QR 1.022. Training recording allocations decrease 22→20, peak requested bytes 6832→6712. Full observations and uncertainty are retained.
- GitHub release v0.13.1 is public. All four uploaded asset SHA-256 digests match local files; a fresh public PDF download is byte-identical. Current patch evidence is 9,670,349 bytes. The historical offline archive stays at its existing 0.13.0 URL; a slow duplicate-history upload was stopped.
