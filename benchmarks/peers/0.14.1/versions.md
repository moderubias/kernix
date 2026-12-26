# Kernix 0.14.1 vs 0.14.0

[Median](README.md) · [p95](p95.md) · [Peak bytes](memory.md) · [Allocations](allocations.md) · [CSV](results.csv) · [Method](../../README.md#method) · [vs 0.14.0](versions.md)

Each row uses nine fresh-process pairs. Negative changes indicate lower latency. The interval resamples process-level p50 ratios, with no adjustment for multiple tests. It is separate from the p95 of individual calls. See the [paired samples](paired.json.gz) and [interior-axis study](axis/README.md).

| Operation | Shape · dtype | Change | 95% interval | Direction |
|---|---|---:|---:|---|
| Batched multiplication | 4 × 16 × 32 · 1 × 32 × 16 · f32 | -5.67% | -27.62% to +35.36% | Inconclusive |
| Batched multiplication | 4 × 16 × 32 · 1 × 32 × 16 · f64 | -1.06% | -7.98% to +16.42% | Inconclusive |
| Independent matrix operands | 128 × 128 · f32 | +2.85% | -24.96% to +29.32% | Inconclusive |
| Independent matrix operands | 128 × 128 · f64 | -12.36% | -26.04% to +3.73% | Inconclusive |
| Matmul | 64 × 64 · f32 | -2.26% | -27.01% to +31.01% | Inconclusive |
| Matmul | 128 × 128 · f32 | -2.21% | -11.16% to +19.21% | Inconclusive |
| Matmul | 256 × 256 · f32 | +2.06% | -4.00% to +23.82% | Inconclusive |
| Matmul | 32 × 32 · f64 | -0.92% | -13.81% to +1.79% | Inconclusive |
| Matmul | 64 × 64 · f64 | +1.44% | -24.08% to +5.37% | Inconclusive |
| Matmul | 128 × 128 · f64 | -12.34% | -17.53% to +7.64% | Inconclusive |
| Matmul | 256 × 256 · f64 | +6.94% | -3.29% to +18.80% | Inconclusive |
| Matmul · transposed view | 128 × 128 · f32 | +1.28% | -6.61% to +3.67% | Inconclusive |
| Matmul · transposed view | 128 × 128 · f64 | +0.92% | -2.97% to +2.54% | Inconclusive |
| Cholesky factorization | 64 × 64 · f64 | +0.09% | -18.42% to +64.21% | Inconclusive |
| Cholesky factorization | 128 × 128 · f64 | +10.21% | -4.04% to +14.45% | Inconclusive |
| Cholesky factorization | 256 × 256 · f64 | -0.17% | -8.05% to +11.72% | Inconclusive |
| Cholesky factorization | 512 × 512 · f64 | -2.33% | -5.18% to +1.95% | Inconclusive |
| Cholesky rank-one downdate | 256 × 256 · f64 | -1.36% | -21.15% to +29.84% | Inconclusive |
| Cholesky rank-one update | 256 × 256 · f64 | +20.14% | -1.10% to +28.17% | Inconclusive |
| Cholesky rank-one update | 512 × 512 · f64 | +2.89% | -8.52% to +10.82% | Inconclusive |
| Cholesky solve · reused factor | 128 × 128, 1 RHS · f64 | -22.03% | -28.39% to +0.61% | Inconclusive |
| Cholesky solve · reused factor | 256 × 256, 64 RHS · f64 | -1.87% | -5.39% to +6.79% | Inconclusive |
| Cholesky solve · reused factor | 512 × 512, 128 RHS · f64 | +0.26% | -13.04% to +8.20% | Inconclusive |
| LU solve · reused factor | 256 × 256, 64 RHS · f64 | +3.99% | -9.27% to +10.99% | Inconclusive |
| Minimum-norm least squares | 32 × 64, rank 32, 4 RHS · f64 | -15.25% | -30.43% to +12.91% | Inconclusive |
| Minimum-norm least squares | 64 × 32, rank 16, 4 RHS · f64 | +6.19% | -12.31% to +39.25% | Inconclusive |
| Pivoted QR | 96 × 32 · f64 | -1.45% | -5.11% to +16.63% | Inconclusive |
| Pivoted QR | 256 × 64 · f64 | -1.61% | -7.55% to +6.82% | Inconclusive |
| Thin QR | 96 × 32 · f64 | -4.15% | -10.97% to +12.17% | Inconclusive |
| Thin QR | 256 × 64 · f64 | +0.78% | -13.64% to +9.18% | Inconclusive |
| Thin QR | 512 × 128 · f64 | -2.26% | -11.36% to +2.86% | Inconclusive |
| Thin QR | 1024 × 256 · f64 | -2.32% | -6.52% to +3.40% | Inconclusive |
| Automatic CSR construction | 512 × 512 · clone + scan + compress · f64 | +0.04% | -6.30% to +7.84% | Inconclusive |
| Sparse matrix × vector | 2048 × 2048 · five diagonals · f64 | +17.00% | -4.02% to +57.60% | Inconclusive |
| Sparse × dense matrix | 512 × 512 · 32 RHS · five diagonals · f32 | +7.66% | -34.97% to +61.18% | Inconclusive |
| Sparse × dense matrix | 512 × 512 · 32 RHS · five diagonals · f64 | -1.11% | -19.56% to +55.01% | Inconclusive |
| Sparse × sparse matrix | 256 × 256 · five diagonals each · f64 | -3.31% | -13.41% to +4.12% | Inconclusive |
| Model backward | prepared graph → fresh gradients · f64 | -0.90% | -6.18% to +7.16% | Inconclusive |
| Model inference | batched normalized/sliced MLP · f64 | -1.04% | -34.76% to +65.99% | Inconclusive |
| Model recording + forward | batched normalized/sliced MLP · f64 | -33.40% | -35.05% to +57.70% | Inconclusive |
| Parameter update | transactional SGD, fixed gradients · f64 | +0.13% | -35.85% to +27.81% | Inconclusive |
| Record + backward | sum(A · W), 32 × 16 · 16 × 8 · f64 | -2.16% | -36.58% to +48.66% | Inconclusive |
| Shared-variable backward | sum(X * X), 64 × 32 · prepared graph · f64 | +4.83% | -3.39% to +53.45% | Inconclusive |
| Matmul · 2 workers · reused output | 128 × 128 · f32 | -2.90% | -20.22% to +65.06% | Inconclusive |
| Matmul · 2 workers · reused output | 64 × 64 · f64 | -9.04% | -34.64% to +2.96% | Inconclusive |
| Matmul · 2 workers · reused output | 128 × 128 · f64 | +3.64% | -20.69% to +71.46% | Inconclusive |
| Matmul · 2 workers · reused output | 256 × 256 · f64 | -0.65% | -13.86% to +12.46% | Inconclusive |
| Coalesced tensor contraction | 16 × 32 × 8 · 32 × 8 × 16 · f64 | -4.60% | -33.99% to +7.62% | Inconclusive |
| Row softmax | 256 × 64 · f64 | -13.46% | -20.00% to +13.73% | Inconclusive |
| Create ones | 64 × 64 · f32 | +4.31% | -2.04% to +12.47% | Inconclusive |
| Create zeros | 64 × 64 · f32 | -2.91% | -12.12% to +18.21% | Inconclusive |
