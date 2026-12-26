# Changelog

## 0.14.1

- Identify the Kiyoshima Open License profile alongside `MIT OR Apache-2.0`
  on GitHub and crates.io. Correct the Vulkan package name in its notice and
  passport. The license terms are unchanged.
- Recover rank-deficient Jacobi SVD when a residual stalls in the subnormal
  range. Preserve independent tiny columns. Use AVX on suitable x86-64 hosts.
- Retry conjugate-gradient steps at a safe scale if the original curvature
  or step overflows. Verify convergence with the original matrix.
- Reuse shifted logits and exponentials for interior-axis softmax, and
  preserve logical error coordinates for dense and strided inputs.
- Return a checked error if the build has no Vulkan backend available.
- Refresh the four package guides, compare CPU workloads with six external
  libraries and move historical renderings to release storage.

## 0.14.0

- Add thin SVD and symmetric eigendecomposition, sparse conjugate
  gradients and allocation-free CSR matrix-vector output reuse.
- Add an optional kernix-vulkan backend and facade feature for f32 matmul
  with device-owned buffers, validation and explicit transfer boundaries.
- Preserve naturally aligned initialized buffers when returning Vec storage.
- Reuse packed QR storage when forming Q. Vectorize dense and sparse finite
  checks and multiple-RHS substitution, gather permuted RHS rows directly,
  specialize small AVX2/FMA tiles and improve contiguous contractions.
- Split large modules and enforce dependency boundaries in CI.
- Update the comparison harness and verify the solver and pretrained examples.

## 0.13.1

- Fix MSE underflow when individually divided subnormal squared differences all
  rounded to zero; preserve existing shape, finite-input and overflow errors.
- Avoid the temporary difference tensor for contiguous MSE inputs.
- Advance sparse-product row streams with one heap repair instead of pop/push;
  retain increasing contraction order, bounded scratch and fill-in limits.
- Separate contiguous finite validation from vectorizable nonzero counting.
- Reject NaN/infinite benchmark errors instead of allowing `f64::max` to hide
  them; validate gradient lengths and matrix output geometry in affected probes.
- Freeze all three public APIs at 0.13.0, with a fixed patch-compatibility CI gate.
  No public signatures, features or MSRV changes.

## 0.13.0

- Add automatic finite-real rank-two `Matrix` Dense/CSR selection by payload size,
  with explicit storage controls and unchanged existing Tensor contracts.
- Add validated generic CSR/COO construction, ordered duplicate accumulation,
  borrowed CSC transpose views, SpMV, mixed dense/sparse multiplication and
  sparse products with bounded row-heap scratch and an optional output-entry cap.
- Preserve dtype, fallible allocation and no_std + alloc. Document conversion costs,
  finite arithmetic, fill-in and unsupported sparse differentiation/factorization.
- Benchmark five-diagonal products and construction against dense Kernix, faer,
  SciPy CSR and NumPy on identical exact dyadic fixtures, recording index widths
  and initialized payload bytes separately from timing.


## 0.12.0

- Preserve existing public signatures and add owned Cholesky rank-one updates and
  downdates, with checked finite arithmetic and unchanged inputs on failure.
- Reorder multiple-RHS substitution in reusable LU/Cholesky/QR solves to reuse
  contiguous rows, preserving increasing-k scalar accumulation. Small RHS retain
  the existing scalar path; no extra solve scratch or hidden dtype conversion.
- Use compact-WY QR for sufficiently large tall/square matrices, cached triangular
  panels and tiled layout conversion. Reuse the eventual Q output as product
  scratch; retain individual reflectors when native kernels decline or overflow.
- Accelerate eligible positive-stride x86-64/std panels and Windows matrix views
  through existing serial GEMM capabilities. Preserve ordered, negative-stride and portable paths.
- Add comparative prepared-factor solve, rank-modification, transposed-view and
  larger QR fixtures. Missing historical APIs stay unavailable, never substituted.

## 0.11.1

- Use bounded AVX2/FMA kernels without packing for small dense f32/f64
  products on x86-64 with std. Dispatch covers rows 4–32, contraction 4–64,
  and columns up to 16 in multiples of 16 (f32) or 8 (f64). Other shapes,
  targets, signed-stride views and ordered execution retain existing paths.
- Reused-output native hooks need no heap scratch in this bounded path;
  ordinary matmul still allocates output. Native fused arithmetic can change
  last bits. No public API or default 128×128 engine changes.
- Add independent boundary, ownership, allocation and numerical-error checks;
  compare both dtypes of broadcast batched multiplication against exact 0.11.0.

## 0.11.0

- Block Cholesky for native-capable matrices of order at least 192, with borrowed
  panels, bounded workspace and ordered range retries; preserve validation and pivots.
