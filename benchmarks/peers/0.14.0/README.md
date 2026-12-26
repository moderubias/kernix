# Kernix 0.14.0 · Median latency · µs

[Median](README.md) · [p95](p95.md) · [Peak bytes](memory.md) · [Allocations](allocations.md) · [CSV](results.csv) · [Method](../../README.md#method)

[Interactive HTML ↓](https://github.com/moderubias/kernix/releases/download/v0.14.0/kernix-0.14.0-benchmarks.html) · [PDF ↓](https://github.com/moderubias/kernix/releases/download/v0.14.0/kernix-0.14.0-benchmarks.pdf) · [Full evidence ↓](https://github.com/moderubias/kernix/releases/download/v0.14.0/kernix-0.14.0-evidence.zip)

**AMD EPYC 9534 64-Core Processor** · Rust 1.100.1 · Linux · [Measured source 5bc8eef9](https://github.com/moderubias/kernix/tree/5bc8eef980fec374166c0a38fea0cff5d270f77b)

![Four selected workloads](overview.svg)

## Head-to-head medians

| Library | Version | Shared cases | Lower Kernix median | Lower peer median | Equal |
|---|---|---:|---:|---:|---:|
| faer | 0.24.4 | 32 | 8 | 24 | 0 |
| nalgebra | 0.35.0 | 31 | 19 | 12 | 0 |
| ndarray | 0.17.2 | 10 | 5 | 5 | 0 |
| Candle | 0.11.1 | 17 | 11 | 6 | 0 |
| NumPy | 2.5.5 | 41 | 25 | 16 | 0 |
| SciPy | 1.18.1 | 11 | 5 | 6 | 0 |

Each peer covers a different set of operations. Counts include near ties. The SGD update has no external match.

Bold marks the smallest recorded value on rows with two or more observations. A dash means no comparable value. These are point estimates on a shared machine. Compare across a row only.

The CSV includes separate internal dense and refactor references. NumPy uses dense operands for sparse workloads. The parallel rows request two workers and reuse the output. Other rows request one worker.

## Matrix products

| Operation | Shape · dtype | Kernix | faer | nalgebra | ndarray | Candle | NumPy |
|---|---|---:|---:|---:|---:|---:|---:|
| Batched multiplication | 4 × 16 × 32 · 1 × 32 × 16 · f32 | **1.021** | — | — | — | 1.874 | 3.285 |
| Batched multiplication | 4 × 16 × 32 · 1 × 32 × 16 · f64 | **2.243** | — | — | — | 2.855 | 3.615 |
| Independent matrix operands | 128 × 128 · f32 | **44.73** | — | — | — | — | 48.5 |
| Independent matrix operands | 128 × 128 · f64 | **91.71** | — | — | — | — | 110.37 |
| Matmul | 64 × 64 · f32 | 6.16 | **6.129** | 7.852 | 7.581 | 7.762 | 6.39 |
| Matmul | 128 × 128 · f32 | 53.12 | 48.41 | 93.52 | 87.98 | **44.56** | 51.58 |
| Matmul | 256 × 256 · f32 | **356.25** | 362 | 703.9 | 761.62 | 403.32 | 378.66 |
| Matmul | 32 × 32 · f64 | 2.063 | 2.103 | 2.043 | 1.973 | **1.932** | 3.265 |
| Matmul | 64 × 64 · f64 | 12.22 | 14.73 | 14.41 | 15.03 | 12.12 | **12.07** |
| Matmul | 128 × 128 · f64 | 92.43 | **87.88** | 220.44 | 211.65 | 92.7 | 102.65 |
| Matmul | 256 × 256 · f64 | 962.8 | 754.88 | 773.46 | **719.22** | 975.63 | 808.47 |
| Matmul · transposed view | 128 × 128 · f32 | 82.08 | — | — | — | — | **53.59** |
| Matmul · transposed view | 128 × 128 · f64 | 231.5 | — | — | — | — | **114.89** |

## Factorizations & solves

| Operation | Shape · dtype | Kernix | faer | nalgebra | NumPy |
|---|---|---:|---:|---:|---:|
| Cholesky factorization | 64 × 64 · f64 | 21.76 | **7.672** | 19.48 | 18.99 |
| Cholesky factorization | 128 × 128 · f64 | 175.98 | **53.88** | 163.41 | 94.15 |
| Cholesky factorization | 256 × 256 · f64 | 734.77 | **296.57** | 843.33 | 1268.4 |
| Cholesky factorization | 512 × 512 · f64 | 4239.4 | **1983.1** | 7132.2 | 7672.1 |
| Cholesky rank-one downdate | 256 × 256 · f64 | 159.1 | — | **28.89** | — |
| Cholesky rank-one update | 256 × 256 · f64 | 110.6 | — | **28.74** | — |
| Cholesky rank-one update | 512 × 512 · f64 | 509.82 | — | **148.56** | — |
| Cholesky solve · reused factor | 128 × 128, 1 RHS · f64 | 19.66 | **5.418** | 5.468 | — |
| Cholesky solve · reused factor | 256 × 256, 64 RHS · f64 | 549.37 | **261.55** | 1605.1 | — |
| Cholesky solve · reused factor | 512 × 512, 128 RHS · f64 | 3935.5 | **2131.7** | 10755.7 | — |
| LU solve · reused factor | 256 × 256, 64 RHS · f64 | 362.18 | **359.19** | 1095.5 | — |
| Minimum-norm least squares | 32 × 64, rank 32, 4 RHS · f64 | **64.29** | — | 172.02 | 181.47 |
| Minimum-norm least squares | 64 × 32, rank 16, 4 RHS · f64 | **52.48** | — | 99.36 | 97.21 |
| Pivoted QR | 96 × 32 · f64 | 56.8 | **37.26** | 109.64 | — |
| Pivoted QR | 256 × 64 · f64 | 577.51 | **441.28** | 884.3 | — |
| Thin QR | 96 × 32 · f64 | **48.02** | 55.46 | 65.09 | 67.64 |
| Thin QR | 256 × 64 · f64 | 514.34 | 491.14 | 546.15 | **485.74** |
| Thin QR | 512 × 128 · f64 | 2661.2 | **2524.2** | 4985.2 | 3313.4 |
| Thin QR | 1024 × 256 · f64 | 21922 | **14910.6** | 38247.3 | 18513.8 |

## Spectral methods

| Operation | Shape · dtype | Kernix | faer | nalgebra | NumPy | SciPy |
|---|---|---:|---:|---:|---:|---:|
| Symmetric eigen | 24 × 24 · f64 | 33.89 | 48.64 | **27.68** | 56.25 | 89 |
| Symmetric eigen | 64 × 64 · f64 | **144.89** | 150.35 | 177.7 | 178.98 | 216.53 |
| Thin SVD | 24 × 24 · f64 | 143.3 | 83.72 | **51.94** | 111.41 | 109.94 |
| Thin SVD | 64 × 64 · f64 | 1537.2 | 363.85 | **279.25** | 311.79 | 283.75 |
| Thin SVD | 96 × 32 · f64 | 516.01 | 163.85 | **133.23** | 166.71 | 167.09 |

## Sparse matrices

| Operation | Shape · dtype | Kernix | faer | NumPy | SciPy |
|---|---|---:|---:|---:|---:|
| Automatic CSR construction | 512 × 512 · clone + scan + compress · f64 | 473.05 | — | **60.22** | 1305.2 |
| CSR × vector · reuse | 2048 × 2048 · tridiagonal · f64 | 6.419 | **4.346** | — | — |
| Conjugate gradients | 2048 × 2048 · tridiagonal · f64 | **304.45** | — | — | 552.08 |
| Sparse matrix × vector | 2048 × 2048 · five diagonals · f64 | 10.87 | 10.24 | 1318.3 | **8.653** |
| Sparse × dense matrix | 512 × 512 · 32 RHS · five diagonals · f32 | 24.64 | 67.81 | 229.72 | **16.01** |
| Sparse × dense matrix | 512 × 512 · 32 RHS · five diagonals · f64 | **24.57** | 63.54 | 486.65 | 33.24 |
| Sparse × sparse matrix | 256 × 256 · five diagonals each · f64 | 88.03 | — | 802.39 | **62.84** |

## Training & autodiff

| Operation | Shape · dtype | Kernix | Candle |
|---|---|---:|---:|
| Model backward | prepared graph → fresh gradients · f64 | **6.539** | 15.97 |
| Model inference | batched normalized/sliced MLP · f64 | **3.096** | 6.902 |
| Model recording + forward | batched normalized/sliced MLP · f64 | **5.589** | 9.524 |
| Parameter update | transactional SGD, fixed gradients · f64 | 0.742 | — |
| Record + backward | sum(A · W), 32 × 16 · 16 × 8 · f64 | **2.724** | 6.02 |
| Shared-variable backward | sum(X * X), 64 × 32 · prepared graph · f64 | **2.955** | 6.18 |

## Parallel products

| Operation | Shape · dtype | Kernix | NumPy |
|---|---|---:|---:|
| Matmul · 2 workers · reused output | 128 × 128 · f32 | **35.97** | 82.42 |
| Matmul · 2 workers · reused output | 64 × 64 · f64 | 24.38 | **13.16** |
| Matmul · 2 workers · reused output | 128 × 128 · f64 | **78.96** | 139.93 |
| Matmul · 2 workers · reused output | 256 × 256 · f64 | **491.46** | 658.47 |

## Tensor contractions

| Operation | Shape · dtype | Kernix | NumPy |
|---|---|---:|---:|
| Coalesced tensor contraction | 16 × 32 × 8 · 32 × 8 × 16 · f64 | 18.05 | **9.835** |

## Activations

| Operation | Shape · dtype | Kernix | ndarray | Candle | NumPy |
|---|---|---:|---:|---:|---:|
| Row softmax | 256 × 64 · f64 | 153.83 | 95.14 | 109.73 | **73.94** |

## Creation

| Operation | Shape · dtype | Kernix | faer | ndarray | Candle | NumPy |
|---|---|---:|---:|---:|---:|---:|
| Create ones | 64 × 64 · f32 | 0.48 | 0.411 | **0.38** | 0.441 | 2.894 |
| Create zeros | 64 × 64 · f32 | 0.39 | 0.271 | **0.211** | 0.341 | 0.771 |

[Raw samples](raw.json.gz) · [Supplement](supplement.json.gz) · [Driver lockfile](driver.Cargo.lock) · [Release history](../../results/README.md)
