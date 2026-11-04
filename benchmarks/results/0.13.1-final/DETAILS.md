# Clean CPU evidence: 0.13.1-final

Measured source `0f3177867672a2601e9826fd63c7545426e06bc0`, tree `4085268d5a6cd168a9b3529868965361320311f9`; dirty before/after: false.
Library source: workspace 0f3177867672a2601e9826fd63c7545426e06bc0. CPU affinity: 0. Dtype explicitly named per workload; row-major inputs.

| Workload / library | Per-call p50 / p95 (us) | Batch-mean p50 / p95 (us) | Rust allocations | Peak additional requested bytes | Process peak RSS (MiB) |
|---|---:|---:|---:|---:|---:|
| cholesky_factor_128_f64/faer | 132.600 / 148.073 | 134.958 / 143.835 | 2 | 132096 | 4.54 |
| cholesky_factor_128_f64/kernix | 411.358 / 509.493 | 411.716 / 414.979 | 1 | 131072 | 4.12 |
| cholesky_factor_128_f64/nalgebra | 306.575 / 348.261 | 308.471 / 338.769 | 1 | 131072 | 3.94 |
| cholesky_factor_128_f64/numpy | 247.929 / 264.685 | 250.411 / 256.467 | unavailable | unavailable | 37.51 |
| cholesky_factor_256_f64/faer | 722.241 / 999.802 | 752.422 / 818.790 | 2 | 526336 | 5.38 |
| cholesky_factor_256_f64/kernix | 1813.698 / 2285.807 | 1806.245 / 1849.884 | 49 | 645120 | 5.68 |
| cholesky_factor_256_f64/nalgebra | 2389.715 / 2647.128 | 2384.293 / 2409.809 | 1 | 524288 | 4.61 |
| cholesky_factor_256_f64/numpy | 1913.123 / 2374.980 | 1908.747 / 1978.194 | unavailable | unavailable | 41.61 |
| cholesky_factor_512_f64/faer | 5015.424 / 6190.941 | 4941.277 / 6291.732 | 2 | 2101248 | 8.54 |
| cholesky_factor_512_f64/kernix | 10709.092 / 12321.054 | 10580.383 / 11537.521 | 161 | 2269184 | 9.95 |
| cholesky_factor_512_f64/nalgebra | 21820.759 / 24450.004 | 21746.548 / 23970.827 | 1 | 2097152 | 7.39 |
| cholesky_factor_512_f64/numpy | 13794.246 / 16119.361 | 14080.269 / 14935.199 | unavailable | unavailable | 53.52 |
| cholesky_factor_64_f64/faer | 28.566 / 37.997 | 29.046 / 32.743 | 2 | 33280 | 4.06 |
| cholesky_factor_64_f64/kernix | 71.876 / 79.087 | 74.648 / 85.835 | 2 | 33280 | 3.95 |
| cholesky_factor_64_f64/nalgebra | 47.290 / 93.164 | 52.798 / 68.890 | 1 | 32768 | 3.54 |
| cholesky_factor_64_f64/numpy | 36.867 / 42.937 | 37.484 / 41.240 | unavailable | unavailable | 36.80 |
| cholesky_rank_downdate_256_f64/kernix | 415.254 / 443.085 | 417.556 / 658.177 | 3 | 526336 | 5.32 |
| cholesky_rank_downdate_256_f64/nalgebra | 85.019 / 123.067 | 87.779 / 109.035 | 2 | 526336 | 5.90 |
| cholesky_rank_downdate_256_f64/refactor | 1804.888 / 1980.037 | 2624.660 / 2725.032 | 49 | 645120 | 6.11 |
| cholesky_rank_update_256_f64/kernix | 415.770 / 454.190 | 419.150 / 445.152 | 3 | 526336 | 5.65 |
| cholesky_rank_update_256_f64/nalgebra | 81.304 / 93.298 | 82.878 / 91.225 | 2 | 526336 | 6.03 |
| cholesky_rank_update_256_f64/refactor | 1783.908 / 1894.339 | 1807.369 / 1867.315 | 49 | 645120 | 6.24 |
| cholesky_rank_update_512_f64/kernix | 2664.442 / 2876.701 | 2702.959 / 3008.853 | 3 | 2101248 | 10.05 |
| cholesky_rank_update_512_f64/nalgebra | 589.897 / 705.912 | 613.709 / 743.991 | 2 | 2101248 | 13.43 |
| cholesky_rank_update_512_f64/refactor | 10801.198 / 12597.175 | 10732.619 / 11310.362 | 161 | 2269184 | 12.20 |
| create_ones_64x64_f32/candle | 0.794 / 1.121 | 0.840 / 0.926 | 7 | 16696 | 4.11 |
| create_ones_64x64_f32/faer | 0.672 / 0.677 | 0.620 / 0.751 | 1 | 16384 | 3.84 |
| create_ones_64x64_f32/kernix | 0.672 / 0.723 | 0.692 / 0.768 | 1 | 16384 | 3.64 |
| create_ones_64x64_f32/ndarray | 0.513 / 0.517 | 0.528 / 0.581 | 1 | 16384 | 3.56 |
| create_ones_64x64_f32/numpy | 4.471 / 6.805 | 4.848 / 5.709 | unavailable | unavailable | 35.84 |
| create_zeros_64x64_f32/candle | 0.563 / 0.593 | 0.571 / 0.590 | 5 | 16648 | 3.95 |
| create_zeros_64x64_f32/faer | 0.539 / 0.568 | 0.684 / 0.754 | 1 | 16384 | 3.82 |
| create_zeros_64x64_f32/kernix | 0.554 / 0.564 | 0.574 / 0.721 | 1 | 16384 | 3.71 |
| create_zeros_64x64_f32/ndarray | 0.329 / 0.334 | 0.342 / 0.355 | 1 | 16384 | 3.62 |
| create_zeros_64x64_f32/numpy | 1.283 / 1.398 | 1.617 / 2.646 | unavailable | unavailable | 35.88 |
| matmul_128_f32/candle | 124.322 / 147.525 | 126.751 / 137.577 | 9 | 65816 | 4.72 |
| matmul_128_f32/faer | 134.185 / 148.073 | 135.875 / 138.471 | 1 | 65536 | 4.14 |
| matmul_128_f32/kernix | 132.092 / 180.590 | 132.764 / 141.419 | 3 | 65544 | 4.49 |
| matmul_128_f32/nalgebra | 175.845 / 198.274 | 177.340 / 243.034 | 2 | 163840 | 3.91 |
| matmul_128_f32/ndarray | 175.619 / 199.087 | 175.962 / 184.879 | 2 | 163840 | 4.08 |
| matmul_128_f32/numpy | 130.381 / 147.625 | 135.359 / 159.623 | unavailable | unavailable | 37.41 |
| matmul_128_f64/candle | 245.408 / 267.221 | 249.822 / 271.719 | 9 | 131352 | 4.99 |
| matmul_128_f64/faer | 258.553 / 280.553 | 260.831 / 313.080 | 1 | 131072 | 4.36 |
| matmul_128_f64/kernix | 245.411 / 268.783 | 247.131 / 249.344 | 3 | 131080 | 4.70 |
| matmul_128_f64/nalgebra | 398.393 / 504.510 | 417.635 / 427.207 | 2 | 327680 | 4.06 |
| matmul_128_f64/ndarray | 404.032 / 469.606 | 419.098 / 500.164 | 2 | 327680 | 4.20 |
| matmul_128_f64/numpy | 272.335 / 288.191 | 281.970 / 328.300 | unavailable | unavailable | 37.92 |
| matmul_256_f32/candle | 940.090 / 1025.715 | 937.235 / 964.686 | 9 | 262424 | 5.32 |
| matmul_256_f32/faer | 1147.309 / 1258.327 | 1148.129 / 1289.577 | 1 | 262144 | 4.78 |
| matmul_256_f32/kernix | 946.343 / 1151.443 | 945.687 / 1007.818 | 3 | 262152 | 5.19 |
| matmul_256_f32/nalgebra | 1414.312 / 1560.279 | 1417.754 / 1580.761 | 2 | 589824 | 4.30 |
| matmul_256_f32/ndarray | 1418.169 / 1545.016 | 1450.724 / 1498.856 | 2 | 589824 | 4.67 |
| matmul_256_f32/numpy | 973.491 / 1043.398 | 980.698 / 1034.436 | unavailable | unavailable | 41.61 |
| matmul_256_f64/candle | 1911.799 / 2782.669 | 1927.334 / 2083.907 | 9 | 524568 | 6.44 |
| matmul_256_f64/faer | 2267.023 / 2503.171 | 2260.488 / 2284.805 | 1 | 524288 | 5.65 |
| matmul_256_f64/kernix | 1991.781 / 2120.100 | 1985.660 / 2055.615 | 3 | 524296 | 5.94 |
| matmul_256_f64/nalgebra | 2263.267 / 2411.131 | 2262.988 / 2337.592 | 2 | 1179648 | 5.35 |
| matmul_256_f64/ndarray | 2320.649 / 2647.742 | 2322.913 / 2952.256 | 2 | 1179648 | 5.88 |
| matmul_256_f64/numpy | 2034.241 / 2200.153 | 2130.905 / 3402.249 | unavailable | unavailable | 42.55 |
| matmul_32_f64/candle | 5.111 / 5.265 | 5.158 / 5.306 | 9 | 8592 | 4.60 |
| matmul_32_f64/faer | 5.482 / 7.187 | 5.245 / 5.540 | 1 | 8192 | 3.84 |
| matmul_32_f64/kernix | 5.628 / 5.762 | 5.734 / 5.785 | 3 | 24576 | 4.00 |
| matmul_32_f64/nalgebra | 5.086 / 11.058 | 5.093 / 6.366 | 2 | 24576 | 3.79 |
| matmul_32_f64/ndarray | 5.036 / 5.149 | 5.061 / 5.221 | 2 | 24576 | 3.77 |
| matmul_32_f64/numpy | 8.440 / 8.739 | 8.828 / 11.854 | unavailable | unavailable | 36.48 |
| matmul_64_f32/candle | 16.276 / 17.141 | 16.765 / 18.970 | 9 | 16664 | 4.47 |
| matmul_64_f32/faer | 21.269 / 28.526 | 18.756 / 26.067 | 1 | 16384 | 3.84 |
| matmul_64_f32/kernix | 16.168 / 17.799 | 17.939 / 26.071 | 3 | 16544 | 4.31 |
| matmul_64_f32/nalgebra | 20.277 / 22.208 | 20.493 / 21.009 | 2 | 49152 | 3.77 |
| matmul_64_f32/ndarray | 20.790 / 24.127 | 21.042 / 22.368 | 2 | 49152 | 3.66 |
| matmul_64_f32/numpy | 29.846 / 98.888 | 21.139 / 24.013 | unavailable | unavailable | 36.57 |
| matmul_64_f64/candle | 40.354 / 166.857 | 36.286 / 54.750 | 9 | 33048 | 4.62 |
| matmul_64_f64/faer | 40.321 / 44.065 | 42.372 / 48.460 | 1 | 32768 | 3.99 |
| matmul_64_f64/kernix | 36.021 / 54.564 | 36.429 / 43.437 | 3 | 32928 | 4.49 |
| matmul_64_f64/nalgebra | 37.609 / 40.591 | 38.216 / 40.572 | 2 | 98304 | 3.85 |
| matmul_64_f64/ndarray | 37.775 / 42.980 | 38.434 / 40.050 | 2 | 98304 | 3.83 |
| matmul_64_f64/numpy | 39.564 / 44.125 | 40.470 / 46.238 | unavailable | unavailable | 36.71 |
| matmul_ab_128_f32/kernix | 130.896 / 142.568 | 132.519 / 150.138 | 3 | 65544 | 4.54 |
| matmul_ab_128_f32/numpy | 136.381 / 174.192 | 138.486 / 140.617 | unavailable | unavailable | 37.40 |
| matmul_ab_128_f64/kernix | 245.141 / 260.117 | 251.176 / 266.605 | 3 | 131080 | 4.86 |
| matmul_ab_128_f64/numpy | 261.301 / 277.785 | 265.756 / 280.046 | unavailable | unavailable | 37.80 |
| matmul_batched_4x16x32x16_f32/candle | 4.931 / 5.182 | 5.200 / 7.978 | 25 | 13216 | 4.74 |
| matmul_batched_4x16x32x16_f32/kernix | 3.402 / 3.520 | 3.469 / 3.501 | 3 | 4104 | 3.96 |
| matmul_batched_4x16x32x16_f32/numpy | 7.353 / 8.600 | 7.597 / 8.174 | unavailable | unavailable | 36.32 |
| matmul_batched_4x16x32x16_f64/candle | 6.860 / 7.295 | 7.005 / 8.707 | 25 | 25504 | 4.71 |
| matmul_batched_4x16x32x16_f64/kernix | 5.915 / 6.099 | 6.203 / 6.788 | 3 | 8200 | 3.85 |
| matmul_batched_4x16x32x16_f64/numpy | 9.965 / 13.186 | 10.282 / 11.338 | unavailable | unavailable | 36.42 |
| matmul_sum_backward_32x16x8_f64/candle | 14.077 / 14.922 | 14.392 / 16.063 | 113 | 27988 | 5.09 |
| matmul_sum_backward_32x16x8_f64/kernix | 8.225 / 8.391 | 8.393 / 15.736 | 15 | 18376 | 4.11 |
| matmul_transposed_128_f32/kernix | 174.673 / 193.377 | 178.720 / 194.883 | 3 | 163840 | 4.52 |
| matmul_transposed_128_f32/numpy | 130.080 / 169.864 | 132.501 / 150.090 | unavailable | unavailable | 37.39 |
| matmul_transposed_128_f64/kernix | 405.545 / 427.391 | 408.614 / 416.323 | 3 | 327680 | 4.57 |
| matmul_transposed_128_f64/numpy | 363.776 / 388.529 | 283.166 / 340.427 | unavailable | unavailable | 37.86 |
| min_norm_32x64_rank32_f64/kernix | 199.379 / 218.116 | 201.449 / 209.788 | 20 | 59136 | 4.18 |
| min_norm_32x64_rank32_f64/nalgebra | 454.868 / 477.491 | 458.053 / 462.293 | 15 | 42232 | 3.73 |
| min_norm_32x64_rank32_f64/numpy | 434.573 / 740.557 | 424.401 / 567.611 | unavailable | unavailable | 37.41 |
| min_norm_64x32_rank16_f64/kernix | 154.258 / 170.779 | 158.276 / 280.294 | 20 | 74752 | 4.39 |
| min_norm_64x32_rank16_f64/nalgebra | 249.183 / 278.595 | 254.102 / 265.973 | 15 | 41976 | 3.83 |
| min_norm_64x32_rank16_f64/numpy | 216.571 / 245.520 | 389.283 / 444.084 | unavailable | unavailable | 37.36 |
| parallel_matmul_into_128_f32/kernix | 80.583 / 92.439 | 82.290 / 89.599 | 2 | 16 | 4.95 |
| parallel_matmul_into_128_f64/kernix | 275.750 / 350.776 | 169.663 / 286.802 | 2 | 16 | 4.95 |
| parallel_matmul_into_256_f64/kernix | 1050.758 / 2199.004 | 1064.249 / 1486.996 | 2 | 16 | 6.65 |
| parallel_matmul_into_64_f64/kernix | 36.371 / 44.451 | 36.342 / 42.634 | 2 | 98304 | 4.38 |
| pivoted_qr_256x64_f64/faer | 1588.275 / 1672.806 | 1596.493 / 1751.135 | 10 | 333312 | 4.75 |
| pivoted_qr_256x64_f64/kernix | 1915.732 / 2224.577 | 1925.629 / 2176.336 | 14 | 559104 | 4.51 |
| pivoted_qr_256x64_f64/nalgebra | 2968.633 / 3295.133 | 2967.488 / 3023.933 | 7 | 296960 | 4.21 |
| pivoted_qr_96x32_f64/faer | 256.687 / 277.414 | 263.082 / 275.279 | 10 | 68352 | 4.41 |
| pivoted_qr_96x32_f64/kernix | 187.958 / 264.283 | 190.737 / 217.760 | 14 | 107520 | 4.30 |
| pivoted_qr_96x32_f64/nalgebra | 271.422 / 328.355 | 274.018 / 283.926 | 7 | 58368 | 3.91 |
| qr_1024x256_f64/faer | 44148.263 / 49962.873 | 44152.906 / 49930.531 | 7 | 5308416 | 11.64 |
| qr_1024x256_f64/kernix | 54008.766 / 60328.411 | 56049.218 / 62637.191 | 82 | 7145480 | 17.43 |
| qr_1024x256_f64/nalgebra | 98090.436 / 106267.230 | 99045.626 / 103766.161 | 4 | 4720640 | 10.07 |
| qr_1024x256_f64/numpy | 46728.255 / 51444.418 | 46620.161 / 49158.855 | unavailable | unavailable | 52.98 |
| qr_256x64_f64/faer | 1486.101 / 1662.862 | 1509.218 / 1709.586 | 7 | 331776 | 4.80 |
| qr_256x64_f64/kernix | 1769.657 / 2087.637 | 1828.577 / 2538.590 | 6 | 426496 | 4.44 |
| qr_256x64_f64/nalgebra | 1260.060 / 1340.205 | 1282.550 / 2689.314 | 4 | 295424 | 4.08 |
| qr_256x64_f64/numpy | 1170.422 / 1574.081 | 1205.450 / 1373.679 | unavailable | unavailable | 38.39 |
| qr_512x128_f64/faer | 7291.566 / 10256.961 | 7268.932 / 7528.989 | 7 | 1343488 | 6.14 |
| qr_512x128_f64/kernix | 9038.424 / 10605.722 | 8925.226 / 10029.867 | 49 | 2294792 | 8.04 |
| qr_512x128_f64/nalgebra | 10331.242 / 12570.984 | 10737.309 / 12985.151 | 4 | 1180672 | 5.32 |
| qr_512x128_f64/numpy | 8088.339 / 8797.681 | 8170.548 / 9311.219 | unavailable | unavailable | 41.49 |
| qr_96x32_f64/faer | 236.627 / 257.508 | 242.193 / 271.824 | 7 | 67584 | 4.51 |
| qr_96x32_f64/kernix | 163.899 / 178.643 | 166.102 / 184.609 | 6 | 82176 | 4.02 |
| qr_96x32_f64/nalgebra | 134.770 / 152.303 | 137.822 / 148.380 | 4 | 57600 | 3.77 |
| qr_96x32_f64/numpy | 149.607 / 248.739 | 148.463 / 176.413 | unavailable | unavailable | 37.52 |
| softmax_256x64_f64/candle | 268.743 / 367.086 | 278.452 / 311.370 | 37 | 265200 | 5.32 |
| softmax_256x64_f64/kernix | 286.445 / 303.260 | 288.527 / 291.750 | 1 | 131072 | 4.12 |
| softmax_256x64_f64/ndarray | 230.777 / 251.527 | 233.650 / 242.887 | 1 | 131072 | 4.06 |
| softmax_256x64_f64/numpy | 340.886 / 384.024 | 344.777 / 410.614 | unavailable | unavailable | 36.36 |
| solve_cholesky_128x1_f64/faer | 13.244 / 16.739 | 13.475 / 13.980 | 1 | 1024 | 4.63 |
| solve_cholesky_128x1_f64/kernix | 33.650 / 34.040 | 35.742 / 39.420 | 1 | 1024 | 3.98 |
| solve_cholesky_128x1_f64/nalgebra | 13.286 / 13.380 | 13.458 / 13.614 | 1 | 1024 | 3.85 |
| solve_cholesky_256x64_f64/faer | 742.219 / 774.847 | 748.291 / 840.634 | 1 | 131072 | 5.98 |
| solve_cholesky_256x64_f64/kernix | 3562.790 / 4340.324 | 3635.377 / 3803.154 | 1 | 131072 | 5.48 |
| solve_cholesky_256x64_f64/nalgebra | 2809.874 / 3231.627 | 2859.647 / 3185.160 | 1 | 131072 | 5.11 |
| solve_cholesky_512x128_f64/faer | 5482.626 / 6165.281 | 5544.133 / 5818.605 | 1 | 524288 | 10.51 |
| solve_cholesky_512x128_f64/kernix | 30237.721 / 33735.471 | 30177.582 / 31276.875 | 1 | 524288 | 9.56 |
| solve_cholesky_512x128_f64/nalgebra | 28399.201 / 32738.485 | 29644.710 / 35421.206 | 1 | 524288 | 9.66 |
| solve_lu_256x64_f64/faer | 858.708 / 929.132 | 863.018 / 1189.821 | 2 | 262144 | 6.57 |
| solve_lu_256x64_f64/kernix | 3859.115 / 4288.535 | 3855.564 / 3906.955 | 2 | 262144 | 5.34 |
| solve_lu_256x64_f64/nalgebra | 2783.974 / 3074.049 | 2784.242 / 2911.358 | 1 | 131072 | 5.18 |
| sparse_auto_512_f64/kernix | 1838.051 / 2557.209 | 1820.940 / 2027.398 | 4 | 2142216 | 9.97 |
| sparse_auto_512_f64/kernix-dense | 321.664 / 379.725 | 366.406 / 567.304 | 1 | 2097152 | 15.81 |
| sparse_auto_512_f64/numpy | 363.902 / 541.604 | 328.282 / 388.606 | unavailable | unavailable | 62.89 |
| sparse_auto_512_f64/scipy | 3009.922 / 4588.733 | 2962.846 / 3198.088 | unavailable | unavailable | 62.76 |
| sparse_matmul_512x32_f32/faer | 129.054 / 145.391 | 131.215 / 132.112 | 1 | 65536 | 5.21 |
| sparse_matmul_512x32_f32/kernix | 48.852 / 54.157 | 54.402 / 93.732 | 1 | 65536 | 4.46 |
| sparse_matmul_512x32_f32/kernix-dense | 718.902 / 864.571 | 727.636 / 829.356 | 3 | 163840 | 6.42 |
| sparse_matmul_512x32_f32/numpy | 600.312 / 755.969 | 618.386 / 665.490 | unavailable | unavailable | 54.09 |
| sparse_matmul_512x32_f32/scipy | 44.060 / 54.893 | 45.161 / 47.064 | unavailable | unavailable | 53.52 |
| sparse_matmul_512x32_f64/faer | 133.616 / 149.138 | 134.499 / 137.337 | 1 | 131072 | 6.50 |
| sparse_matmul_512x32_f64/kernix | 79.952 / 115.134 | 82.121 / 93.506 | 1 | 131072 | 5.45 |
| sparse_matmul_512x32_f64/kernix-dense | 1519.995 / 1784.235 | 1512.490 / 1593.818 | 3 | 327680 | 8.73 |
| sparse_matmul_512x32_f64/numpy | 1316.111 / 1411.654 | 1321.676 / 1367.582 | unavailable | unavailable | 55.53 |
| sparse_matmul_512x32_f64/scipy | 110.715 / 131.740 | 111.171 / 115.258 | unavailable | unavailable | 54.39 |
| sparse_matvec_2048_f64/faer | 16.145 / 22.778 | 16.431 / 19.436 | 1 | 16384 | 12.68 |
| sparse_matvec_2048_f64/kernix | 42.917 / 48.682 | 43.895 / 45.704 | 1 | 16384 | 11.78 |
| sparse_matvec_2048_f64/kernix-dense | 8272.250 / 10613.833 | 8340.177 / 10998.755 | 3 | 155648 | 44.67 |
| sparse_matvec_2048_f64/numpy | 1448.848 / 2274.105 | 1474.746 / 1702.289 | unavailable | unavailable | 60.52 |
| sparse_matvec_2048_f64/scipy | 22.581 / 23.892 | 23.320 / 28.112 | unavailable | unavailable | 60.73 |
| sparse_product_256_f64/kernix | 203.180 / 230.155 | 200.376 / 221.515 | 4 | 67752 | 4.66 |
| sparse_product_256_f64/kernix-dense | 1965.324 / 2947.583 | 1956.237 / 2378.376 | 3 | 524296 | 7.49 |
| sparse_product_256_f64/numpy | 2079.855 / 3456.160 | 2088.324 / 2175.447 | unavailable | unavailable | 55.98 |
| sparse_product_256_f64/scipy | 128.681 / 204.473 | 138.012 / 152.697 | unavailable | unavailable | 54.46 |
| tensordot_16x32x8_32x8x16_f64/kernix | 121.475 / 136.952 | 124.134 / 141.026 | 9 | 2166 | 3.73 |
| tensordot_16x32x8_32x8x16_f64/numpy | 25.951 / 27.474 | 26.657 / 40.056 | unavailable | unavailable | 36.31 |
| training_backward_2x4x8x4_f64/candle | 48.207 / 54.046 | 49.099 / 70.621 | 472 | 8332 | 5.73 |
| training_backward_2x4x8x4_f64/kernix | 10.654 / 10.945 | 10.898 / 11.265 | 23 | 4224 | 4.44 |
| training_forward_2x4x8x4_f64/candle | 11.632 / 14.551 | 11.667 / 12.459 | 126 | 3912 | 5.41 |
| training_forward_2x4x8x4_f64/kernix | 7.374 / 7.610 | 7.567 / 10.289 | 17 | 1032 | 4.42 |
| training_record_2x4x8x4_f64/candle | 17.428 / 19.022 | 17.715 / 30.210 | 149 | 10712 | 5.44 |
| training_record_2x4x8x4_f64/kernix | 8.746 / 9.109 | 9.117 / 14.136 | 20 | 6712 | 4.47 |
| training_sgd_2x4x8x4_f64/kernix | 1.833 / 1.887 | 1.882 / 2.045 | 5 | 688 | 4.56 |
| training_shared_backward_64x32_f64/candle | 12.961 / 13.346 | 13.127 / 13.283 | 58 | 100004 | 4.93 |
| training_shared_backward_64x32_f64/kernix | 22.241 / 24.343 | 22.563 / 22.848 | 8 | 49768 | 4.14 |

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
