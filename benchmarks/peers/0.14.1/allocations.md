# Kernix 0.14.1 · Rust allocation calls

[Median](README.md) · [p95](p95.md) · [Peak bytes](memory.md) · [Allocations](allocations.md) · [CSV](results.csv) · [Method](../../README.md#method) · [vs 0.14.0](versions.md)

[Interactive HTML ↓](https://github.com/moderubias/kernix/releases/download/v0.14.1/kernix-0.14.1-benchmarks.html) · [PDF ↓](https://github.com/moderubias/kernix/releases/download/v0.14.1/kernix-0.14.1-benchmarks.pdf) · [Full evidence ↓](https://github.com/moderubias/kernix/releases/download/v0.14.1/kernix-0.14.1-evidence.zip)

**AMD EPYC 9534 64-Core Processor** · Rust 1.100.1 · Linux · [Measured source e1f2575e](https://github.com/moderubias/kernix/tree/e1f2575e9021de6048a68dfe7bc0bb6703e65268)

Measured in a separate instrumented process after warmup. Excludes pre-existing inputs and native allocations. NumPy and SciPy have no Rust counters. A zero is a measured result.

Bold marks the smallest recorded value on rows with two or more observations. A dash means no comparable value. These are point estimates on a shared machine. Compare across a row only.

The CSV includes separate internal dense and refactor references. NumPy uses dense operands for sparse workloads. The parallel rows request two workers and reuse the output. Other rows request one worker.

## Matrix products

| Operation | Shape · dtype | Kernix | faer | nalgebra | ndarray | Candle |
|---|---|---:|---:|---:|---:|---:|
| Batched multiplication | 4 × 16 × 32 · 1 × 32 × 16 · f32 | **3** | — | — | — | 25 |
| Batched multiplication | 4 × 16 × 32 · 1 × 32 × 16 · f64 | **3** | — | — | — | 25 |
| Independent matrix operands | 128 × 128 · f32 | 3 | — | — | — | — |
| Independent matrix operands | 128 × 128 · f64 | 3 | — | — | — | — |
| Matmul | 64 × 64 · f32 | 3 | **1** | 2 | 2 | 9 |
| Matmul | 128 × 128 · f32 | 3 | **1** | 2 | 2 | 9 |
| Matmul | 256 × 256 · f32 | 3 | **1** | 2 | 2 | 9 |
| Matmul | 32 × 32 · f64 | 2 | **1** | 2 | 2 | 9 |
| Matmul | 64 × 64 · f64 | 3 | **1** | 2 | 2 | 9 |
| Matmul | 128 × 128 · f64 | 3 | **1** | 2 | 2 | 9 |
| Matmul | 256 × 256 · f64 | 3 | **1** | 2 | 2 | 9 |
| Matmul · transposed view | 128 × 128 · f32 | 3 | — | — | — | — |
| Matmul · transposed view | 128 × 128 · f64 | 3 | — | — | — | — |

## Factorizations & solves

| Operation | Shape · dtype | Kernix | faer | nalgebra |
|---|---|---:|---:|---:|
| Cholesky factorization | 64 × 64 · f64 | 2 | 2 | **1** |
| Cholesky factorization | 128 × 128 · f64 | **1** | 2 | **1** |
| Cholesky factorization | 256 × 256 · f64 | 49 | 2 | **1** |
| Cholesky factorization | 512 × 512 · f64 | 161 | 2 | **1** |
| Cholesky rank-one downdate | 256 × 256 · f64 | **2** | — | **2** |
| Cholesky rank-one update | 256 × 256 · f64 | **2** | — | **2** |
| Cholesky rank-one update | 512 × 512 · f64 | **2** | — | **2** |
| Cholesky solve · reused factor | 128 × 128, 1 RHS · f64 | **1** | **1** | **1** |
| Cholesky solve · reused factor | 256 × 256, 64 RHS · f64 | **1** | **1** | **1** |
| Cholesky solve · reused factor | 512 × 512, 128 RHS · f64 | **1** | **1** | **1** |
| LU solve · reused factor | 256 × 256, 64 RHS · f64 | **1** | 2 | **1** |
| Minimum-norm least squares | 32 × 64, rank 32, 4 RHS · f64 | **13** | — | 15 |
| Minimum-norm least squares | 64 × 32, rank 16, 4 RHS · f64 | **13** | — | 15 |
| Pivoted QR | 96 × 32 · f64 | **7** | 10 | **7** |
| Pivoted QR | 256 × 64 · f64 | **7** | 10 | **7** |
| Thin QR | 96 × 32 · f64 | **4** | 7 | **4** |
| Thin QR | 256 × 64 · f64 | **4** | 7 | **4** |
| Thin QR | 512 × 128 · f64 | 43 | 7 | **4** |
| Thin QR | 1024 × 256 · f64 | 76 | 7 | **4** |

## Spectral methods

| Operation | Shape · dtype | Kernix | faer | nalgebra |
|---|---|---:|---:|---:|
| Symmetric eigen | 24 × 24 · f64 | **3** | **3** | 6 |
| Symmetric eigen | 64 × 64 · f64 | **3** | **3** | 6 |
| Thin SVD | 24 × 24 · f64 | **3** | 4 | 13 |
| Thin SVD | 64 × 64 · f64 | **3** | 4 | 13 |
| Thin SVD | 96 × 32 · f64 | **3** | 4 | 13 |

## Sparse matrices

| Operation | Shape · dtype | Kernix | faer |
|---|---|---:|---:|
| Automatic CSR construction | 512 × 512 · clone + scan + compress · f64 | 4 | — |
| CSR × vector · reuse | 2048 × 2048 · tridiagonal · f64 | **0** | **0** |
| Conjugate gradients | 2048 × 2048 · tridiagonal · f64 | 2 | — |
| Sparse matrix × vector | 2048 × 2048 · five diagonals · f64 | **1** | **1** |
| Sparse × dense matrix | 512 × 512 · 32 RHS · five diagonals · f32 | **1** | **1** |
| Sparse × dense matrix | 512 × 512 · 32 RHS · five diagonals · f64 | **1** | **1** |
| Sparse × sparse matrix | 256 × 256 · five diagonals each · f64 | 4 | — |

## Training & autodiff

| Operation | Shape · dtype | Kernix | Candle |
|---|---|---:|---:|
| Model backward | prepared graph → fresh gradients · f64 | **23** | 449 |
| Model inference | batched normalized/sliced MLP · f64 | **17** | 123 |
| Model recording + forward | batched normalized/sliced MLP · f64 | **20** | 146 |
| Parameter update | transactional SGD, fixed gradients · f64 | 5 | — |
| Record + backward | sum(A · W), 32 × 16 · 16 × 8 · f64 | **15** | 113 |
| Shared-variable backward | sum(X * X), 64 × 32 · prepared graph · f64 | **6** | 58 |

## Parallel products

| Operation | Shape · dtype | Kernix |
|---|---|---:|
| Matmul · 2 workers · reused output | 128 × 128 · f32 | 2 |
| Matmul · 2 workers · reused output | 64 × 64 · f64 | 2 |
| Matmul · 2 workers · reused output | 128 × 128 · f64 | 2 |
| Matmul · 2 workers · reused output | 256 × 256 · f64 | 2 |

## Tensor contractions

| Operation | Shape · dtype | Kernix |
|---|---|---:|
| Coalesced tensor contraction | 16 × 32 × 8 · 32 × 8 × 16 · f64 | 9 |

## Activations

| Operation | Shape · dtype | Kernix | ndarray | Candle |
|---|---|---:|---:|---:|
| Row softmax | 256 × 64 · f64 | **1** | **1** | 37 |

## Creation

| Operation | Shape · dtype | Kernix | faer | ndarray | Candle |
|---|---|---:|---:|---:|---:|
| Create ones | 64 × 64 · f32 | **1** | **1** | **1** | 7 |
| Create zeros | 64 × 64 · f32 | **1** | **1** | **1** | 5 |

[Raw samples](raw.json.gz) · [Supplement](supplement.json.gz) · [Driver lockfile](driver.Cargo.lock) · [Release history](../../results/README.md)
