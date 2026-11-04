# Reproducing CPU evidence

From 0.13.1, Rust maximum-error validators explicitly reject nonfinite errors
before reducing them. Several older sparse, solve, training and contraction checks
used `f64::max`, which can discard NaN. Their archived reported error alone cannot
rule out a nonfinite output. Historical files remain immutable. The 0.13.1
comparison remeasures exact 0.13.0 with the hardened harness for both versions;
it does not reinterpret or silently repair historical observations.

Use the standalone development harness; it does not add dependencies to Kernix or
its published crates. Its lockfile pins ndarray, nalgebra, faer and Candle. The
harness uses stable Rust separately from the library's MSRV/no_std checks. The
Candle 0.11 framework baseline may compile native development dependencies and
need a host C/C++ toolchain. None becomes a Kernix runtime requirement.

```sh
python benchmarks/evidence.py unique-run --require-openblas
python benchmarks/evidence.py unique-baseline --registry-baseline 0.5.0 --require-openblas
```

The selected Python needs NumPy, ReportLab and Pillow. PNG/PDF charts and the standalone HTML report are rendered locally. `--require-openblas` rejects a different NumPy BLAS build rather
than silently substituting it. Use an environment with an optimized NumPy wheel
or a documented vendor build. The NumPy build supplies its recorded BLAS backend; macOS Accelerate is supported
with verified same-worker-thread control. GPU baselines are not provided. Candle CPU supplies the equivalent automatic-differentiation case;
Burn and other frameworks remain future comparator work.

Commit source and lockfile changes first. The runner refuses tracked or untracked
working-tree changes, checks the revision again afterward, and archives committed
bytes. It records source/tree IDs, archive and executable SHA-256, dependency tree,
actual driver manifest/lockfile, compiler versions/flags, CPU/RAM/governor, thread
limits and NumPy backend configuration. Results are created at a unique local
ignored path; existing runs are never overwritten. Copy a completed official run
into `benchmarks/results/<run>/` only after measurement. That later report commit
is distinct from the measured source commit, which is named in its metadata.

The registry-baseline mode pins all three Kernix packages to the requested exact
version. It retains the generated driver and resolved lockfile, preventing a newer
compatible transitive Kernix package from changing the baseline. Workspace mode
measures the numerical code in the named clean source commit.

## Timing boundaries

Operation inputs are C-order with explicitly named f32/f64 dtype in every comparator; constructor cases
explicitly use f32 and allocate 64x64 owned values. Pre-0.6 registry baselines use
full(value), recorded as the legacy constructor implementation, since zeros/ones
did not exist. Outputs retain their library's
native layout. GEMM times allocating APIs. QR materializes owned thin Q and R in
all implementations; Cholesky times reusable factors (NumPy returns L). Kernix's
finite/symmetry checks remain enabled; the other libraries' contracts may differ.
The ndarray/Candle softmax comparisons are explicit stable compositions.

Prepared-factor solve cases borrow the same finite RHS and return an owned
solution; factorization is outside timing for Kernix, nalgebra and faer. The
single-column case guards latency while the wide cases measure multiple-RHS
reuse. The fixture is a well-conditioned symmetric tridiagonal matrix stored
in ordinary dense memory; this is not a sparse solver benchmark. Known solutions
are validated independently of the decomposition. Matrix structure can affect
peer implementations, so these observations are not a complete dense-solve ranking.

Rank-one Cholesky cases start from a prepared factor and return an owned modified
factor. Nalgebra clones its factor before its in-place update. The separately
labelled **Kernix refactor** observation instead factors the already formed
modified matrix using the same Kernix version: it is a workflow reference, not
another library's rank-update implementation. Forming that matrix and the base
factor is outside timing. Historical Kernix releases without rank-update methods
have no Kernix observation for those cases; metadata records the missing API.
Neither fabricated historical timings nor substituted algorithms fill the gap.

