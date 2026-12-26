# Kernix 0.13.1 verification

Measured/package source: `0f3177867672a2601e9826fd63c7545426e06bc0`.
This is a patch on the frozen [0.13.0 public API](API-STABILITY.md).
No public items, signatures, features, defaults or Rust version requirements change.

## Corrections

MSE previously divided each squared difference by the count before adding it.
Repeated representable subnormal squares could all round to zero. The new scaled
reduction divides once; contiguous inputs also avoid allocating a difference
tensor. Strided inputs retain checked logical traversal. Existing shape, empty,
nonfinite and individual-square-overflow errors remain covered by regressions.

CSR multiplication advances a row-stream head in place, repairing the heap once
instead of popping and pushing. Column ties still follow increasing contraction
indices. Cancellation, unlimited column extents, bounded row scratch, output caps
and fallible allocation remain covered. Contiguous automatic selection separates
finite validation from nonzero counting so the count can be vectorized.

The benchmark harness now rejects NaN/infinite errors explicitly, checks gradient
lengths and checks geometry before affected zipped matrix comparisons. Three
regressions demonstrated the previous false successes. Historical measurements
are not modified; see [benchmark methodology](BENCHMARKING.md).

## Checks completed before measurement

| Check | Result |
|---|---|
| Workspace all features, including rustdoc | 593 passed |
| Workspace default, including rustdoc | 587 passed |
| Workspace no default features, including rustdoc | 579 passed |
| Fixed v0.13.0 patch API check, all three crates, both feature profiles | Passed on clean source |
| MSE regressions / sparse regressions | 3 / 12 passed |
| Benchmark harness ordinary / allocation instrumentation | 14 / 9 passed |
| Benchmark Python tests | 40 tests, 2 skipped |
| Rust 1.86 all-feature compile / no_std consumer | Passed / 5 tests passed |
| Wasm no_std compile | Passed |
| Formatting, all-feature Clippy, rustdoc warnings denied | Passed |
| Clean-source ordinary workspace publish dry run | All three packages built and verified |

The dry run packages 48 core, 81 operations and 28 facade files. Runtime sources
and licenses are included; benchmark dependencies are development-only.

The [work log](PATCH-0.13.1.md) records reproductions and available tooling.
crapper, dryer and mutator were unavailable; no results are claimed for them.
Testing and compatibility checks do not prove absence of every possible defect.

## Measurements

The [complete report](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.13.1-final/README.md) retains 51
workloads / 175 workload-library observations, HTML, vector PDF, charts, raw calls,
allocation probes, first use, driver/lock and source archive. The exact
[registry 0.13.0 baseline](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.13.0-registry-0131/README.md)
remeasures all 51 Kernix operations using the same hardened harness and Rust
1.99.1; peer versions are measured in the candidate run. Its retained launcher
changes only the library schedule, preserving fixtures and measurement boundaries.

[Nine fresh-process pairs per selected workload](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.13.1-paired-final/README.md)
give these current/baseline latency ratios on the same i3-1215U Linux host:

| Workload | Ratio | Exploratory 95% interval |
|---|---:|---:|
| CSR product, 256 f64 | 0.720 | [0.716, 0.728] |
| Automatic CSR construction, 512 f64 | 0.963 | [0.951, 0.972] |
| Training graph record | 0.978 | [0.956, 0.993] |
| Dense GEMM, 128 f32 | 1.009 | [1.004, 1.012] |
| Dense QR, 256×64 f64 | 1.022 | [1.013, 1.026] |

Lower is faster. CSR-product latency decreases about 28%; construction about
3.7%. Training recording uses 20 instead of 22 Rust allocation requests and
6712 instead of 6832 peak live requested bytes. The two small dense slowdowns
remain visible, alongside unchanged dense numerical source. These one-host
intervals are exploratory and do not correct for multiple comparisons.

## Registry publication

All three packages were published from clean source 0f31778, matching the signed
`v0.13.1` tag. Independently downloaded registry files match every packaged source
and license byte, clean VCS identity, MSRV and normalized internal dependency.
The [verification receipt](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.13.1-final/registry-verification.json)
retains hashes and file counts.

| Package | Downloaded SHA-256 |
|---|---|
| kernix-core | `33fb2004ac34d9eef4c29ff61b7cd834d1f0da6e36ee30383ad437621b1bc072` |
| kernix-ops | `6304c55214fc39ae294d9f1919a63ec227be993fe852762a5cf3d4e06dc33321` |
| kernix | `20c3902b7941d052d5f9ccce1d8ac0aca292fdc9d9fe9e15bb629d42499ed6c9` |

A separate ordinary registry consumer resolves all three packages exactly to
0.13.1, with no Git/path patches. It passes five no_std workflow tests on Rust
1.86 and a stable Wasm no_std compile. The retained
[API check](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.13.1-final/api-compatibility.json) passes both
feature profiles on clean source against fixed 0.13.0.

The GitHub release supplies the complete current patch evidence archive, standalone
PDF/HTML and API receipt. The historical offline archive remains available with
0.13.0; the archive index links both scopes explicitly.
All four public asset digests match local SHA-256 values; an independently
downloaded public PDF matches the retained report byte-for-byte.
