# Kernix 0.14.1 · Peak additional Rust allocation · bytes

[Median](README.md) · [p95](p95.md) · [Peak bytes](memory.md) · [Allocations](allocations.md) · [CSV](results.csv) · [Method](../../README.md#method) · [vs 0.14.0](versions.md)

[Interactive HTML ↓](https://github.com/moderubias/kernix/releases/download/v0.14.1/kernix-0.14.1-benchmarks.html) · [PDF ↓](https://github.com/moderubias/kernix/releases/download/v0.14.1/kernix-0.14.1-benchmarks.pdf) · [Full evidence ↓](https://github.com/moderubias/kernix/releases/download/v0.14.1/kernix-0.14.1-evidence.zip)

**AMD EPYC 9534 64-Core Processor** · Rust 1.100.1 · Linux · [Measured source e1f2575e](https://github.com/moderubias/kernix/tree/e1f2575e9021de6048a68dfe7bc0bb6703e65268)

Measured in a separate instrumented process after warmup. Excludes pre-existing inputs and native allocations. NumPy and SciPy have no Rust counters. A zero is a measured result.

Bold marks the smallest recorded value on rows with two or more observations. A dash means no comparable value. These are point estimates on a shared machine. Compare across a row only.

The CSV includes separate internal dense and refactor references. NumPy uses dense operands for sparse workloads. The parallel rows request two workers and reuse the output. Other rows request one worker.

## Matrix products

| Operation | Shape · dtype | Kernix | faer | nalgebra | ndarray | Candle |
|---|---|---:|---:|---:|---:|---:|
| Batched multiplication | 4 × 16 × 32 · 1 × 32 × 16 · f32 | **4,104** | — | — | — | 13,400 |
| Batched multiplication | 4 × 16 × 32 · 1 × 32 × 16 · f64 | **8,200** | — | — | — | 25,688 |
| Independent matrix operands | 128 × 128 · f32 | 65,544 | — | — | — | — |
| Independent matrix operands | 128 × 128 · f64 | 131,080 | — | — | — | — |
| Matmul | 64 × 64 · f32 | 16,640 | **16,384** | 49,152 | 49,152 | 16,720 |
| Matmul | 128 × 128 · f32 | 65,544 | **65,536** | 163,840 | 163,840 | 65,808 |
| Matmul | 256 × 256 · f32 | 262,152 | **262,144** | 589,824 | 589,824 | 262,416 |
| Matmul | 32 × 32 · f64 | **8,192** | **8,192** | 24,576 | 24,576 | 8,784 |
| Matmul | 64 × 64 · f64 | 33,024 | **32,768** | 98,304 | 98,304 | 33,104 |
| Matmul | 128 × 128 · f64 | 131,080 | **131,072** | 327,680 | 327,680 | 131,344 |
| Matmul | 256 × 256 · f64 | 524,296 | **524,288** | 1,179,648 | 1,179,648 | 524,560 |
| Matmul · transposed view | 128 × 128 · f32 | 163,840 | — | — | — | — |
| Matmul · transposed view | 128 × 128 · f64 | 327,680 | — | — | — | — |

## Factorizations & solves

| Operation | Shape · dtype | Kernix | faer | nalgebra |
|---|---|---:|---:|---:|
| Cholesky factorization | 64 × 64 · f64 | 33,280 | 33,280 | **32,768** |
| Cholesky factorization | 128 × 128 · f64 | **131,072** | 132,096 | **131,072** |
| Cholesky factorization | 256 × 256 · f64 | 645,120 | 526,336 | **524,288** |
| Cholesky factorization | 512 × 512 · f64 | 2,269,184 | 2,101,248 | **2,097,152** |
| Cholesky rank-one downdate | 256 × 256 · f64 | **526,336** | — | **526,336** |
| Cholesky rank-one update | 256 × 256 · f64 | **526,336** | — | **526,336** |
| Cholesky rank-one update | 512 × 512 · f64 | **2,101,248** | — | **2,101,248** |
| Cholesky solve · reused factor | 128 × 128, 1 RHS · f64 | **1,024** | **1,024** | **1,024** |
| Cholesky solve · reused factor | 256 × 256, 64 RHS · f64 | **131,072** | **131,072** | **131,072** |
| Cholesky solve · reused factor | 512 × 512, 128 RHS · f64 | **524,288** | **524,288** | **524,288** |
| LU solve · reused factor | 256 × 256, 64 RHS · f64 | **131,072** | 262,144 | **131,072** |
| Minimum-norm least squares | 32 × 64, rank 32, 4 RHS · f64 | 44,800 | — | **42,232** |
| Minimum-norm least squares | 64 × 32, rank 16, 4 RHS · f64 | 41,984 | — | **41,976** |
| Pivoted QR | 96 × 32 · f64 | **58,368** | 68,352 | **58,368** |
| Pivoted QR | 256 × 64 · f64 | **296,960** | 333,312 | **296,960** |
| Thin QR | 96 × 32 · f64 | **57,600** | 67,584 | **57,600** |
| Thin QR | 256 × 64 · f64 | **295,424** | 331,776 | **295,424** |
| Thin QR | 512 × 128 · f64 | 1,901,576 | 1,343,488 | **1,180,672** |
| Thin QR | 1024 × 256 · f64 | 5,572,616 | 5,308,416 | **4,720,640** |

## Spectral methods

| Operation | Shape · dtype | Kernix | faer | nalgebra |
|---|---|---:|---:|---:|
| Symmetric eigen | 24 × 24 · f64 | **5,376** | 13,440 | 9,776 |
| Symmetric eigen | 64 × 64 · f64 | **34,816** | 76,800 | 67,056 |
| Thin SVD | 24 × 24 · f64 | **9,408** | 31,552 | 14,584 |
| Thin SVD | 64 × 64 · f64 | **66,048** | 186,432 | 100,344 |
| Thin SVD | 96 × 32 · f64 | **33,024** | 103,488 | 58,360 |

## Sparse matrices

| Operation | Shape · dtype | Kernix | faer |
|---|---|---:|---:|
| Automatic CSR construction | 512 × 512 · clone + scan + compress · f64 | 2,142,216 | — |
| CSR × vector · reuse | 2048 × 2048 · tridiagonal · f64 | **0** | **0** |
| Conjugate gradients | 2048 × 2048 · tridiagonal · f64 | 65,536 | — |
| Sparse matrix × vector | 2048 × 2048 · five diagonals · f64 | **16,384** | **16,384** |
| Sparse × dense matrix | 512 × 512 · 32 RHS · five diagonals · f32 | **65,536** | **65,536** |
| Sparse × dense matrix | 512 × 512 · 32 RHS · five diagonals · f64 | **131,072** | **131,072** |
| Sparse × sparse matrix | 256 × 256 · five diagonals each · f64 | 67,752 | — |

## Training & autodiff

| Operation | Shape · dtype | Kernix | Candle |
|---|---|---:|---:|
| Model backward | prepared graph → fresh gradients · f64 | **4,480** | 8,212 |
| Model inference | batched normalized/sliced MLP · f64 | **1,288** | 3,840 |
| Model recording + forward | batched normalized/sliced MLP · f64 | **6,712** | 9,960 |
| Parameter update | transactional SGD, fixed gradients · f64 | 688 | — |
| Record + backward | sum(A · W), 32 × 16 · 16 × 8 · f64 | **18,376** | 27,900 |
| Shared-variable backward | sum(X * X), 64 × 32 · prepared graph · f64 | **33,384** | 99,956 |

## Parallel products

| Operation | Shape · dtype | Kernix |
|---|---|---:|
| Matmul · 2 workers · reused output | 128 × 128 · f32 | 16 |
| Matmul · 2 workers · reused output | 64 × 64 · f64 | 98,304 |
| Matmul · 2 workers · reused output | 128 × 128 · f64 | 16 |
| Matmul · 2 workers · reused output | 256 × 256 · f64 | 8 |

## Tensor contractions

| Operation | Shape · dtype | Kernix |
|---|---|---:|
| Coalesced tensor contraction | 16 × 32 × 8 · 32 × 8 × 16 · f64 | 2,166 |

## Activations

| Operation | Shape · dtype | Kernix | ndarray | Candle |
|---|---|---:|---:|---:|
| Row softmax | 256 × 64 · f64 | **131,072** | **131,072** | 265,176 |

## Creation

| Operation | Shape · dtype | Kernix | faer | ndarray | Candle |
|---|---|---:|---:|---:|---:|
| Create ones | 64 × 64 · f32 | **16,384** | **16,384** | **16,384** | 16,688 |
| Create zeros | 64 × 64 · f32 | **16,384** | **16,384** | **16,384** | 16,640 |

[Raw samples](raw.json.gz) · [Supplement](supplement.json.gz) · [Driver lockfile](driver.Cargo.lock) · [Release history](../../results/README.md)
