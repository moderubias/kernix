# Kernix 0.13.1 · performance brief

12th Gen Intel(R) Core(TM) i3-1215U / Linux

**Per-call median, microseconds per operation. Lower is faster. All recorded digits retained.**

51 workloads · 175 observations

Baseline: 0.13.0-registry-0131. Sequential run changes are descriptive; paired process evidence is shown separately.

[Interactive HTML (open locally)](report.html) · [Vector PDF](latency.pdf) · [Raw measurements](raw.json)

[![Performance brief preview](latency.png)](latency.pdf)

## Charts by workload

**Shorter bars mean less time.** Blue is Kernix; grey is a comparison implementation; teal is an explicitly selected Kernix backend. Entries are sorted by the recorded median, with a separate zero-based scale per chart. These point observations do not establish a statistical ranking.

Expand a group to see every chart here on GitHub. Click a chart to enlarge it. The exact table below keeps every source digit.

<details>
<summary>Sparse matrices & memory · 5 workloads</summary>

**Sparse matrix × vector · 2048 × 2048 · five diagonals · f64**

![Sparse matrix × vector · 2048 × 2048 · five diagonals · f64. Shorter bars mean less time.](charts/sparse_matvec_2048_f64.png)

Kernix: **42.917 µs**. Kernix took ≈ 165.8% more time than faer in this run.

**Sparse × dense matrix · 512 × 512 · 32 RHS · five diagonals · f64**

![Sparse × dense matrix · 512 × 512 · 32 RHS · five diagonals · f64. Shorter bars mean less time.](charts/sparse_matmul_512x32_f64.png)

Kernix: **79.952 µs**. Kernix took ≈ 27.8% less time than SciPy · CSR in this run.

**Sparse × dense matrix · 512 × 512 · 32 RHS · five diagonals · f32**

![Sparse × dense matrix · 512 × 512 · 32 RHS · five diagonals · f32. Shorter bars mean less time.](charts/sparse_matmul_512x32_f32.png)

Kernix: **48.852 µs**. Kernix took ≈ 10.9% more time than SciPy · CSR in this run.

**Sparse × sparse matrix · 256 × 256 · five diagonals each · f64**

![Sparse × sparse matrix · 256 × 256 · five diagonals each · f64. Shorter bars mean less time.](charts/sparse_product_256_f64.png)

Kernix: **203.18 µs**. Kernix took ≈ 57.9% more time than SciPy · CSR in this run.

**Automatic CSR construction · 512 × 512 · clone + scan + compress · f64**

![Automatic CSR construction · 512 × 512 · clone + scan + compress · f64. Shorter bars mean less time.](charts/sparse_auto_512_f64.png)

Kernix: **1838.051 µs**. Construction trade-off: CSR compression versus dense copying; outputs use different storage. Compare payload as well as time.

</details>

<details>
<summary>Matrix multiplication · 13 workloads</summary>

**Matrix multiplication · transposed view · 128 × 128 · 128 × 128 · f64**

![Matrix multiplication · transposed view · 128 × 128 · 128 × 128 · f64. Shorter bars mean less time.](charts/matmul_transposed_128_f64.png)

Kernix: **405.545 µs**. Kernix took ≈ 11.5% more time than NumPy in this run.

**Matrix multiplication · transposed view · 128 × 128 · 128 × 128 · f32**

![Matrix multiplication · transposed view · 128 × 128 · 128 × 128 · f32. Shorter bars mean less time.](charts/matmul_transposed_128_f32.png)

Kernix: **174.673 µs**. Kernix took ≈ 34.3% more time than NumPy in this run.

**Independent matrix operands · 128 × 128 · 128 × 128 · f64**

![Independent matrix operands · 128 × 128 · 128 × 128 · f64. Shorter bars mean less time.](charts/matmul_ab_128_f64.png)

Kernix: **245.141 µs**. Kernix took ≈ 6.2% less time than NumPy in this run.

**Independent matrix operands · 128 × 128 · 128 × 128 · f32**

![Independent matrix operands · 128 × 128 · 128 × 128 · f32. Shorter bars mean less time.](charts/matmul_ab_128_f32.png)

Kernix: **130.896 µs**. Kernix took ≈ 4.0% less time than NumPy in this run.

**Matrix multiplication · 32 × 32 · 32 × 32 · f64**

![Matrix multiplication · 32 × 32 · 32 × 32 · f64. Shorter bars mean less time.](charts/matmul_32_f64.png)

Kernix: **5.628 µs**. Kernix took ≈ 11.8% more time than ndarray in this run.

**Matrix multiplication · 64 × 64 · 64 × 64 · f64**

![Matrix multiplication · 64 × 64 · 64 × 64 · f64. Shorter bars mean less time.](charts/matmul_64_f64.png)

Kernix: **36.021 µs**. Kernix took ≈ 4.2% less time than nalgebra in this run.