Transposed-matmul cases borrow A-transpose and B; preparing the transpose view is
outside timing for both Kernix and NumPy. The operation allocates its result.
There is no timed tensor materialization, although native kernels may pack data.

The autodiff case records `sum(A @ W)`, treats A as constant, and returns W's gradient.
Kernix and Candle both copy input/weight data and copy the returned gradient. Both
construct and destroy their own real reverse-mode graph. This compares equivalent
mathematical work, while graph representation and validation remain library choices.
It is separate from the historical manual-derivative SGD lower bound.

Each worker records its first operation call with fixture/framework loading excluded,
checks its result against a scalar/analytic/reconstruction oracle, warms at least eight times
and for at least 10 ms (0.8 and later; earlier runs used eight calls),
and saves 256 individually timed calls plus 15 separately timed 10-ms batch means.
Each distribution has its own nearest-rank p50/p95/max and raw observations in order.
Three extra processes provide first-use observations. They do not flush CPU caches
or measure application startup. Per-call warmed timings include output destruction;
the first-call return measurement excludes destruction. Timer-pair overhead is
retained without subtraction. This matters for tiny operations.

Allocation requests are measured after warmup in a separately compiled binary
with `allocation-counting`. Timed workers use the ordinary allocator and reject
instrumented timing. Rust allocator requests exclude allocator internals, stack
memory and native allocations outside that allocator. NumPy allocator counts are
unavailable, never reported as zero. Peak requested bytes include output and
transient allocations; they are not scratch-only bytes. Process peak RSS includes
fixtures, validation, runtime and outputs; Linux uses VmHWM, other systems may
report unavailable. RSS and requested bytes answer different questions.

Pinned affinity and one-thread settings do not control shared-machine load,
frequency, thermals or cache state. Kernel-only latency and complete application
latency are not measured. A call-level p95 does not establish a model/frame p95.
Accuracy budgets and observed errors are saved independently of speed. No tolerance
is relaxed to produce a faster score. Historical reports retain their original
batch statistics and must not be reinterpreted as individual-call distributions.

## Checks

```sh
python -m unittest discover -s benchmarks -p 'test_*.py'
python -m unittest discover -s tools -p 'test_*.py'
python tools/check_operation_support.py
cargo test --manifest-path benchmarks/harness/Cargo.toml --locked
cargo test --manifest-path benchmarks/harness/Cargo.toml --locked --features allocation-counting -- --test-threads=1
```

The inventory checker validates the project's explicit export conventions and
known declaration macros; it is not a general Rust parser or a gradient proof.
Changes in those conventions require updating the checker and reviewing its table.


## Tensor training stages (0.7)

The normalized batched fixture uses input `[2,4,8]`, weight `[8,4]`, bias `[4]`,
last-axis population layer norm, tanh, a step-two last-axis slice selecting two
features and MSE. Candle uses index_select for the equivalent slice, with indices
prepared outside timing. A separate scalar implementation
validates losses, with f64 central differences for weight/bias derivatives. Candle
uses a real graph and explicit population-statistics normalization composition.
Independent harness tests also compare vector/broadcast matmul and affine norm VJPs.

- `training_forward`: inference kernels/loss, without a graph.
- `training_record`: fresh parameter/input/target snapshots plus eager graph and forward/loss.
- `training_backward`: fresh derivatives of a graph prepared outside timing.
- `training_sgd`: transactional Kernix SGD with fixed real precomputed gradients;
  repeated calls update the parameters but are not a converging full training loop.

Allocation counts/peak requested bytes belong to each stage; recording includes
retained graph values and transient kernel scratch, not isolated container bytes.
No subtraction of noisy timing medians is used to assert a graph-only cost. Candle
and Kernix validation/normalization rounding differ. Registry baselines before0.7
omit these unsupported Tape stages and record why, rather than replace them with
manual derivatives. The new broadcast-batched GEMM case is available in0.6 too,
so it remains a direct baseline. CPU affinity/thread/dtype controls are unchanged.


## Reading and comparing reports

