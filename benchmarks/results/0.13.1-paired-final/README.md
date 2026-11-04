# Kernix 0.13.1 vs 0.13.0 · paired processes

Current: `0.13.1-final`. Baseline: `0.13.0-registry-0131`.

9 fresh-process pairs per workload. Lower ratio is faster.
95% bootstrap intervals resample process pairs, not individual calls. Exploratory intervals do not correct for multiple comparisons.
Shared-machine drift and small sample counts remain limits; these are not per-call p95 intervals.

| Workload | Current / baseline latency | 95% interval |
|---|---:|---:|
| Sparse matrix × vector 2048 × 2048 · five diagonals f64 | 1.000× | [0.999, 1.001] |
| Sparse × dense matrix 512 × 512 · 32 RHS · five diagonals f64 | 0.989× | [0.973, 0.993] |
| Sparse × dense matrix 512 × 512 · 32 RHS · five diagonals f32 | 0.986× | [0.982, 0.988] |
| Sparse × sparse matrix 256 × 256 · five diagonals each f64 | 0.720× | [0.716, 0.728] |
| Automatic CSR construction 512 × 512 · clone + scan + compress f64 | 0.963× | [0.951, 0.972] |
| Model inference batched normalized/sliced MLP f64 | 1.023× | [0.995, 1.040] |
| Model recording + forward batched normalized/sliced MLP f64 | 0.978× | [0.956, 0.993] |
| Model backward prepared graph → fresh gradients f64 | 0.976× | [0.956, 0.992] |
| Matrix multiplication 128 × 128 · 128 × 128 f64 | 1.001× | [0.997, 1.012] |
| Matrix multiplication 128 × 128 · 128 × 128 f32 | 1.009× | [1.004, 1.012] |
| Thin QR 256 × 64 f64 | 1.022× | [1.013, 1.026] |
| Cholesky factorization 128 × 128 f64 | 1.004× | [0.997, 1.009] |

Full worker samples, accuracy checks, randomized order, executable hashes and source metadata: [paired.json](paired.json).
