# Kernix CPU benchmarks

[**Explore all 58 workloads**](peers/0.14.1/README.md) · [Download interactive HTML](https://github.com/moderubias/kernix/releases/download/v0.14.1/kernix-0.14.1-benchmarks.html) · [PDF](https://github.com/moderubias/kernix/releases/download/v0.14.1/kernix-0.14.1-benchmarks.pdf) · [Version changes](peers/0.14.1/versions.md)

The same suite was run on Kernix **0.14.1** and **0.14.0**. Each report includes 208 observations across 58 CPU workloads. There are external comparisons on 57 workloads. The transactional SGD step has no equivalent peer in this suite.

| Release | Median time | Tail latency | Rust memory | Data |
|---|---|---|---|---|
| **0.14.1** | [p50](peers/0.14.1/README.md) | [p95](peers/0.14.1/p95.md) | [Peak bytes](peers/0.14.1/memory.md) · [Calls](peers/0.14.1/allocations.md) | [CSV](peers/0.14.1/results.csv) · [ZIP](https://github.com/moderubias/kernix/releases/download/v0.14.1/kernix-0.14.1-evidence.zip) |
| **0.14.0** | [p50](peers/0.14.0/README.md) | [p95](peers/0.14.0/p95.md) | [Peak bytes](peers/0.14.0/memory.md) · [Calls](peers/0.14.0/allocations.md) | [CSV](peers/0.14.0/results.csv) · [ZIP](https://github.com/moderubias/kernix/releases/download/v0.14.0/kernix-0.14.0-evidence.zip) |

[![CPU comparison for matrix multiplication, thin SVD, QR and batched products](peers/0.14.1/overview.svg)](peers/0.14.1/README.md)

## Reading the trade-offs

- **Batched f32 multiplication** took 1.042 µs in Kernix, 1.753 µs in Candle and 2.163 µs in NumPy for four 16 × 32 by 32 × 16 products with a shared right operand.
- **Thin SVD, 24 × 24 f64** used 9,408 additional requested bytes in Kernix, 14,584 in nalgebra and 31,552 in faer. The corresponding medians were 123.6, 50.5 and 85.5 µs. The smallest allocation footprint and the shortest time belonged to different libraries.
- **CSR times a vector** with a reused destination required zero Rust allocations in both Kernix and faer on the 2,048-row tridiagonal case. faer ran in 4.28 µs and Kernix in 6.37 µs.
- **Version changes** depend on axis and layout. The [targeted softmax study](peers/0.14.1/axis/README.md) measures the changed interior-axis path. The broader [51-case comparison](peers/0.14.1/versions.md) had no interval entirely to one side of parity.

## Method

The measurement host was a shared Linux x86-64 VM reporting an AMD EPYC 9534 and eight logical CPUs. Both runs used Rust 1.100.1, the release profile and pinned libraries. CPU affinity, compiler, host, backend and executable identities are retained in each raw file. These measurements do not establish an overall ranking.

| Peers | What was timed |
|---|---|
| faer 0.24.4, nalgebra 0.35.0, ndarray 0.17.2 | Dense and sparse kernels and decompositions where implemented |
| Candle 0.11.1 | CPU tensors, matrix products and training stages |
| NumPy 2.5.5, SciPy 1.18.1 | CPU numerical routines, including OpenBLAS-backed dense routines and SciPy sparse operations |

### Time

The main harness validates outputs, warms each worker and records 256 per-call samples, batch means and fresh-process first calls. The tables use per-call p50 and p95. The solver supplement and NumPy reused-output cases pool five groups of 51 calls after five warmups each. Percentiles use nearest rank. Very small differences can be noise.

One worker was requested except for the four parallel products. Those use two logical CPUs, a private two-worker Kernix pool or a two-thread OpenBLAS limit, and preallocated destinations. Thread limits do not guarantee simultaneous execution. The NumPy rows include the Python API call. Internal dense and refactor rows appear separately in the CSV and interactive report. They never count as external peers.

### Memory and accuracy

Rust worker binaries with allocation counting run separately. Peaks count newly live requested bytes during a warmed operation. Inputs, memory held before the call, stack use, native code and GPU allocations can fall outside this measure. NumPy and SciPy have no Rust allocation counts.

Spectral tests include vectors and check reconstruction and orthogonality. nalgebra consumes its matrix, so a clone is included. Algorithms, input layouts and finite checks can differ. The CG fixture uses an SPD tridiagonal matrix, a known solution, zero initial guess, relative tolerance 1e-12 and at most 128 iterations. Sparse NumPy rows perform the dense equivalent. The new CSR output-reuse probe is separate from the five-diagonal owned-output fixture.

### Reproduce

See [the measurement protocol](../docs/BENCHMARKING.md) and [release report instructions](REPRODUCE.md). Each ZIP contains the original data, driver files, checksums and measured source. The offline HTML supports filtering, sorting, metric selection and CSV export without a server.

[Earlier releases](results/README.md) · [Original 0.14.0 development measurements](release-0.14.0/README.md) · [GPU experiments on Intel hardware](release-0.14.0/vulkan.csv)

[Release verification](../docs/QA-0.14.1.md) · [API and numerical contracts](../docs/NUMERICS.md)