**Matrix multiplication · 128 × 128 · 128 × 128 · f64**

![Matrix multiplication · 128 × 128 · 128 × 128 · f64. Shorter bars mean less time.](charts/matmul_128_f64.png)

Kernix: **245.411 µs**. Kernix took &lt; 0.1% more time than Candle in this run.

**Matrix multiplication · 256 × 256 · 256 × 256 · f64**

![Matrix multiplication · 256 × 256 · 256 × 256 · f64. Shorter bars mean less time.](charts/matmul_256_f64.png)

Kernix: **1991.7810000000002 µs**. Kernix took ≈ 4.2% more time than Candle in this run.

**Matrix multiplication · 64 × 64 · 64 × 64 · f32**

![Matrix multiplication · 64 × 64 · 64 × 64 · f32. Shorter bars mean less time.](charts/matmul_64_f32.png)

Kernix: **16.167999999999998 µs**. Kernix took ≈ 0.7% less time than Candle in this run.

**Matrix multiplication · 128 × 128 · 128 × 128 · f32**

![Matrix multiplication · 128 × 128 · 128 × 128 · f32. Shorter bars mean less time.](charts/matmul_128_f32.png)

Kernix: **132.092 µs**. Kernix took ≈ 6.2% more time than Candle in this run.

**Matrix multiplication · 256 × 256 · 256 × 256 · f32**

![Matrix multiplication · 256 × 256 · 256 × 256 · f32. Shorter bars mean less time.](charts/matmul_256_f32.png)

Kernix: **946.343 µs**. Kernix took ≈ 0.7% more time than Candle in this run.

**Batched multiplication · 4 × 16 × 32 · 1 × 32 × 16 · f64**

![Batched multiplication · 4 × 16 × 32 · 1 × 32 × 16 · f64. Shorter bars mean less time.](charts/matmul_batched_4x16x32x16_f64.png)

Kernix: **5.915 µs**. Kernix took ≈ 13.8% less time than Candle in this run.

**Batched multiplication · 4 × 16 × 32 · 1 × 32 × 16 · f32**

![Batched multiplication · 4 × 16 × 32 · 1 × 32 × 16 · f32. Shorter bars mean less time.](charts/matmul_batched_4x16x32x16_f32.png)

Kernix: **3.402 µs**. Kernix took ≈ 31.0% less time than Candle in this run.

</details>

<details>
<summary>Explicit parallel execution · 4 workloads</summary>

**Matmul · 2 workers · reused output · 64 × 64 · 64 × 64 · f64**

![Matmul · 2 workers · reused output · 64 × 64 · 64 × 64 · f64. Shorter bars mean less time.](charts/parallel_matmul_into_64_f64.png)

Kernix: **36.371 µs**. No external comparison with Kernix was measured for this workload.

**Matmul · 2 workers · reused output · 128 × 128 · 128 × 128 · f64**

![Matmul · 2 workers · reused output · 128 × 128 · 128 × 128 · f64. Shorter bars mean less time.](charts/parallel_matmul_into_128_f64.png)

Kernix: **275.75 µs**. No external comparison with Kernix was measured for this workload.

**Matmul · 2 workers · reused output · 256 × 256 · 256 × 256 · f64**

![Matmul · 2 workers · reused output · 256 × 256 · 256 × 256 · f64. Shorter bars mean less time.](charts/parallel_matmul_into_256_f64.png)

Kernix: **1050.758 µs**. No external comparison with Kernix was measured for this workload.

**Matmul · 2 workers · reused output · 128 × 128 · 128 × 128 · f32**

![Matmul · 2 workers · reused output · 128 × 128 · 128 × 128 · f32. Shorter bars mean less time.](charts/parallel_matmul_into_128_f32.png)

Kernix: **80.583 µs**. No external comparison with Kernix was measured for this workload.

</details>

<details>
<summary>Decompositions & solvers · 19 workloads</summary>

**Cholesky solve · reused factor · 128 × 128, 1 RHS · f64**

![Cholesky solve · reused factor · 128 × 128, 1 RHS · f64. Shorter bars mean less time.](charts/solve_cholesky_128x1_f64.png)

Kernix: **33.65 µs**. Kernix took ≈ 154.1% more time than faer in this run.

**Cholesky solve · reused factor · 256 × 256, 64 RHS · f64**

![Cholesky solve · reused factor · 256 × 256, 64 RHS · f64. Shorter bars mean less time.](charts/solve_cholesky_256x64_f64.png)

Kernix: **3562.79 µs**. Kernix took ≈ 380.0% more time than faer in this run.

**Cholesky solve · reused factor · 512 × 512, 128 RHS · f64**

![Cholesky solve · reused factor · 512 × 512, 128 RHS · f64. Shorter bars mean less time.](charts/solve_cholesky_512x128_f64.png)

Kernix: **30237.721 µs**. Kernix took ≈ 451.5% more time than faer in this run.

**LU solve · reused factor · 256 × 256, 64 RHS · f64**