Each run includes a compact Markdown table, a standalone `report.html` with workload
filtering and expandable distributions/resources, a vector PDF with two workload panels
per page and an exact-value appendix, and matching SVG/PNG previews. Latency charts
show absolute microseconds on a zero baseline, with a local scale per workload.
Paired ratio charts use 1 for unchanged latency. Missing measurements remain unavailable.

Pair a retained current run with its separately measured exact registry baseline:

```sh
python benchmarks/report.py web/benchmarks/current --baseline web/benchmarks/baseline
```

This rewrites presentation files only. It does not modify raw observations or claim
that rendering remeasures code. Raw official measurements, source snapshots and original commentary are retained byte-for-byte. Presentation files can be regenerated from those records.
The comparison names both runs, displays signed latency changes (negative is faster)
and flags CPU/toolchain/governor/thread/backend mismatches. Sequential, unrandomized
runs on a shared laptop do not establish statistical significance. Full p95/batch/RSS/
first-use/accuracy/source/lock evidence remains in `DETAILS.md` and `raw.json`.

Dense f64 GEMM in 0.7.2 may cache thread-local packing memory. Warmed Rust allocation
probes therefore exclude its initial slab allocation and retention; they do not
establish allocation-free first use or scratch-free execution. Engine selection is
specified in NUMERICS.md. NumPy uses its recorded optimized BLAS, not a reference build.


The 0.7.3 suite adds dense f32 GEMM at 64/128/256. Rust and NumPy fixtures use the
same f32 values, with no timed conversion. Validation accumulates the actual f32
inputs in f64 outside timing and uses relative-plus-absolute budget 1e-5 for all
comparators. The existing f64 budget remains 1e-11. First-use, timing and resource
boundaries are unchanged; both exact previous-version and candidate runs include
all 80 workload/library pairs.

## Process order and uncertainty (0.8)

New runs shuffle all workload/library workers with `--seed` (default 20261022),
retaining the exact order. Every call/batch distribution also stores nearest-rank
p99. Two additional Cholesky sizes, 128 and 256, bring the suite to 88 pairs.
The exact-registry driver preserves the peer lockfile and updates only Kernix;
this also preserves reproducibility when an upstream comparator dependency is yanked.

After both runs complete, interleave their frozen, hash-verified executables:

```sh
python benchmarks/compare.py web/benchmarks/current web/benchmarks/baseline web/benchmarks/paired --rounds 9
```

This runs fresh processes in seeded shuffled blocks on the same recorded CPU,
checking recorded environment compatibility first. The report gives the median of
paired process per-call-p50 latency ratios and a 95% percentile bootstrap interval
from 10,000 resamples of process pairs. It never treats the 256 calls within one
process as independent process repetitions. Full process distributions, accuracy,
order and source/binary metadata remain in paired.json. Intervals are exploratory,
with no multiple-comparison adjustment; nine pairs and shared-machine conditions
limit inference. They are not confidence intervals for per-call p95 or universal
hardware rankings. Original single-run distributions remain unchanged.

Expanded HTML tables show call p99 (unavailable for old artifacts) and nominal
square-GEMM throughput, `2*n^3 / per_call_p50_ns` GFLOP/s. This divides a conventional
operation count by allocation-inclusive API latency; it is not a pure-kernel metric
and does not remove validation, copies, packing or allocation costs.

Hardware-workflow runners on Linux/ARM64, Windows and macOS retain separate reports.
Python pins Linux affinity when supported; macOS/Windows affinity may be unavailable,
which is recorded as null rather than an assumed fixed core. Hardware details and
NumPy's actual BLAS configuration are retained; runner labels alone do not establish
CPU vendor, physical host isolation or reproducible multi-machine speed rankings.

