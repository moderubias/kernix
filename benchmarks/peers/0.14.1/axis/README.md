# Interior-axis softmax

The main softmax row normalizes the final axis. These additional measurements exercise the changed path on f64 tensors shaped [8, 64, 32], normalizing axis 1. They are outside the 58-case external comparison.

| Operation | 0.14.0 p50 µs | 0.14.1 p50 µs | Median paired change | 95% ratio interval | Rust allocations |
|---|---:|---:|---:|---:|---:|
| Softmax | 466.798 | 161.686 | −65.4% | 0.290–0.408 | 4 → 1 |
| Log-softmax | 390.263 | 136.026 | −64.2% | 0.319–0.501 | 4 → 1 |
| Reversed softmax | 475.701 | 389.782 | −19.8% | 0.594–0.971 | 4 → 4 |

The first two use C-contiguous data. The last reverses axis 1 without materialization. The new dense path recorded a peak of 131,072 bytes, equal to the output payload. The earlier dense and both strided probes requested 131,136 peak bytes.

[The example](../../../harness/examples/axis_softmax.rs) verifies all elements against an independent unshifted oracle on bounded values. Each binary runs five warmups and 51 timed calls per operation. The median of nine paired ratios is computed separately from the medians of the two sets of process p50s. The interval uses `paired_interval` with its default seed and 10,000 resamples.

Files prefixed `axis0` refer to the unmodified 0.14.0 library. `axis1` uses the 0.14.1 library. The same probe was added to both driver trees. Binaries ran in order AB, BA, AB, BA, AB, BA, AB, BA, AB on CPU 2 of the shared EPYC VM. Other verification tasks were running. No adjustment for multiple comparisons was made. These results do not imply the same gain on other axes, machines or dtypes.