![LU solve · reused factor · 256 × 256, 64 RHS · f64. Shorter bars mean less time.](charts/solve_lu_256x64_f64.png)

Kernix: **3859.115 µs**. Kernix took ≈ 349.4% more time than faer in this run.

**Cholesky rank-one update · 256 × 256 · f64**

![Cholesky rank-one update · 256 × 256 · f64. Shorter bars mean less time.](charts/cholesky_rank_update_256_f64.png)

Kernix: **415.77 µs**. Kernix took ≈ 411.4% more time than nalgebra in this run.

**Cholesky rank-one downdate · 256 × 256 · f64**

![Cholesky rank-one downdate · 256 × 256 · f64. Shorter bars mean less time.](charts/cholesky_rank_downdate_256_f64.png)

Kernix: **415.254 µs**. Kernix took ≈ 388.4% more time than nalgebra in this run.

**Cholesky rank-one update · 512 × 512 · f64**

![Cholesky rank-one update · 512 × 512 · f64. Shorter bars mean less time.](charts/cholesky_rank_update_512_f64.png)

Kernix: **2664.442 µs**. Kernix took ≈ 351.7% more time than nalgebra in this run.

**Thin QR · 512 × 128 · f64**

![Thin QR · 512 × 128 · f64. Shorter bars mean less time.](charts/qr_512x128_f64.png)

Kernix: **9038.424 µs**. Kernix took ≈ 24.0% more time than faer in this run.

**Thin QR · 1024 × 256 · f64**

![Thin QR · 1024 × 256 · f64. Shorter bars mean less time.](charts/qr_1024x256_f64.png)

Kernix: **54008.766 µs**. Kernix took ≈ 22.3% more time than faer in this run.

**Cholesky factorization · 512 × 512 · f64**

![Cholesky factorization · 512 × 512 · f64. Shorter bars mean less time.](charts/cholesky_factor_512_f64.png)

Kernix: **10709.092 µs**. Kernix took ≈ 113.5% more time than faer in this run.

**Column-pivoted QR · 96 × 32 · f64**

![Column-pivoted QR · 96 × 32 · f64. Shorter bars mean less time.](charts/pivoted_qr_96x32_f64.png)

Kernix: **187.958 µs**. Kernix took ≈ 26.8% less time than faer in this run.

**Column-pivoted QR · 256 × 64 · f64**

![Column-pivoted QR · 256 × 64 · f64. Shorter bars mean less time.](charts/pivoted_qr_256x64_f64.png)

Kernix: **1915.732 µs**. Kernix took ≈ 20.6% more time than faer in this run.

**Minimum-norm least squares · 64 × 32, rank 16, 4 RHS · f64**

![Minimum-norm least squares · 64 × 32, rank 16, 4 RHS · f64. Shorter bars mean less time.](charts/min_norm_64x32_rank16_f64.png)

Kernix: **154.258 µs**. Kernix took ≈ 28.8% less time than NumPy in this run.

**Minimum-norm least squares · 32 × 64, rank 32, 4 RHS · f64**

![Minimum-norm least squares · 32 × 64, rank 32, 4 RHS · f64. Shorter bars mean less time.](charts/min_norm_32x64_rank32_f64.png)

Kernix: **199.379 µs**. Kernix took ≈ 54.1% less time than NumPy in this run.

**Thin QR · 96 × 32 · f64**

![Thin QR · 96 × 32 · f64. Shorter bars mean less time.](charts/qr_96x32_f64.png)

Kernix: **163.899 µs**. Kernix took ≈ 21.6% more time than nalgebra in this run.

**Thin QR · 256 × 64 · f64**

![Thin QR · 256 × 64 · f64. Shorter bars mean less time.](charts/qr_256x64_f64.png)

Kernix: **1769.657 µs**. Kernix took ≈ 51.2% more time than NumPy in this run.

**Cholesky factorization · 64 × 64 · f64**

![Cholesky factorization · 64 × 64 · f64. Shorter bars mean less time.](charts/cholesky_factor_64_f64.png)

Kernix: **71.876 µs**. Kernix took ≈ 151.6% more time than faer in this run.

**Cholesky factorization · 128 × 128 · f64**

![Cholesky factorization · 128 × 128 · f64. Shorter bars mean less time.](charts/cholesky_factor_128_f64.png)

Kernix: **411.358 µs**. Kernix took ≈ 210.2% more time than faer in this run.

**Cholesky factorization · 256 × 256 · f64**

![Cholesky factorization · 256 × 256 · f64. Shorter bars mean less time.](charts/cholesky_factor_256_f64.png)

Kernix: **1813.698 µs**. Kernix took ≈ 151.1% more time than faer in this run.

</details>

<details>
<summary>Training & autodiff · 6 workloads</summary>

**Shared-variable backward · sum(X * X), 64 × 32; prepared graph · f64**

