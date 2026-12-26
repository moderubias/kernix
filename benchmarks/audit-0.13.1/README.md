# CPU and Vulkan audit evidence

This is a targeted development comparison, independent of the historical
publication pipeline. It does not replace any release measurements. The
[Russian audit](../../docs/UX-PERFORMANCE-AUDIT.md) covers the API and historical
comparators. [comparison.tsv](comparison.tsv) includes losses and allocation
counts for all 51 Kernix workloads. Timings are host-specific.

## Sources

The measured snapshots are local Git commits built from the release tree, so
the dependency graph and harness remain fixed. The checkout already contained
other work, including a different harness lockfile. We used those local changes
for compatibility tests only. No release, push or branch update was made.

| Build | Git commit | Git tree |
|---|---|---|
| v0.13.1 | 0f3177867672a2601e9826fd63c7545426e06bc0 | 4085268d5a6cd168a9b3529868965361320311f9 |
| Final | ec839a687aa55bf0e84561ff84eaaf3029b23829 | e26444cef67ff2d8ec64e00c3fa3cc7fd05bf949 |
| Intermediate | 03f0f39d85a8729624b50c04a4b12b9d60c551b9 | 6be966c626afa4c616b8973ced49eea4fe28e203 |
| Pilot before fixed GEMM | f0a85b8e95b676f9cf87f1cae8fc921391797705 | d11eb75bec1e7fdb385c018a8eddcb0d7ab21753 |
| Initial Vulkan staging | 9d8d98c77f976700d17c3a70bb240a434593bf9c | c86b6be1c37f1da420afc0acd10c782db36e796d |

[source.tar.gz](source.tar.gz) contains the final build inputs from git archive,
including both CPU locks and the experimental GPU package. Its tar header retains
the measured commit ID. Apply the decompressed intermediate.diff.gz to that snapshot,
then pilot.diff.gz and staging.diff.gz in order to recover earlier code.
Final GPU timings use the same Rust sources with the local checkout's manifests
and the isolated Vulkan lock. CPU timing and allocator executables are separate.
See [metadata](final-meta.json) for compiler, machine, lock and binary identities.

## CPU protocol

Run on a shared Linux x86-64 VM, with serial workers pinned to logical CPU 4
and the two-worker cases to 4,5. No control over other tenants, turbo, or host
frequency. The order of workloads is shuffled each round with a fixed seed.
The old/new order alternates within each workload. Five fresh process pairs
per workload, nine for solves, sparse operations, rank changes, tensordot, 32-square GEMM,
batched GEMM and matmul backward. Each timing worker validates its result and
records the project's 256 individual calls plus 15 batches. One extra pair
per workload measures warmed Rust allocations. These peaks exclude already
live inputs and native/driver memory. Do not equate them to process RSS.

Rows in final-samples.jsonl.gz contain round (zero based), workload, mode,
version, Unix start time and the complete harness result. The TSV reports
medians across process p50s and p95s in microseconds. The ratio is the median
of paired final/old p50 ratios. It can differ from the ratio of the two medians.
Values above one are slower. The best and worst columns are observed ranges,
not confidence intervals. All observations are retained. The exploratory
pilot used fixed workload order, initially one pair and three for targeted
operations, then extra passes to five and nine. Pilot TSV change percentages
use ratios of medians. Pilot measurements overlapped some build work on the VM.

Reproduce in a new directory with access to this repository. Set REPO to its
absolute path. Copy measure.py, summarize.py and workloads.txt into the new
directory. Adjust the affinity and metadata together if CPUs 4 and 5 are
unavailable.

```sh
set -eu
mkdir base candidate
git -C "$REPO" archive v0.13.1 Cargo.toml Cargo.lock crates benchmarks/harness | tar -xf - -C base
tar -xzf "$REPO/benchmarks/audit-0.13.1/source.tar.gz" -C candidate
for tree in base candidate; do
    tag=old
    if [ "$tree" = candidate ]; then tag=final; fi
    manifest="$tree/benchmarks/harness/Cargo.toml"
    bin="$tree/benchmarks/harness/target/release/kernix-benchmark-harness"
    cargo build --manifest-path "$manifest" --release --locked
    cp "$bin" "$tag-time"
    cargo build --manifest-path "$manifest" --release --locked --features allocation-counting
    cp "$bin" "$tag-resources"
done
python3 measure.py > final-samples.jsonl
gzip -n final-samples.jsonl
python3 summarize.py > comparison.tsv
```

## Intermediate results

The intermediate directory preserves an earlier full run before the final
finite checks and the 16×32 by 32×16 specialization. Its final-* filenames
and version label refer to that intermediate build. See its local measure.py
for the exact workload selection. The recheck and refine experiments each
rotate three binary versions through both possible directions on CPU 2.
In recheck, old denotes the release, new denotes the pilot, final denotes
the intermediate. In refine, old denotes the release, final denotes the
intermediate, simd denotes the current build. These exploratory samples
are separate from the primary analysis. recheck.tsv and refine.tsv
summarize the observed paired ratios for each candidate relative to old.

## Supplemental probes

[probe.rs](probes/probe.rs) was compiled as a temporary kernix-ops release
example. The CSV columns are dtype, square dimension and mean nanoseconds
over 500 calls, 21 samples after warmup. The original and fixed files without
suffix cover the pilot and a discarded fixed-dimension prototype. The -2
files compare pilot and selected four-row slices on the EPYC VM. The -3
files use the same executables on Intel i3-1215U. These probe the native hook,
not full matmul. First-use allocator tests live in small_matmul_tests.rs.

The [Vulkan example](../../crates/kernix-vulkan/examples/vulkan_compare.rs) ran on
Intel i3-1215U, Intel Graphics ADL GT2, Mesa 26.3.1 Vulkan 1.4.363, pinned to
CPU 2 at low priority. The final run is vulkan.csv. The other two CSV files
retain earlier runs, including the initial staging version. Absolute times
varied widely. Hardware state and scheduling were uncontrolled. Each run
validates CPU and GPU against ordered CPU results before measuring. No
vendor BLAS, GPU allocator or power comparison was made. Do not compare the
Intel times against EPYC results. The [GPU guide](../../crates/kernix-vulkan/README.md)
defines the timing boundaries and memory model.

[intervals.tsv](intervals.tsv) uses the project's
[paired_interval](../compare.py) on individual process p50 pairs with 10,000
bootstrap resamples. With the dependencies in benchmarks/requirements.txt
installed, run `PYTHONPATH=.. python3 intervals.py > intervals.tsv` from this
directory. Intervals are exploratory. They do not account for testing multiple
workloads, correlated system load or changing frequency. A crossing of 1
leaves direction uncertain. They are unrelated to the tail latency p95.

[simd.txt](simd.txt) includes disassembly excerpts from the final timing
executable (original build name simd-time). YMM instructions were verified
for the f64 triangular solver and both f32 and f64 finite checks. The benchmark
CPU has more ISA extensions than the laptop. Runtime dispatch is intentional.

The separate confirm.jsonl.gz run follows the two intervals entirely above
one and a noisy shared-graph case. It uses 12 additional pairs per case on
logical CPU 2 (confirm.py). These post-selection checks are excluded from
the main estimates. Hardware tests and CI outcomes are in
[verification.txt](verification.txt). The initial Vulkan executable hash is
listed as compare, the pilot as uma/compare, the intermediate as
finalgpu/compare, and the final one as simd/gpu/compare. While the main CPU
run started, final Vulkan checks finished on separate CPU affinity.
