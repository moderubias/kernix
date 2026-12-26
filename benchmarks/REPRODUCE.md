# Reproduce the 0.14 CPU comparison

Use Rust stable, Python 3.11+ and a Linux host with at least two available logical CPUs. For this study we used Rust 1.100.1, NumPy 2.5.5 and SciPy 1.18.1 with OpenBLAS. The harness is outside the runtime dependency tree. No GPU is required.

## Audit the published numbers

From a clean checkout, install the reporting requirements in a virtual environment. The main and supplemental JSON inputs are compressed in the repository. No compiler, registry token or live service is needed to regenerate the tables, explorer and printable PDF.

```sh
python3 -m venv web/report-env
. web/report-env/bin/activate
python -m pip install -r benchmarks/requirements.txt
python benchmarks/peer_report.py benchmarks/peers/0.14.0 --dest web/tables
python benchmarks/peer_report.py benchmarks/peers/0.14.1 --paired benchmarks/peers/0.14.1 --dest web/tables
python -m unittest discover -s benchmarks -p 'test_*.py'
```

Open the HTML or PDF in `web/release`. Regenerating from a full run with source.tar.gz also writes an evidence ZIP. Verify downloaded assets using their release SHA256SUMS file. Each ZIP has its own internal checksums.

## Source and execution

| Library | Measured source | Benchmark code |
|---|---|---|
| 0.14.0 | [5bc8eef](https://github.com/moderubias/kernix/tree/5bc8eef980fec374166c0a38fea0cff5d270f77b) | Original harness plus the supplemental driver used for both versions |
| 0.14.1 | [e1f2575](https://github.com/moderubias/kernix/tree/e1f2575e9021de6048a68dfe7bc0bb6703e65268) | Original harness and [supplement](solver_peers.py) |

The measurement runs occurred before their respective report commits. The Rust library code in each source matches its release. The 0.14.1 release also contains updated README and licensing metadata. Source snapshots, Cargo locks, executable hashes and worker CPU affinity are retained. The VM was shared. Cache state, compilation of other tasks, scheduling and clock speeds were uncontrolled.

The following commands use the current driver for both libraries via a clean checkout and Cargo's registry baseline. To repeat the exact source provenance instead, use the two commits above in separate clean worktrees, run the workspace harness once in each, and copy the frozen binaries and run directories into the same web/ tree before comparing. Both worktrees must use the same host and compiler.

```sh
python benchmarks/evidence.py current --require-openblas
python benchmarks/evidence.py previous --registry-baseline 0.14.0 --require-openblas
python benchmarks/compare.py web/benchmarks/current web/benchmarks/previous web/benchmarks/paired \
  --rounds 9 --workloads $(cat benchmarks/release-0.14.0/workloads.txt)
```

Build the two supplemental binaries in the corresponding source tree. For 0.14.0, copy [the Rust example](harness/examples/solver_peers.rs) into its harness examples directory **after** the original clean measurement. Use the same [Python driver](solver_peers.py) in both worktrees. It starts fresh workers and checks affinity, lengths, finite values and numerical errors.

```sh
mkdir -p web/supplement
h=benchmarks/harness
cargo build --manifest-path "$h/Cargo.toml" --example solver_peers --release --locked
cp "$h/target/release/examples/solver_peers" web/supplement/time
cargo build --manifest-path "$h/Cargo.toml" --example solver_peers --release --locked --features allocation-counting
cp "$h/target/release/examples/solver_peers" web/supplement/resources
python benchmarks/solver_peers.py --time web/supplement/time --resources web/supplement/resources \
  --run web/benchmarks/current
python benchmarks/peer_report.py web/benchmarks/current --paired web/benchmarks/paired --dest web/tables
```

The [axis study](peers/0.14.1/axis/README.md) is a separate regression measurement. The [GPU example](../crates/kernix-vulkan/README.md) is a hardware-specific feasibility test. Neither is pooled into the CPU peer table.

## Evidence layout

- `raw.json.gz` contains 175 rows, per-call and batched distributions, the first calls, environment, compiler flags, validation metrics and resource probes.
- `supplement.json.gz` adds 33 rows, including four NumPy output-reuse cases. Its source hash binds it to the original raw file.
- `paired.json.gz` on 0.14.1 contains nine shuffled rounds of all 51 primary cases for both builds, process-level ratios and exploratory bootstrap intervals.
- `results.csv` has 208 rows. `role` separates default Kernix, external peers and same-version internal controls. Empty memory fields mean unavailable.
- The [historical archive](results/README.md) preserves data for previous release series without putting generated reports in every checkout.