![Shared-variable backward · sum(X * X), 64 × 32; prepared graph · f64. Shorter bars mean less time.](charts/training_shared_backward_64x32_f64.png)

Kernix: **22.241 µs**. Kernix took ≈ 71.6% more time than Candle in this run.

**Record + backward · sum(A · W), 32 × 16 · 16 × 8 · f64**

![Record + backward · sum(A · W), 32 × 16 · 16 × 8 · f64. Shorter bars mean less time.](charts/matmul_sum_backward_32x16x8_f64.png)

Kernix: **8.225 µs**. Kernix took ≈ 41.6% less time than Candle in this run.

**Model inference · batched normalized/sliced MLP · f64**

![Model inference · batched normalized/sliced MLP · f64. Shorter bars mean less time.](charts/training_forward_2x4x8x4_f64.png)

Kernix: **7.374 µs**. Kernix took ≈ 36.6% less time than Candle in this run.

**Model recording + forward · batched normalized/sliced MLP · f64**

![Model recording + forward · batched normalized/sliced MLP · f64. Shorter bars mean less time.](charts/training_record_2x4x8x4_f64.png)

Kernix: **8.746 µs**. Kernix took ≈ 49.8% less time than Candle in this run.

**Model backward · prepared graph → fresh gradients · f64**

![Model backward · prepared graph → fresh gradients · f64. Shorter bars mean less time.](charts/training_backward_2x4x8x4_f64.png)

Kernix: **10.654 µs**. Kernix took ≈ 77.9% less time than Candle in this run.

**Parameter update · transactional SGD, fixed gradients · f64**

![Parameter update · transactional SGD, fixed gradients · f64. Shorter bars mean less time.](charts/training_sgd_2x4x8x4_f64.png)

Kernix: **1.833 µs**. No external comparison with Kernix was measured for this workload.

</details>

<details>
<summary>Tensor contractions · 1 workloads</summary>

**Coalesced tensor contraction · 16 × 32 × 8 · 32 × 8 × 16 · f64**

![Coalesced tensor contraction · 16 × 32 × 8 · 32 × 8 × 16 · f64. Shorter bars mean less time.](charts/tensordot_16x32x8_32x8x16_f64.png)

Kernix: **121.475 µs**. Kernix took ≈ 368.1% more time than NumPy in this run.

</details>

<details>
<summary>Statistics & activations · 1 workloads</summary>

**Row softmax · 256 × 64 · f64**

![Row softmax · 256 × 64 · f64. Shorter bars mean less time.](charts/softmax_256x64_f64.png)

Kernix: **286.445 µs**. Kernix took ≈ 24.1% more time than ndarray in this run.

</details>

<details>
<summary>Tensor construction · 2 workloads</summary>

**Create zeros · 64 × 64 · f32**

![Create zeros · 64 × 64 · f32. Shorter bars mean less time.](charts/create_zeros_64x64_f32.png)

Kernix: **0.554 µs**. Kernix took ≈ 68.4% more time than ndarray in this run.

**Create ones · 64 × 64 · f32**

![Create ones · 64 × 64 · f32. Shorter bars mean less time.](charts/create_ones_64x64_f32.png)

Kernix: **0.672 µs**. Kernix took ≈ 31.0% more time than ndarray in this run.

</details>

## Exact latency table

All values below are microseconds per operation. **Lower is faster.** Missing entries were not measured.

