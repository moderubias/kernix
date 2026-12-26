# Compatibility and numerical assurance

Rust CI tests Linux x86-64/ARM64, Windows and macOS, plus MSRV 1.86 and
wasm/i686/aarch64 compile checks. A compile check is not hardware execution or a
performance result. The manually dispatched/monthly hardware evidence workflow
records the runner's actual CPU/backend and retains raw distributions and readable
reports as artifacts. Hosted runner labels do not guarantee Intel versus AMD;
dedicated machines and repeatable ARM tuning remain work to do.

`python tools/check_api.py` compares the three original packages against the immutable
v0.13.0 source and all four packages against v0.14.0. Each comparison runs
with all features and without defaults. The explicit
patch policy rejects removals/signature incompatibilities
independently of the next 0.x version. Its JSON report records baseline/current
revisions, tool version, commands, exit status and complete diagnostics. The
underlying tool currently has no stable structured findings output, so diagnostics
are retained as text rather than parsed into guessed API changes. Static checking
cannot establish mathematical or performance compatibility.

The [API compatibility policy](API-STABILITY.md) also prohibits additions and feature/
contract changes without a separate explicit maintainer decision.

`python tools/check_advisories.py` audits both lockfiles and retains unfiltered
RustSec JSON. Any reported vulnerability fails CI for either lockfile.
The reports also retain the [maintenance warning for paste](https://rustsec.org/advisories/RUSTSEC-2024-0436.html).
The benchmark harness now pins Candle 0.11.1 with zip 9.x. This removes the
old comparator-only exceptions for zip 8.6. Archived results retain their original
comparator versions and driver lockfiles. Compare new measurements only after
checking the recorded dependency versions.

AddressSanitizer exercises native checked wrappers, decomposition regressions, pivoted minimum-norm solves and
condition/refinement diagnostics, contiguous contractions, explicit parallel execution and
owned gradient accumulation on nightly. The scheduled/manual fuzz workflow
uses two bounded libFuzzer targets: shape/layout round trips and QR/Cholesky
reconstruction, orthogonality and refinement monotonicity. Checked-in seeds are
separate from the evolving cached corpus; failures retain reproducing inputs.
Fuzzing is an additional source of counterexamples, not proof of correctness.

```sh
cargo +nightly fuzz run layout -- -max_total_time=60 -max_len=512
cargo +nightly fuzz run factorizations -- -max_total_time=60 -max_len=512
```

The coverage job pins Rust 1.99.0 / cargo-llvm-cov 0.9.1 and requires at least
85% library source line coverage in the all-features Linux GNU suite, excluding
integration-test and example source. The measured initial baseline is 85.44%
(7,263 / 8,501 lines); the floor rounds this down and prevents material regressions.
This development-tool version does not raise the library's Rust 1.86 MSRV.
The job cleans coverage artifacts before measurement so obsolete source maps do
not inflate the denominator after edits. Raw per-file summaries remain artifacts. Lines, generic instantiations, branches,
assembly and numerical-domain coverage are different quantities: this is not a
branch/MC/DC gate or proof that every mathematical case is tested. Error formatting,
configuration, fixed-rank forwarding and neural module wrappers have remaining gaps.
A broad sanitizer/target matrix and a stable structured API findings format remain
follow-ups. A passing workflow must not imply those exist.
