# Clean CPU evidence: 0.13.0-registry-0131

Measured source `0f3177867672a2601e9826fd63c7545426e06bc0`, tree `4085268d5a6cd168a9b3529868965361320311f9`; dirty before/after: false.
Library source: registry 0.13.0. CPU affinity: 0. Dtype explicitly named per workload; row-major inputs.

| Workload / library | Per-call p50 / p95 (us) | Batch-mean p50 / p95 (us) | Rust allocations | Peak additional requested bytes | Process peak RSS (MiB) |
|---|---:|---:|---:|---:|---:|
| cholesky_factor_128_f64/kernix | 415.030 / 479.339 | 414.238 / 427.382 | 1 | 131072 | 4.19 |
| cholesky_factor_256_f64/kernix | 1794.071 / 1899.626 | 1775.666 / 1859.099 | 49 | 645120 | 5.75 |
| cholesky_factor_512_f64/kernix | 10819.535 / 12285.026 | 10938.821 / 13556.852 | 161 | 2269184 | 10.14 |
| cholesky_factor_64_f64/kernix | 72.274 / 86.886 | 75.345 / 113.411 | 2 | 33280 | 4.04 |
| cholesky_rank_downdate_256_f64/kernix | 426.508 / 525.877 | 430.353 / 470.609 | 3 | 526336 | 5.59 |
| cholesky_rank_update_256_f64/kernix | 418.321 / 485.626 | 423.637 / 631.005 | 3 | 526336 | 5.49 |
| cholesky_rank_update_512_f64/kernix | 2660.374 / 2994.732 | 2584.617 / 2821.617 | 3 | 2101248 | 10.16 |
| create_ones_64x64_f32/kernix | 0.672 / 0.851 | 0.714 / 1.241 | 1 | 16384 | 3.69 |
| create_zeros_64x64_f32/kernix | 0.516 / 0.522 | 0.533 / 0.545 | 1 | 16384 | 3.77 |
| matmul_128_f32/kernix | 123.187 / 137.399 | 125.669 / 127.778 | 3 | 65544 | 4.51 |
| matmul_128_f64/kernix | 245.823 / 267.631 | 249.606 / 299.665 | 3 | 131080 | 4.89 |
| matmul_256_f32/kernix | 945.509 / 1009.463 | 946.384 / 995.857 | 3 | 262152 | 5.20 |
| matmul_256_f64/kernix | 1887.840 / 2994.764 | 1895.281 / 1931.946 | 3 | 524296 | 5.80 |
| matmul_32_f64/kernix | 5.865 / 5.975 | 5.992 / 6.067 | 3 | 24576 | 3.98 |
| matmul_64_f32/kernix | 16.101 / 23.799 | 16.521 / 19.989 | 3 | 16544 | 4.41 |
| matmul_64_f64/kernix | 32.782 / 48.697 | 33.863 / 36.533 | 3 | 32928 | 4.38 |
| matmul_ab_128_f32/kernix | 123.328 / 141.305 | 125.465 / 184.092 | 3 | 65544 | 4.79 |
| matmul_ab_128_f64/kernix | 246.196 / 264.744 | 250.744 / 258.014 | 3 | 131080 | 4.89 |
| matmul_batched_4x16x32x16_f32/kernix | 3.107 / 5.574 | 3.318 / 3.756 | 3 | 4104 | 3.92 |
| matmul_batched_4x16x32x16_f64/kernix | 5.518 / 6.433 | 5.712 / 6.005 | 3 | 8200 | 3.75 |
| matmul_sum_backward_32x16x8_f64/kernix | 8.055 / 10.290 | 8.208 / 8.549 | 15 | 18376 | 3.98 |
| matmul_transposed_128_f32/kernix | 179.250 / 198.087 | 179.597 / 182.052 | 3 | 163840 | 4.46 |
| matmul_transposed_128_f64/kernix | 543.748 / 578.899 | 562.181 / 599.569 | 3 | 327680 | 4.64 |
| min_norm_32x64_rank32_f64/kernix | 190.058 / 299.540 | 197.968 / 224.906 | 20 | 59136 | 4.19 |
| min_norm_64x32_rank16_f64/kernix | 155.291 / 171.477 | 157.190 / 169.648 | 20 | 74752 | 4.50 |
| parallel_matmul_into_128_f32/kernix | 99.619 / 179.315 | 90.108 / 160.648 | 2 | 8 | 4.91 |
| parallel_matmul_into_128_f64/kernix | 275.156 / 439.719 | 148.269 / 375.569 | 2 | 16 | 5.09 |
| parallel_matmul_into_256_f64/kernix | 1047.382 / 2153.376 | 1037.914 / 1166.453 | 2 | 8 | 6.57 |
| parallel_matmul_into_64_f64/kernix | 36.519 / 44.619 | 36.621 / 40.654 | 2 | 98304 | 4.45 |
| pivoted_qr_256x64_f64/kernix | 1807.655 / 2090.372 | 1796.950 / 2130.736 | 14 | 559104 | 4.68 |
| pivoted_qr_96x32_f64/kernix | 192.499 / 291.695 | 194.337 / 203.710 | 14 | 107520 | 4.18 |
| qr_1024x256_f64/kernix | 54064.281 / 62220.520 | 54881.419 / 56912.233 | 82 | 7145480 | 17.45 |
| qr_256x64_f64/kernix | 1634.688 / 1825.428 | 1669.123 / 1825.918 | 6 | 426496 | 4.37 |
| qr_512x128_f64/kernix | 9147.979 / 10215.544 | 9217.385 / 19561.847 | 49 | 2294792 | 7.68 |
| qr_96x32_f64/kernix | 158.227 / 179.579 | 162.731 / 214.620 | 6 | 82176 | 3.95 |
| softmax_256x64_f64/kernix | 286.536 / 307.258 | 288.957 / 307.444 | 1 | 131072 | 4.09 |
| solve_cholesky_128x1_f64/kernix | 33.329 / 48.468 | 36.117 / 43.345 | 1 | 1024 | 3.98 |
| solve_cholesky_256x64_f64/kernix | 3801.445 / 4283.308 | 3695.537 / 3865.200 | 1 | 131072 | 5.56 |
| solve_cholesky_512x128_f64/kernix | 30971.235 / 35938.621 | 30614.681 / 35504.738 | 1 | 524288 | 9.69 |
| solve_lu_256x64_f64/kernix | 3566.461 / 3958.910 | 3638.033 / 5969.345 | 2 | 262144 | 5.38 |
| sparse_auto_512_f64/kernix | 1853.240 / 2181.005 | 2024.916 / 3355.670 | 4 | 2142216 | 9.96 |
| sparse_matmul_512x32_f32/kernix | 52.224 / 61.926 | 53.483 / 56.582 | 1 | 65536 | 4.47 |
| sparse_matmul_512x32_f64/kernix | 91.287 / 110.075 | 85.381 / 88.607 | 1 | 131072 | 5.53 |
| sparse_matvec_2048_f64/kernix | 42.950 / 55.522 | 44.029 / 60.280 | 1 | 16384 | 11.78 |
| sparse_product_256_f64/kernix | 281.259 / 315.513 | 284.605 / 292.162 | 4 | 67752 | 4.57 |
| tensordot_16x32x8_32x8x16_f64/kernix | 122.525 / 149.553 | 124.830 / 136.840 | 9 | 2166 | 3.63 |
| training_backward_2x4x8x4_f64/kernix | 10.868 / 11.245 | 11.126 / 11.239 | 23 | 4224 | 4.38 |
| training_forward_2x4x8x4_f64/kernix | 7.223 / 9.152 | 7.416 / 9.655 | 17 | 1032 | 4.35 |
| training_record_2x4x8x4_f64/kernix | 8.967 / 11.604 | 9.184 / 9.521 | 22 | 6832 | 4.46 |
| training_sgd_2x4x8x4_f64/kernix | 1.701 / 1.791 | 1.827 / 2.839 | 5 | 688 | 4.55 |
| training_shared_backward_64x32_f64/kernix | 22.312 / 25.313 | 22.816 / 24.002 | 8 | 49768 | 4.16 |