| Workload | Kernix | ndarray | nalgebra | faer | Candle | NumPy | Kernix refactor | Kernix · explicit dense | SciPy · CSR | Sequential run change |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Sparse matrix × vector · 2048 × 2048 · five diagonals · f64 | 42.917 | — | — | **16.144999999999998** | — | 1448.848 | — | 8272.25 | 22.581 | -0.1% |
| Sparse × dense matrix · 512 × 512 · 32 RHS · five diagonals · f64 | **79.952** | — | — | 133.616 | — | 1316.111 | — | 1519.995 | 110.715 | -12.4% |
| Sparse × dense matrix · 512 × 512 · 32 RHS · five diagonals · f32 | 48.852 | — | — | 129.054 | — | 600.312 | — | 718.902 | **44.06** | -6.5% |
| Sparse × sparse matrix · 256 × 256 · five diagonals each · f64 | 203.18 | — | — | — | — | 2079.855 | — | 1965.324 | **128.681** | -27.8% |
| Automatic CSR construction · 512 × 512 · clone + scan + compress · f64 | 1838.051 | — | — | — | — | 363.902 | — | **321.664** | 3009.922 | -0.8% |
| Matrix multiplication · transposed view · 128 × 128 · 128 × 128 · f64 | 405.545 | — | — | — | — | **363.776** | — | — | — | -25.4% |
| Matrix multiplication · transposed view · 128 × 128 · 128 × 128 · f32 | 174.673 | — | — | — | — | **130.08** | — | — | — | -2.6% |
| Independent matrix operands · 128 × 128 · 128 × 128 · f64 | **245.141** | — | — | — | — | 261.301 | — | — | — | -0.4% |
| Independent matrix operands · 128 × 128 · 128 × 128 · f32 | **130.896** | — | — | — | — | 136.381 | — | — | — | +6.1% |
| Matrix multiplication · 32 × 32 · 32 × 32 · f64 | 5.628 | **5.036** | 5.086 | 5.482 | 5.111 | 8.44 | — | — | — | -4.0% |
| Matrix multiplication · 64 × 64 · 64 × 64 · f64 | **36.021** | 37.775 | 37.609 | 40.321 | 40.354 | 39.564 | — | — | — | +9.9% |
| Matrix multiplication · 128 × 128 · 128 × 128 · f64 | 245.411 | 404.032 | 398.393 | 258.55300000000003 | **245.40800000000003** | 272.335 | — | — | — | -0.2% |
| Matrix multiplication · 256 × 256 · 256 × 256 · f64 | 1991.7810000000002 | 2320.649 | 2263.267 | 2267.023 | **1911.799** | 2034.241 | — | — | — | +5.5% |
| Matrix multiplication · 64 × 64 · 64 × 64 · f32 | **16.167999999999998** | 20.79 | 20.277 | 21.269 | 16.276000000000002 | 29.846 | — | — | — | +0.4% |
| Matrix multiplication · 128 × 128 · 128 × 128 · f32 | 132.092 | 175.619 | 175.845 | 134.185 | **124.322** | 130.381 | — | — | — | +7.2% |
| Matrix multiplication · 256 × 256 · 256 × 256 · f32 | 946.343 | 1418.169 | 1414.312 | 1147.309 | **940.09** | 973.491 | — | — | — | +0.1% |
| Batched multiplication · 4 × 16 × 32 · 1 × 32 × 16 · f64 | **5.915** | — | — | — | 6.86 | 9.965 | — | — | — | +7.2% |
| Batched multiplication · 4 × 16 × 32 · 1 × 32 × 16 · f32 | **3.402** | — | — | — | 4.931 | 7.353 | — | — | — | +9.5% |
| Matmul · 2 workers · reused output · 64 × 64 · 64 × 64 · f64 | 36.371 | — | — | — | — | — | — | — | — | -0.4% |
| Matmul · 2 workers · reused output · 128 × 128 · 128 × 128 · f64 | 275.75 | — | — | — | — | — | — | — | — | +0.2% |
| Matmul · 2 workers · reused output · 256 × 256 · 256 × 256 · f64 | 1050.758 | — | — | — | — | — | — | — | — | +0.3% |
| Matmul · 2 workers · reused output · 128 × 128 · 128 × 128 · f32 | 80.583 | — | — | — | — | — | — | — | — | -19.1% |
| Cholesky solve · reused factor · 128 × 128, 1 RHS · f64 | 33.65 | — | 13.286 | **13.244** | — | — | — | — | — | +1.0% |
| Cholesky solve · reused factor · 256 × 256, 64 RHS · f64 | 3562.79 | — | 2809.874 | **742.219** | — | — | — | — | — | -6.3% |
| Cholesky solve · reused factor · 512 × 512, 128 RHS · f64 | 30237.721 | — | 28399.201 | **5482.626** | — | — | — | — | — | -2.4% |
| LU solve · reused factor · 256 × 256, 64 RHS · f64 | 3859.115 | — | 2783.974 | **858.708** | — | — | — | — | — | +8.2% |
| Cholesky rank-one update · 256 × 256 · f64 | 415.77 | — | **81.304** | — | — | — | 1783.908 | — | — | -0.6% |
| Cholesky rank-one downdate · 256 × 256 · f64 | 415.254 | — | **85.019** | — | — | — | 1804.888 | — | — | -2.6% |
| Cholesky rank-one update · 512 × 512 · f64 | 2664.442 | — | **589.897** | — | — | — | 10801.198 | — | — | +0.2% |
| Thin QR · 512 × 128 · f64 | 9038.424 | — | 10331.242 | **7291.566** | — | 8088.339 | — | — | — | -1.2% |
| Thin QR · 1024 × 256 · f64 | 54008.766 | — | 98090.436 | **44148.263** | — | 46728.255 | — | — | — | -0.1% |
| Cholesky factorization · 512 × 512 · f64 | 10709.092 | — | 21820.759 | **5015.424** | — | 13794.246 | — | — | — | -1.0% |
| Column-pivoted QR · 96 × 32 · f64 | **187.958** | — | 271.422 | 256.68700000000003 | — | — | — | — | — | -2.4% |
| Column-pivoted QR · 256 × 64 · f64 | 1915.732 | — | 2968.633 | **1588.275** | — | — | — | — | — | +6.0% |
| Minimum-norm least squares · 64 × 32, rank 16, 4 RHS · f64 | **154.258** | — | 249.183 | — | — | 216.571 | — | — | — | -0.7% |
| Minimum-norm least squares · 32 × 64, rank 32, 4 RHS · f64 | **199.379** | — | 454.868 | — | — | 434.573 | — | — | — | +4.9% |
| Thin QR · 96 × 32 · f64 | 163.899 | — | **134.77** | 236.627 | — | 149.607 | — | — | — | +3.6% |
| Thin QR · 256 × 64 · f64 | 1769.657 | — | 1260.06 | 1486.101 | — | **1170.422** | — | — | — | +8.3% |
| Cholesky factorization · 64 × 64 · f64 | 71.876 | — | 47.29 | **28.566** | — | 36.867 | — | — | — | -0.6% |
| Cholesky factorization · 128 × 128 · f64 | 411.358 | — | 306.575 | **132.6** | — | 247.929 | — | — | — | -0.9% |
| Cholesky factorization · 256 × 256 · f64 | 1813.698 | — | 2389.715 | **722.241** | — | 1913.123 | — | — | — | +1.1% |
| Shared-variable backward · sum(X * X), 64 × 32; prepared graph · f64 | 22.241 | — | — | — | **12.961** | — | — | — | — | -0.3% |
| Record + backward · sum(A · W), 32 × 16 · 16 × 8 · f64 | **8.225** | — | — | — | 14.077 | — | — | — | — | +2.1% |
| Model inference · batched normalized/sliced MLP · f64 | **7.374** | — | — | — | 11.632 | — | — | — | — | +2.1% |
| Model recording + forward · batched normalized/sliced MLP · f64 | **8.746** | — | — | — | 17.428 | — | — | — | — | -2.5% |
| Model backward · prepared graph → fresh gradients · f64 | **10.654** | — | — | — | 48.207 | — | — | — | — | -2.0% |
| Parameter update · transactional SGD, fixed gradients · f64 | 1.833 | — | — | — | — | — | — | — | — | +7.8% |
| Coalesced tensor contraction · 16 × 32 × 8 · 32 × 8 × 16 · f64 | 121.475 | — | — | — | — | **25.951** | — | — | — | -0.9% |
| Row softmax · 256 × 64 · f64 | 286.445 | **230.777** | — | — | 268.743 | 340.886 | — | — | — | -0.0% |
| Create zeros · 64 × 64 · f32 | 0.554 | **0.329** | — | 0.539 | 0.563 | 1.283 | — | — | — | +7.4% |
| Create ones · 64 × 64 · f32 | 0.672 | **0.513** | — | 0.672 | 0.794 | 4.471 | — | — | — | +0.0% |

