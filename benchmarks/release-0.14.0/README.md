# Kernix 0.14.0 release measurements

This directory compares the published 0.13.1 source to two committed development
snapshots on the same x86-64 Linux VM. Measurements are specific to these
binaries, inputs and machines. No overall speed rank is inferred.

| Source | Commit | Tree |
|---|---|---|
| v0.13.1 | 0f3177867672a2601e9826fd63c7545426e06bc0 | 4085268d5a6cd168a9b3529868965361320311f9 |
| Initial | 711836c131c987b3621db0616d16f3f2bff05854 | 6a28da1080087077f8b0f30d56d5e497b64e4996 |
| Selected | 81ec5eac3f445e0fcc52c879c7368f11df0a5bdf | 0e91b9cd23bebab650f74d38f134d9713fc6f6fa |

## Paired CPU evidence

[Comparison](comparison.tsv) · [Bootstrap intervals](intervals.tsv) ·
[Raw samples](final-samples.jsonl.gz) · [Environment and hashes](final-meta.json)

The reference and candidate are git archives of the listed commits with their
own Cargo.lock and benchmarks/harness/Cargo.lock. The harness pins Candle
0.11.0 on the baseline and 0.11.1 on the candidate. The timing worker only
invoked Kernix. The dependency update can still affect code layout.
Timing and resource workers are built separately with --release --locked,
the latter with --features allocation-counting. Counter measurements are
additional requested bytes visible to the Rust global allocator and exclude
already live inputs, native scratch and device memory.

The [driver](../audit-0.13.1/measure.py) ran the same 51 workloads across
323 fresh process pairs. Each worker warms up before recording 256 calls and
15 batches. Alternate the build order across rounds. Take the median of
the paired ratios, separately from the reported median p50 and p95 columns.
Smaller ratios are faster. Linux affinity is 4 for serial and 4,5 for two-worker
tests on the EPYC VM. Other workloads on the shared machine, compilation,
testing and changing frequency can affect measurements.

Use the CPU protocol in [the audit](../audit-0.13.1/README.md), replacing
the candidate tar extraction with the following command and using the files
from this release directory for the workload names.

```sh
git -C "$REPO" archive 81ec5eac3f445e0fcc52c879c7368f11df0a5bdf Cargo.toml Cargo.lock crates benchmarks/harness | tar -xf - -C candidate
```

Regenerate the checked-in TSVs from the retained data with
`bash benchmarks/release-0.14.0/summarize.sh` after installing the project's
benchmark requirements. The interval calculation uses 10,000 resamples of
process pairs. Five or nine pairs per workload are exploratory and do not
correct for multiple comparisons. Keep outliers and regressions.

## New solver probes

The [solver example](../harness/examples/solvers.rs) was compiled separately
from the paired worker. The two data files contain 51 individual durations
after five warmups or a single warmed allocation profile. The 24-square f64
input is deterministic and symmetric. Both spectral methods are checked
against nalgebra and elementwise reconstruction. The nalgebra path clones
the input because the decomposition consumes its matrix. Kernix packs its
own copy from a borrowed tensor. Both produce the vectors.

| Single-process probe | Median μs | Rust allocations | Peak requested B |
|---|---:|---:|---:|
| Kernix thin SVD 24 | 152.301 | 3 | 9408 |
| nalgebra SVD 24 | 54.123 | 13 | 14584 |
| Kernix symmetric eigen 24 | 42.024 | 3 | 5376 |
| nalgebra symmetric eigen 24 | 34.922 | 6 | 9776 |
| Kernix tridiagonal CG 2048 | 311.513 | 2 | 65536 |
| Kernix matvec_into 2048 | 6.301 | 0 | 0 |

Kernix used less allocator space on these spectral probes. nalgebra was
faster. CG uses an SPD tridiagonal matrix, a known solution and tolerance
1e-12. Its symmetry and numerical validation are included. No dense materialization
or per-step allocation was observed. There is no solver timing baseline for CG.

```sh
cargo run --manifest-path benchmarks/harness/Cargo.toml --release --locked --example solvers
cargo run --manifest-path benchmarks/harness/Cargo.toml --release --locked --example solvers --features allocation-counting
```

The initial directory includes the earlier full run and an exploratory
ABBA comparison of the solver prototypes. Before selecting the final source,
the intermediate probe used the new storage layout, fused local inner products
and tridiagonal reduction. The ABBA files contain two groups of 51 measurements
for each implementation on logical CPU 2. They are separate from the primary
run. The source of the probe was moved into the harness as an example and
formatted after the first experiment.

## GPU

[vulkan.csv](vulkan.csv) contains host elapsed times including synchronization,
with the comparison example from the measured release. A separate Intel
i3-1215U laptop with integrated ADL GT2 graphics ran the prebuilt binary
on CPU 2 at low priority. At 1024² the single-thread CPU median was 62.95 ms,
resident Vulkan 46.22 ms, resident with a reused destination 42.00 ms and the
full host transfer path 65.63 ms. At 512² the resident result varied strongly
between versions. This is a feasibility test, not a dispatch threshold.
See [Vulkan setup and timing boundaries](../../crates/kernix-vulkan/README.md).

## Interpretation and follow-up

23 of 51 paired intervals were entirely below one. Two were entirely above
one and 26 crossed one. The primary increases were 9.56% for 256-square
f64 GEMM and 4.14% for 256×64 f64 softmax. The [follow-up](confirm.tsv)
uses 12 new pairs per workload on logical CPU 2, including one high-variance
training case. Its three intervals crossed one. Results were kept separate
because these workloads were chosen after examining the first run.

The [probe](confirm.py) imports measure.py from the audit driver directory.
Run it there with the two timing executables under the same names as the
primary run. The same paired_interval routine with seeds 1301 to 1303 in
alphabetical workload order produced confirm.tsv. The extra checks overlapped
other verification on the shared machine. No claim of isolated noise-free
execution or general leadership is made.

The Intel accelerator measurement is separate from the software Vulkan
verification. [Validation](verification.txt) covers the CPU CI steps and
explicit GPU cases. The final library sources and Rust tests are those
in the selected commit. The solver probe is supplied as a harness example.