## Method and limits

- Rows explicitly marked two workers use a private Kernix executor with two workers and reusable output allocated before the first call. RefCell borrowing is included; pool construction is excluded. These rows compare Kernix versions, with no single-thread peer score. Linux uses up to two allowed CPUs, preferring distinct reported physical cores; Windows/macOS affinity is not pinned. Exact per-workload CPU sets are in explicit_execution metadata. Ordinary cases retain one BLAS/Rayon thread and the original single-CPU Linux policy.
- The optional Kernix Accelerate variant is measured only on macOS 15+ when compiled with the explicit feature. SDK calls request one BLAS thread and restore the caller policy. Rust probes exclude native vendor workspace. Registry versions before 0.11 lack this variant; no substitute is measured as historical Kernix.
- Coalesced tensordot contracts [16,32,8] with [32,8,16] over two adjacent axes using the actual Kernix/NumPy tensor APIs. Shared-variable backward uses a prepared real graph of sum(X*X), 64x32 f64, and fresh gradient stores; recording and input construction are excluded in both frameworks.
- Per-call quantiles use nearest ranks over 256 individual warmed calls; batch quantiles use 15 means over separate 10-ms batches. They are separate distributions. Raw samples remain in raw.json.
- Eight warmup calls follow validation. Ordinary timing includes allocation, dispatch, computation and output destruction; explicitly marked reusable-output cases reuse their fixture buffer. The first call field excludes output destruction. Inputs and library/runtime imports are prepared outside timing.
- Three extra processes record their first operation calls. These are first-use observations, not cache-flushed or device-startup latency. Timer-pair overhead is reported without subtraction; tiny calls are clock-sensitive.
- ndarray and Candle softmax are explicit stable compositions, not claims about a native softmax API.
- Constructor cases allocate owned 64x64 f32 tensors. Pre-0.6 registry baselines use full(value), explicitly marked in metadata; current workspace runs use zeros/ones. No nested literal reinterpretation is involved.
- All GEMM inputs are C-order and match elementwise. Native output layout differs by library. QR materializes thin Q and R in every implementation. Cholesky returns reusable factors (or NumPy L); no extra factor materialization is timed.
- Pivoted QR materializes thin Q/R and an owned permutation in Kernix, nalgebra and faer. Minimum-norm cases include factorization and four RHS: Kernix uses pivoted QR plus scaled implicit RZ with relative cutoff 1e-12, NumPy uses native lstsq with rcond=1e-12, and nalgebra uses native SVD plus solve with absolute cutoff 1e-10. These algorithms have different costs and truncation policies. Fixtures have a wide rank gap; independent null-space orthogonality and normal-residual checks must both pass 2e-10 before timing. Results do not establish equivalence near a rank threshold or general SVD performance.
- Kernix checks finite values/symmetry. Some competitors validate a narrower contract. No finite-data precondition check was removed to improve timing. Accuracy results and budgets are retained per worker.
- The backward case uses an actual reverse-mode graph in Kernix and Candle for sum(A @ W), with A constant and W trainable. Both copy input/weight data and returned gradients; no manual derivative is used as a framework ranking.
- Allocations are measured in a separately compiled instrumented binary after warmup, outside all timing loops. Counts cover Rust global-allocator requests, not native allocator internals, stack memory or all NumPy allocations. NumPy allocation counts are unavailable, not zero.
- Native engines may retain thread-local packing buffers. Warmed allocation probes exclude first-use allocations and retained scratch; first-use timing and process RSS are separate observations. See the measured library numerical contract for that version.
- Requested-byte peak is additional live Rust allocation during one call, including output; it is not scratch-only memory or peak RSS. RSS is the process high-water mark including fixtures, validation and runtime, read from Linux VmHWM. Other platforms may report unavailable.
- The published cases are allocation-inclusive CPU APIs and graph workloads. Pure internal kernel-only and end-to-end application/model latency are not measured. No workload result implies a complete application frame rate.
- faer is explicitly serial; Rayon and BLAS thread counts are one. No GPU comparison. Python/NumPy timings include Python dispatch. Backend and dependency versions/configuration, governor and RAM are recorded.
- Training stages use batched matmul + bias + layer_norm + tanh + step-two feature slice + MSE (Candle index_select). Forward excludes graph recording; record includes parameter/input/target snapshots and eager forward/loss; backward reuses a prepared graph and returns fresh derivatives. Allocation probes measure the corresponding stage, including graph values/scratch, not graph-container-only bytes. SGD uses fixed precomputed real gradients and includes transactional validation/parameter updates; it is not an end-to-end converging training loop. Candle normalization is an explicit population-statistics composition; its checks/rounding differ. Historical registry baselines without these Tape operations omit the stages, recorded in metadata, rather than substitute manual derivatives.
- Host load/frequency/cache effects are uncontrolled. Report comparator wins and losses; no universal ranking follows. The source archive comes from committed bytes, with result directories excluded. Library dependencies are pinned by the saved driver lockfile.