## Matrix memory

Initialized input payload bytes, including sparse indices/offsets. Excludes capacity, object metadata, allocator overhead and construction peak. Same five-diagonal values; SciPy index width is measured rather than assumed.

| Workload | Implementation | Stored entries | Payload bytes | Dense bytes | Index bytes |
|---|---|---:|---:|---:|---:|
| Sparse matrix × vector · 2048 × 2048 · five diagonals · f64 | faer | 10240 | 180232 | 33554432 | 8 |
| Sparse matrix × vector · 2048 × 2048 · five diagonals · f64 | SciPy · CSR | 10240 | 131076 | 33554432 | 4 |
| Sparse matrix × vector · 2048 × 2048 · five diagonals · f64 | NumPy | 10240 | 33554432 | 33554432 | 0 |
| Sparse matrix × vector · 2048 × 2048 · five diagonals · f64 | Kernix · explicit dense | 10240 | 33554432 | 33554432 | 0 |
| Sparse matrix × vector · 2048 × 2048 · five diagonals · f64 | Kernix | 10240 | 180232 | 33554432 | 8 |
| Sparse × dense matrix · 512 × 512 · 32 RHS · five diagonals · f64 | SciPy · CSR | 2560 | 32772 | 2097152 | 4 |
| Sparse × dense matrix · 512 × 512 · 32 RHS · five diagonals · f64 | Kernix · explicit dense | 2560 | 2097152 | 2097152 | 0 |
| Sparse × dense matrix · 512 × 512 · 32 RHS · five diagonals · f64 | NumPy | 2560 | 2097152 | 2097152 | 0 |
| Sparse × dense matrix · 512 × 512 · 32 RHS · five diagonals · f64 | faer | 2560 | 45064 | 2097152 | 8 |
| Sparse × dense matrix · 512 × 512 · 32 RHS · five diagonals · f64 | Kernix | 2560 | 45064 | 2097152 | 8 |
| Sparse × dense matrix · 512 × 512 · 32 RHS · five diagonals · f32 | SciPy · CSR | 2560 | 22532 | 1048576 | 4 |
| Sparse × dense matrix · 512 × 512 · 32 RHS · five diagonals · f32 | Kernix | 2560 | 34824 | 1048576 | 8 |
| Sparse × dense matrix · 512 × 512 · 32 RHS · five diagonals · f32 | Kernix · explicit dense | 2560 | 1048576 | 1048576 | 0 |
| Sparse × dense matrix · 512 × 512 · 32 RHS · five diagonals · f32 | NumPy | 2560 | 1048576 | 1048576 | 0 |
| Sparse × dense matrix · 512 × 512 · 32 RHS · five diagonals · f32 | faer | 2560 | 34824 | 1048576 | 8 |
| Sparse × sparse matrix · 256 × 256 · five diagonals each · f64 | NumPy | 1280 | 524288 | 524288 | 0 |
| Sparse × sparse matrix · 256 × 256 · five diagonals each · f64 | SciPy · CSR | 1280 | 16388 | 524288 | 4 |
| Sparse × sparse matrix · 256 × 256 · five diagonals each · f64 | Kernix · explicit dense | 1280 | 524288 | 524288 | 0 |
| Sparse × sparse matrix · 256 × 256 · five diagonals each · f64 | Kernix | 1280 | 22536 | 524288 | 8 |
| Automatic CSR construction · 512 × 512 · clone + scan + compress · f64 | Kernix | 2560 | 45064 | 2097152 | 8 |
| Automatic CSR construction · 512 × 512 · clone + scan + compress · f64 | SciPy · CSR | 2560 | 32772 | 2097152 | 4 |
| Automatic CSR construction · 512 × 512 · clone + scan + compress · f64 | Kernix · explicit dense | 2560 | 2097152 | 2097152 | 0 |
| Automatic CSR construction · 512 × 512 · clone + scan + compress · f64 | NumPy | 2560 | 2097152 | 2097152 | 0 |