- Add fixed NEON GEMM table dispatch on AArch64/std; independent of experimental AMX.
- Add optional explicit single-thread AccelerateExecutor for macOS 15+ rank-two
  C-order f32/f64 matrices, with SDK ABI declarations and saved/restored thread policy.
- Present paired process evidence separately from peer API observations. Add readable
  summaries, family filters, semantic tables, responsive charts and paginated PDF.
- Compare independent matrix operands and Cholesky512 alongside existing workloads.

## 0.10.0

- Reduce deficient/wide minimum-norm solves with structured RZ and implicit right
  reflectors, retaining the existing rank policy and delayed RHS scaling.
- Coalesce adjacent C-order contraction axes without transposes, added scalar
  bounds, reordered scalar accumulation or additional element copies.
- Reuse private contiguous gradient accumulation buffers while preserving fresh
  backward results and failure isolation.
- Keep eligible explicit parallel x86 dense tasks above the native engine row
  threshold; preserve small/skinny/ordered/portable scheduling.
- Add shared-gradient, coalesced contraction and explicitly labelled two-worker
  reusable-output evidence, with per-workload affinity metadata.

## 0.9.0

- Add column-pivoted Householder QR with explicit permutation and relative diagonal
  rank policy, preserving reconstruction independently of numerical-rank selection.
- Solve rank-deficient and underdetermined least-squares systems with minimum norm
  through an additional scaled right QR, without normal equations or dtype changes.
  A separate basic solve sets free coefficients to zero and avoids that extra work.
- Fix loss of Q orthogonality when a subnormal physical norm cannot retain
  relative precision, for both ordinary and pivoted Householder QR.
- Preserve existing unpivoted Qr/least_squares shape/rank behavior and pure Rust/no_std boundaries.
  Add analytic null-space, SVD oracle, scale/range, resource and downstream regressions.

## 0.8.0

- Add one-norm condition/reciprocal-condition diagnostics and working-precision LU
  refinement with explicit backward error, iteration budget and stopping reason.
  No implicit precision conversion or promise of convergence.
- Reuse Cholesky input storage, improve memory traversal/accumulation, and pack QR
  directly without an intermediate C-order copy. Preserve finite/SPD checks;
  large-factor rounding can differ. Return empty QR factors without huge loops.
- Synchronize guide/capability versions, classify new numerical exports and expose
  standard root dual-license files for repository license discovery.
- Add API/advisory/ASan/fuzz assurance, ARM runtime CI, hardware evidence jobs,
  randomized process comparison, p99 and nominal GEMM throughput in readable reports.

## 0.7.3

- Extend the measured large-dense x86-64/std native engine to f32 using serial
  gemm-f32, preserving small/skinny/strided/portable and ordered paths. No dtype
  promotion or output-layout change; packing can retain thread-local scratch.
- Add f32 GEMM comparisons at 64/128/256 with a wider scalar oracle and boundary,
  rectangular, batched and reusable-output regression checks.

## 0.7.2

- Faster native dense f64 GEMM on x86-64/std: serial gemm-f64 for dimensions
  at least 64, existing engine for small/skinny/strided/portable work. No dtype or
  output-layout change. Packing may retain thread-local scratch until thread exit.
- Readable CPU evidence: side-by-side library table, colored workload panels,
  searchable standalone HTML, expandable distributions/resources and optional
  previous-version latency deltas. Raw samples and source provenance are retained.
- Added 64/256 GEMM comparisons and boundary/rectangular/batched/reused-output tests.


## 0.7.1

- Fuse nonempty C-order layer normalization and its VJP into per-group loops,
  with one output buffer and stack statistics instead of full-size temporaries.
- Preserve the Welford recurrence, scaled standard deviation, checked range/error
  policy and general indexed fallback; no new public API or runtime dependency.
- Compare dense/indexed paths for exact tested f32/f64 results, tail ranks, constants,
  extreme ranges, nonfinite data and empty cases; retain independent VJP oracles.

## 0.7.0

- Record vector/broadcast-batched matmul, signed-axis sum/mean, signed-step axis slicing and layer norm VJPs.
  Linear recording now supports vectors and arbitrary leading batch/sequence axes.
- Reuse promoted/reshaped/transposed views in matmul VJPs; contract shared right-hand
  weights over flattened rows and skip derivatives of constant operands.
- Dispatch contiguous vector/batched floating matmul per matrix to checked native
  kernels. Rank-two/batched output allocation now returns resource errors rather
  than panicking on impossible zero-contraction output capacities.
