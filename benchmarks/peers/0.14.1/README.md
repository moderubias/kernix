# Kernix 0.14.1 · Median latency · µs

[Median](README.md) · [p95](p95.md) · [Peak bytes](memory.md) · [Allocations](allocations.md) · [CSV](results.csv) · [Method](../../README.md#method) · [vs 0.14.0](versions.md)

[Interactive HTML ↓](https://github.com/moderubias/kernix/releases/download/v0.14.1/kernix-0.14.1-benchmarks.html) · [PDF ↓](https://github.com/moderubias/kernix/releases/download/v0.14.1/kernix-0.14.1-benchmarks.pdf) · [Full evidence ↓](https://github.com/moderubias/kernix/releases/download/v0.14.1/kernix-0.14.1-evidence.zip)

**AMD EPYC 9534 64-Core Processor** · Rust 1.100.1 · Linux · [Measured source e1f2575e](https://github.com/moderubias/kernix/tree/e1f2575e9021de6048a68dfe7bc0bb6703e65268)

![Four selected workloads](overview.svg)

## Head-to-head medians

| Library | Version | Shared cases | Lower Kernix median | Lower peer median | Equal |
|---|---|---:|---:|---:|---:|
| faer | 0.24.4 | 32 | 6 | 26 | 0 |
| nalgebra | 0.35.0 | 31 | 21 | 10 | 0 |
| ndarray | 0.17.2 | 10 | 6 | 4 | 0 |
| Candle | 0.11.1 | 17 | 12 | 5 | 0 |
| NumPy | 2.5.5 | 41 | 27 | 14 | 0 |
| SciPy | 1.18.1 | 11 | 6 | 5 | 0 |

Each peer covers a different set of operations. Counts include near ties. The SGD update has no external match.

Bold marks the smallest recorded value on rows with two or more observations. A dash means no comparable value. These are point estimates on a shared machine. Compare across a row only.

The CSV includes separate internal dense and refactor references. NumPy uses dense operands for sparse workloads. The parallel rows request two workers and reuse the output. Other rows request one worker.

## Matrix products

| Operation | Shape · dtype | Kernix | faer | nalgebra | ndarray | Candle | NumPy |
|---|---|---:|---:|---:|---:|---:|---:|
| Batched multiplication | 4 × 16 × 32 · 1 × 32 × 16 · f32 | **1.042** | — | — | — | 1.753 | 2.163 |
| Batched multiplication | 4 × 16 × 32 · 1 × 32 × 16 · f64 | **2.093** | — | — | — | 2.744 | 2.785 |
| Independent matrix operands | 128 × 128 · f32 | **45.64** | — | — | — | — | 50.5 |
| Independent matrix operands | 128 × 128 · f64 | **87.01** | — | — | — | — | 102.52 |
| Matmul | 64 × 64 · f32 | 6.31 | **5.76** | 7.191 | 7.541 | 6.099 | 6.33 |
| Matmul | 128 × 128 · f32 | 45.16 | **44.03** | 89.78 | 93.72 | 44.91 | 49.91 |
| Matmul | 256 × 256 · f32 | 544.18 | **360.65** | 658.5 | 660.92 | 443.11 | 392.16 |
| Matmul | 32 × 32 · f64 | **1.633** | 1.783 | 1.973 | 2.313 | 1.793 | 3.144 |
| Matmul | 64 × 64 · f64 | 12.09 | **11.34** | 14.91 | 12.83 | 17.07 | 11.52 |
| Matmul | 128 × 128 · f64 | 84.81 | **84.29** | 215.1 | 215.26 | 90.35 | 113.53 |
| Matmul | 256 × 256 · f64 | 743.99 | 739.76 | 756.09 | **735.96** | 757.98 | 755.52 |
| Matmul · transposed view | 128 × 128 · f32 | 75.06 | — | — | — | — | **50.93** |
| Matmul · transposed view | 128 × 128 · f64 | 229.13 | — | — | — | — | **98.85** |

## Factorizations & solves

| Operation | Shape · dtype | Kernix | faer | nalgebra | NumPy |
|---|---|---:|---:|---:|---:|
| Cholesky factorization | 64 × 64 · f64 | 21.88 | **16.75** | 17.87 | 18.11 |
| Cholesky factorization | 128 × 128 · f64 | 182.43 | **43.6** | 114.55 | 85.83 |
| Cholesky factorization | 256 × 256 · f64 | 674.22 | **307.83** | 823.98 | 1252.5 |
| Cholesky factorization | 512 × 512 · f64 | 4304.3 | **1864.9** | 6475.7 | 7292.6 |
| Cholesky rank-one downdate | 256 × 256 · f64 | 95.44 | — | **36.08** | — |
| Cholesky rank-one update | 256 × 256 · f64 | 96.27 | — | **32.69** | — |
| Cholesky rank-one update | 512 × 512 · f64 | 493.28 | — | **156.15** | — |
| Cholesky solve · reused factor | 128 × 128, 1 RHS · f64 | 15.49 | **5.229** | 6.981 | — |
| Cholesky solve · reused factor | 256 × 256, 64 RHS · f64 | 509.42 | **271.35** | 1305.7 | — |
| Cholesky solve · reused factor | 512 × 512, 128 RHS · f64 | 3211.6 | **2006** | 10640.3 | — |
| LU solve · reused factor | 256 × 256, 64 RHS · f64 | 429.18 | **341.85** | 947.51 | — |
| Minimum-norm least squares | 32 × 64, rank 32, 4 RHS · f64 | **74.48** | — | 215.48 | 183.8 |
| Minimum-norm least squares | 64 × 32, rank 16, 4 RHS · f64 | **43.52** | — | 130.11 | 132.06 |
| Pivoted QR | 96 × 32 · f64 | 56.2 | **36.49** | 90.48 | — |
| Pivoted QR | 256 × 64 · f64 | 534.9 | **430.1** | 940.21 | — |
| Thin QR | 96 × 32 · f64 | 48.39 | **44.85** | 53.72 | 74.06 |
| Thin QR | 256 × 64 · f64 | 470.78 | **420.31** | 577.05 | 447.03 |
| Thin QR | 512 × 128 · f64 | 2774.6 | **2576.4** | 4552.4 | 3107.6 |
| Thin QR | 1024 × 256 · f64 | 20907.7 | **14699.6** | 38850.4 | 17735.3 |

## Spectral methods

| Operation | Shape · dtype | Kernix | faer | nalgebra | NumPy | SciPy |
|---|---|---:|---:|---:|---:|---:|
| Symmetric eigen | 24 × 24 · f64 | 32.05 | 47.08 | **26.48** | 75.95 | 92.73 |
| Symmetric eigen | 64 × 64 · f64 | **149.22** | 173.37 | 160.18 | 203.99 | 243.63 |
| Thin SVD | 24 × 24 · f64 | 123.6 | 85.52 | **50.51** | 143.72 | 108.36 |
| Thin SVD | 64 × 64 · f64 | 1417.9 | 400.92 | 300.92 | 338.43 | **280.2** |
| Thin SVD | 96 × 32 · f64 | 481.6 | 164.69 | **126.86** | 181.98 | 160.16 |

## Sparse matrices

| Operation | Shape · dtype | Kernix | faer | NumPy | SciPy |
|---|---|---:|---:|---:|---:|
| Automatic CSR construction | 512 × 512 · clone + scan + compress · f64 | 521.74 | — | **53.63** | 1148 |
| CSR × vector · reuse | 2048 × 2048 · tridiagonal · f64 | 6.37 | **4.277** | — | — |
| Conjugate gradients | 2048 × 2048 · tridiagonal · f64 | **316.27** | — | — | 539.98 |
| Sparse matrix × vector | 2048 × 2048 · five diagonals · f64 | 17.38 | **9.244** | 1238.3 | 12.93 |
| Sparse × dense matrix | 512 × 512 · 32 RHS · five diagonals · f32 | **14.42** | 55.48 | 205.55 | 16.67 |
| Sparse × dense matrix | 512 × 512 · 32 RHS · five diagonals · f64 | **24.3** | 61.21 | 443.31 | 41.51 |
| Sparse × sparse matrix | 256 × 256 · five diagonals each · f64 | 79.81 | — | 776.94 | **73.7** |

## Training & autodiff

| Operation | Shape · dtype | Kernix | Candle |
|---|---|---:|---:|
| Model backward | prepared graph → fresh gradients · f64 | **6.349** | 17.25 |
| Model inference | batched normalized/sliced MLP · f64 | **4.637** | 6.53 |
| Model recording + forward | batched normalized/sliced MLP · f64 | **5.468** | 8.884 |
| Parameter update | transactional SGD, fixed gradients · f64 | 1.092 | — |
| Record + backward | sum(A · W), 32 × 16 · 16 × 8 · f64 | **3.926** | 5.849 |
| Shared-variable backward | sum(X * X), 64 × 32 · prepared graph · f64 | **2.935** | 6.51 |

## Parallel products

| Operation | Shape · dtype | Kernix | NumPy |
|---|---|---:|---:|
| Matmul · 2 workers · reused output | 128 × 128 · f32 | **43.28** | 72.99 |
| Matmul · 2 workers · reused output | 64 × 64 · f64 | 19.78 | **12.34** |
| Matmul · 2 workers · reused output | 128 × 128 · f64 | **69.02** | 122.71 |
| Matmul · 2 workers · reused output | 256 × 256 · f64 | **530.2** | 628.02 |

## Tensor contractions

| Operation | Shape · dtype | Kernix | NumPy |
|---|---|---:|---:|
| Coalesced tensor contraction | 16 × 32 × 8 · 32 × 8 × 16 · f64 | 17.89 | **9.594** |

## Activations

| Operation | Shape · dtype | Kernix | ndarray | Candle | NumPy |
|---|---|---:|---:|---:|---:|
| Row softmax | 256 × 64 · f64 | 117.68 | 89.17 | 105.44 | **60.44** |

## Creation

| Operation | Shape · dtype | Kernix | faer | ndarray | Candle | NumPy |
|---|---|---:|---:|---:|---:|---:|
| Create ones | 64 × 64 · f32 | 0.44 | 0.401 | **0.332** | 0.461 | 1.632 |
| Create zeros | 64 × 64 · f32 | 0.341 | 0.391 | **0.24** | 0.28 | 0.521 |

[Raw samples](raw.json.gz) · [Supplement](supplement.json.gz) · [Driver lockfile](driver.Cargo.lock) · [Release history](../../results/README.md)