## Version comparison

12 of 51 workloads have paired evidence. Exploratory 95% intervals resample process pairs, not calls. No multiple-comparison adjustment.


### Version changes at a glance

The vertical line marks unchanged time. Left is faster; right is slower. Ranges are exploratory 95% intervals over fresh-process pairs. An interval crossing the line leaves direction unclear.

![Sparse matrices & memory. Current divided by baseline; below 1 is faster.](charts/paired-sparse-1.png)

![Matrix multiplication. Current divided by baseline; below 1 is faster.](charts/paired-matmul-1.png)

![Decompositions & solvers. Current divided by baseline; below 1 is faster.](charts/paired-algebra-1.png)

![Training & autodiff. Current divided by baseline; below 1 is faster.](charts/paired-training-1.png)

| Workload | Current / baseline [95% interval] | Interpretation |
|---|---:|---|
| Sparse matrix × vector · 2048 × 2048 · five diagonals · f64 | 0.9996506590898505× [0.9986968258400819, 1.000978291251281] | Timing direction unclear |
| Sparse × dense matrix · 512 × 512 · 32 RHS · five diagonals · f64 | 0.9892995022158223× [0.972583342488495, 0.9931595443012785] | Observed time reduction |
| Sparse × dense matrix · 512 × 512 · 32 RHS · five diagonals · f32 | 0.9863325740318907× [0.9815997750190832, 0.9879403876015891] | Observed time reduction |
| Sparse × sparse matrix · 256 × 256 · five diagonals each · f64 | 0.7202014549524343× [0.7162130931704858, 0.7276362369734279] | Observed time reduction |
| Automatic CSR construction · 512 × 512 · clone + scan + compress · f64 | 0.9628642152102731× [0.9513221560781324, 0.9716817708600003] | Observed time reduction |
| Matrix multiplication · transposed view · 128 × 128 · 128 × 128 · f64 | — | No paired comparison |
| Matrix multiplication · transposed view · 128 × 128 · 128 × 128 · f32 | — | No paired comparison |
| Independent matrix operands · 128 × 128 · 128 × 128 · f64 | — | No paired comparison |
| Independent matrix operands · 128 × 128 · 128 × 128 · f32 | — | No paired comparison |
| Matrix multiplication · 32 × 32 · 32 × 32 · f64 | — | No paired comparison |
| Matrix multiplication · 64 × 64 · 64 × 64 · f64 | — | No paired comparison |
| Matrix multiplication · 128 × 128 · 128 × 128 · f64 | 1.000802323071472× [0.9972991661582266, 1.0124494659866436] | Timing direction unclear |
| Matrix multiplication · 256 × 256 · 256 × 256 · f64 | — | No paired comparison |
| Matrix multiplication · 64 × 64 · 64 × 64 · f32 | — | No paired comparison |
| Matrix multiplication · 128 × 128 · 128 × 128 · f32 | 1.0091711101912948× [1.0040028407256762, 1.0121513102282333] | Observed time increase |
| Matrix multiplication · 256 × 256 · 256 × 256 · f32 | — | No paired comparison |
| Batched multiplication · 4 × 16 × 32 · 1 × 32 × 16 · f64 | — | No paired comparison |
| Batched multiplication · 4 × 16 × 32 · 1 × 32 × 16 · f32 | — | No paired comparison |
| Matmul · 2 workers · reused output · 64 × 64 · 64 × 64 · f64 | — | No paired comparison |
| Matmul · 2 workers · reused output · 128 × 128 · 128 × 128 · f64 | — | No paired comparison |
| Matmul · 2 workers · reused output · 256 × 256 · 256 × 256 · f64 | — | No paired comparison |
| Matmul · 2 workers · reused output · 128 × 128 · 128 × 128 · f32 | — | No paired comparison |
| Cholesky solve · reused factor · 128 × 128, 1 RHS · f64 | — | No paired comparison |
| Cholesky solve · reused factor · 256 × 256, 64 RHS · f64 | — | No paired comparison |
| Cholesky solve · reused factor · 512 × 512, 128 RHS · f64 | — | No paired comparison |
| LU solve · reused factor · 256 × 256, 64 RHS · f64 | — | No paired comparison |
| Cholesky rank-one update · 256 × 256 · f64 | — | No paired comparison |
| Cholesky rank-one downdate · 256 × 256 · f64 | — | No paired comparison |
| Cholesky rank-one update · 512 × 512 · f64 | — | No paired comparison |
| Thin QR · 512 × 128 · f64 | — | No paired comparison |
| Thin QR · 1024 × 256 · f64 | — | No paired comparison |
| Cholesky factorization · 512 × 512 · f64 | — | No paired comparison |
| Column-pivoted QR · 96 × 32 · f64 | — | No paired comparison |
| Column-pivoted QR · 256 × 64 · f64 | — | No paired comparison |
| Minimum-norm least squares · 64 × 32, rank 16, 4 RHS · f64 | — | No paired comparison |
| Minimum-norm least squares · 32 × 64, rank 32, 4 RHS · f64 | — | No paired comparison |
| Thin QR · 96 × 32 · f64 | — | No paired comparison |
| Thin QR · 256 × 64 · f64 | 1.0216483920764343× [1.013002374838017, 1.0258565099423078] | Observed time increase |
| Cholesky factorization · 64 × 64 · f64 | — | No paired comparison |
| Cholesky factorization · 128 × 128 · f64 | 1.0041015198894625× [0.9973000370392031, 1.0093837644506551] | Timing direction unclear |
| Cholesky factorization · 256 × 256 · f64 | — | No paired comparison |
| Shared-variable backward · sum(X * X), 64 × 32; prepared graph · f64 | — | No paired comparison |
| Record + backward · sum(A · W), 32 × 16 · 16 × 8 · f64 | — | No paired comparison |
| Model inference · batched normalized/sliced MLP · f64 | 1.023224043715847× [0.994708276797829, 1.04039559827274] | Timing direction unclear |
| Model recording + forward · batched normalized/sliced MLP · f64 | 0.9778151260504202× [0.9558035225905263, 0.9933236897741182] | Observed time reduction |
| Model backward · prepared graph → fresh gradients · f64 | 0.9756816507000737× [0.9560459275206316, 0.992090499402189] | Observed time reduction |
| Parameter update · transactional SGD, fixed gradients · f64 | — | No paired comparison |
| Coalesced tensor contraction · 16 × 32 × 8 · 32 × 8 × 16 · f64 | — | No paired comparison |
| Row softmax · 256 × 64 · f64 | — | No paired comparison |
| Create zeros · 64 × 64 · f32 | — | No paired comparison |
| Create ones · 64 × 64 · f32 | — | No paired comparison |