On Accelerate-backed macOS, OpenBLAS/OMP environment variables do not establish
Accelerate's thread policy. New runs compile the benchmark-only SDK shim and call
[BLASSetThreading / BLASGetThreading](https://developer.apple.com/documentation/accelerate/blassetthreading(_:))
on the same NumPy worker thread before timing, requiring the single-thread model.
The SDK supplies the enum value; it is not guessed in Python. Missing/unsupported
control fails the run. Metadata retains verification and the controller hash.
First-call operation timing excludes this explicit control initialization.
The initial macOS run39719312815 lacked this check and must not establish a
single-thread comparison; its original samples are not rewritten.

## Pivoted factors and minimum norm (0.9)

Four new workloads bring candidate runs to 100 workload/library pairs. The two
column-pivoted QR cases materialize thin Q/R and an owned permutation in Kernix,
nalgebra and faer. Each result must reconstruct the permuted original and have
orthogonal Q. Pivot ties/order may differ; the validator follows each library's
actual permutation. Kernix uses partial norm estimates with cancellation-triggered recomputation;
comparator algorithms/workspace and validation policies may differ.

The 64×32 rank-16 and 32×64 rank-32 cases solve for four RHS columns, including
factorization on every timed call. A is built from an independently full-rank U
and exactly representable dependent columns `U[:,j] + 0.5*U[:,j+1]`. Kernix uses
pivoted QR plus a scaled right QR in 0.9 (structured implicit RZ from 0.10),
nalgebra uses its native SVD/solve, and NumPy
uses native lstsq. Thus the mathematical minimum-norm problem agrees, but the
factorization algorithms are different. Null-space orthogonality and normal
residuals are checked independently. Kernix/NumPy use relative cutoff 1e-12;
nalgebra solve uses absolute singular cutoff 1e-10. These fixtures have a wide
gap between retained and zero singular values, not an ambiguous threshold boundary.
No comparison asserts identical rank policies for arbitrary matrices.

Exact registry versions before 0.9 omit the new Kernix workloads altogether;
`legacy-pivoted` prevents unavailable APIs from being compiled. Missing historical
results are documented, not filled with a substitute implementation. Existing
88-case observations and measurement boundaries remain independently comparable.


## Explicit execution cases (0.10)

The four parallel_matmul_into cases use a two-worker private Kernix executor,
reusing output storage allocated before the first operation. They compare versions
of Kernix, with no single-thread peer ranking. The safe RefCell wrapper cost is
included; private pool construction is outside timing. Linux selects up to two
allowed logical CPUs, preferring distinct reported physical cores, and records
the exact mask per workload. It does not infer P/E classes. Windows/macOS affinity
is unavailable. Ordinary rows keep their one-thread and single-CPU Linux policy.

Shared-variable backward computes sum(X*X) on a prepared real tensor graph in
Kernix and Candle and returns fresh gradient stores. Coalesced tensordot uses the
actual Kernix/NumPy arbitrary-axis APIs on matching contiguous tensors; reshapes
and preparation are outside timing only when they are fixture construction.


## Readable comparisons and explicit vendor observations (0.11)

Version comparisons use matching frozen process pairs when attached; sequential
single-run deltas remain descriptive in Markdown. No paired interval is inferred
from calls in one process. A lone Kernix result receives no peer-winner emphasis.
The standalone HTML separates versions/libraries, filters all workload views, reports
empty results and preserves semantic row/column headers. It keeps losses and actual
per-row worker/output contracts visible. Current PDF charts use at most two workload panels
per page and an exact-value appendix; HTML keeps readable text on narrow displays. presentation.json
records renderer/source fingerprints separately from the measured revision.

New independent-operand128 cases use dyadic f32/f64 matrices and coordinate oracles;
the historical serial fixtures still use A*A. Cholesky512 exercises the blocked path.
On supported macOS current builds, four serial GEMM rows additionally measure the
explicit AccelerateExecutor, with output allocation and thread-policy save/restore
included. Native vendor allocations are opaque. This is a distinct optional backend;
registry0.10 has no substitute entry for that API. Hardware runs measure registry0.10
on the same host and interleave frozen processes before interpreting version changes.

For the combined version report, attach matching process evidence explicitly:

```sh
python benchmarks/report.py web/benchmarks/current --baseline web/benchmarks/baseline --paired web/benchmarks/paired
```

The renderer checks measured run/revision/executable identities. On macOS the
NumPy controller's source hash and verified thread settings must match; separately
linked Mach-O binary hashes remain recorded as provenance. Historical records
without controller source identity retain strict binary comparison.

## Presentation archive (2026-10-24)

[Open the archive](../benchmarks/results/index.html) for all 53 retained reports:
45 measurement runs and eight paired-process studies. The redesign changes only
presentation; it neither reruns workers nor changes any recorded measurements.
Original report commentary is retained beside each run as `original-report.txt`;
original `DETAILS.md`, JSON, source snapshots and driver locks stay byte-identical.
The archive's [integrity manifest](../benchmarks/results/presentation-integrity.json)
records their SHA-256 values. Earlier instructions to retain historical *presentation*
unchanged are superseded by this explicit archive-wide redesign; evidence remains immutable.

HTML uses embedded, licensed IBM Plex Sans and works offline. Charts use direct
labels, zero-based latency bars and a consistent distinction between default Kernix,
explicit vendor execution and peers. Version intervals are separate from absolute
peer observations. Search, workload-family filters, exact-value tables, resources
and keyboard controls share the same visible population. Hosts and measurement
statistics are never merged into a historical speedup curve.

Chart labels use at most six significant digits, with `≈` whenever rounding occurs.
Exact tables retain all source digits, using Decimal arithmetic for ns-to-µs
conversion. Vector PDFs include an exact-value latency appendix; SVG and PNG previews
use the same drawing scene. This avoids both lossy three-significant-digit tables
and unreadable floating-point artifacts on primary charts. Recorded precision is not
a claim about physical timing accuracy. Seven early runs contain medians of 15 batch
means and a maximum recorded as p95; they are labeled separately and acquire no
invented call-level tails, accuracy results or memory measurements.

The presentation tools are development dependencies, outside the published crates:

```sh
python -m pip install -r benchmarks/requirements.txt
python benchmarks/archive.py
python -m unittest discover -s benchmarks -p 'test_*.py'
```

`archive.py` snapshots evidence hashes, rebuilds every view, and refuses any evidence
mutation. It preserves old `comparison.png`, `comparison.pdf` and `report.pdf` URLs.
Only generated presentation files and the searchable index are replaced. The runtime
crates and their published version are unaffected by a presentation-only update.


## Reading results directly on GitHub (0.11.1)

Each report README includes every workload chart, grouped in expandable sections.
Bars start at zero and are sorted by their recorded median: shorter means less time.
Blue identifies the default Kernix path; teal identifies an explicitly selected
Kernix backend; grey identifies external libraries. A plain-language caption
compares default Kernix with the lowest external peer median in that run. It does
not establish a statistically supported peer ranking. Each chart has its own scale.

Paired version sheets show all measured changes with a shared reference at 1:
left means less time and right means more. Their exploratory 95% intervals resample
fresh-process pairs, without multiple-comparison adjustment. Crossing 1 leaves the
direction unclear. These sheets do not mix version changes with peer observations.

PNG charts work in GitHub READMEs; the downloadable HTML adds search, filters and
resources. Six-significant-digit chart labels mark rounding with ≈. Exact Markdown,
HTML and PDF tables preserve all original source digits through Decimal unit
conversion. The presentation integrity manifest hashes immutable evidence; generated
files under each report's charts/ directory are explicitly presentation assets.

The new broadcast-batched f32 fixture uses [4,16,32] times [1,32,16], prepared in
f32 without timed conversions. The independent validator accumulates actual f32
inputs in f64 outside timing with the same 1e-5 relative-plus-absolute budget as
other f32 products. The f64 fixture and its 1e-11 budget are unchanged. Both exact
0.11.0 and candidate drivers run these fixtures, including first-call and allocation
probes outside warmed timing. The normal suite now has 119 observations / 35 workloads;
macOS adds four separately labeled optional Accelerate observations.