- Share layer-norm Welford mean/variance, avoid variance+epsilon overflow, and reject
  nonfinite/unrepresentable statistics instead of spurious zero/NaN outputs. This
  tightens numerical validation; it does not promise arbitrary-range statistics.
- Add f64 finite differences, independent Candle graphs, empty/strided/shared-DAG
  cases, normalized batched training and actual no_std training consumers.
- Add separate inference, graph recording/forward, backward and fixed-gradient SGD
  evidence; no general performance ranking or higher-order gradient claim.

## 0.6.0

- Add `Tensor::zeros`/`ones` without Clone, Default or arithmetic bounds, sharing
  core scalar identities through the existing Zero/One reexports. No runtime dependency added.
- Preserve array-valued tensor/matrix literals and add ten executable workflow scenarios,
  including external no_std + alloc consumers; document API design trade-offs.
- Add a versioned capability matrix and source-checked numerical/VJP inventory,
  explicitly documenting rank-two recording and unsupported normalization gradients.
- Add a standalone benchmark harness with clean revision/registry provenance,
  separate individual-call and batch distributions, fresh-process first-use samples,
  allocation probes outside timing and process peak RSS.
- Compare equivalent CPU work with faer and Candle as well as ndarray/nalgebra/NumPy;
  preserve explicit accuracy budgets and optimized-BLAS configuration metadata.
- Existing arithmetic, literal semantics and runtime dependencies are preserved;
  no new VJP, hidden layout conversion or accelerator backend is claimed.

## 0.5.0

- Add fallible `tensor!`, `matrix!`, `full!` and `shape!` literals and a focused
  `prelude` for concise numerical code, including no_std + alloc applications.
- Add C-order `Tensor::from_values`, `Tensor::from_rows` and `Tensor::full`;
  existing Vec allocations are adopted without copying elements. Matrix literals
  reject ragged rows at compile time and accept elements without Clone or Copy.
- Reduce Householder QR work when materializing Q and use independent dot-product
  lanes plus a single-product reflector update with extreme-range fallbacks.
  Last-bit rounding may change; reconstruction/orthogonality/least-squares bounds
  and nonfinite rejection remain checked.
- Add independent QR oracle/property tests and comparative tensor-construction
  benchmarks; simplify the getting-started examples without changing backend traits.

## 0.4.0

- Add general dense algebra: reusable pivoted LU/Cholesky/Householder QR,
  square and least-squares solves, inverse, determinant/slogdet and residuals.
- Accelerate f32/f64 rank-two GEMM, including signed strides, through checked
  matrixmultiply kernels; retain explicit ordered reference arithmetic.
- Add pairwise/ordered/compensated sum policies, cached softmax exponentials,
  std/libm math selection, bounded tiled GEMM convolution and hoisted RGB coordinates.
- Add explicit reverse-mode tapes, broadcast VJPs, shared parameters and detach.
- Add trainable dense/convolution layers, seeded Xavier, SGD, Adam/AdamW and clipping.
- Add checked versioned named weight/optimizer checkpoints with exact resume tests.
- Add generic synthetic training and temporal-state examples, detailed user/numerics
  guides, retained nalgebra/ndarray/NumPy comparisons and exact source snapshots.
- Native kernels can round differently from ordered scalar arithmetic; choose the
  documented reference APIs when accumulation order matters. Decompositions are
  inference APIs; SVD, sparse/complex algebra and GPU execution remain future work.

## 0.3.0

- Add NCHW grouped/dilated convolution and explicit input/weight gradients.
- Add average/max pooling and VJPs, affine transforms, layer norm and stable losses.
- Add borrowed/cropped RGB frames and fused bilinear resize/normalization.
- Fix optional config paths on Windows by distinguishing directories from absent files.
- Add Full HD preprocessing and convolution comparison reports.

## 0.2.0

- Add explicit Device transfers, MatmulDevice capability and private CPU executors.
- Implement strict optional kernix.toml loading with defaults, no ambient global state.
- Improve contiguous matmul locality and rowwise softmax while preserving scalar order.
- Add allocation-reusing matmul_into and serial/parallel conformance tests.
- Retain comparative reports against ndarray/NumPy for both allocation policies.

## 0.1.1

- QA: fix representable temperature-scaled softmax differences lost through
  intermediate subtraction overflow; define the SiLU negative-infinity limit.
- Complete shape removal, const scalar, Vec conversion, Display and validated serde.
- Export portable operations from the facade; collapse the unused traits boundary.
- Document public APIs and add executable examples, strict documentation checks,
  operating-system CI and target compilation checks.
- Install Kiyoshima Open MIT OR Apache-2.0 metadata in all publishable packages.
- Add reproducible, versioned ndarray/NumPy comparisons with raw data and PDF reports.