## Method and provenance

CPU affinity pinned to logical CPU 0. Frequency and background load are uncontrolled.

Minimum-norm rows use pivoted QR plus scaled implicit RZ in Kernix; NumPy native lstsq; nalgebra native SVD/solve. Algorithm costs and rank policies differ. See original method for thresholds. Kernix/nalgebra: prepared base factor, owned modified factor; refactor: same Kernix version, full factorization of preformed modified matrix; base setup and matrix formation excluded Rank two; cyclic five diagonals; exact dyadic values; 1 worker; owned output; prepared operands except auto construction. Kernix Matrix finite checks vs peer IEEE policies; payload excludes capacity, metadata and allocator overhead. CSR indices usize in Kernix/faer and actual recorded SciPy width. SpGEMM heap merge vs SciPy column accumulator; fill-in depends on pattern. Construction: Kernix clones a Vec then validates/scans/compresses; SciPy borrows dense input and allocates CSR output; NumPy/dense Kernix copy only. Construction compares API trade-offs, not identical algorithms. No universal sparse speed or density threshold claim.

Numbers retain source precision; recorded digits do not imply equivalent physical measurement accuracy. Lowest observed medians are bold only when peers were measured. No aggregate winner or universal ranking is inferred.

[Original report and commentary](original-report.txt) · [Raw measurements](raw.json)

Measured source `0f3177867672a2601e9826fd63c7545426e06bc0`. Run `0.13.1-final`. Rendering does not change measurements.
