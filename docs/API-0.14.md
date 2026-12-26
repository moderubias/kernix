# Kernix 0.14 guide

Use the facade in an existing project with Rust 1.86 or later.

```toml
[dependencies]
kernix = "0.14.1"
```

For no_std + alloc set default-features = false. To opt in to hardware
matrix multiplication add features = ["vulkan"]. The default graph has no
wgpu dependency. kernix-core and kernix-ops remain independently usable.

## Choose a solver

| Problem | First choice | Cost to plan for |
|---|---|---|
| Several right-hand sides, same matrix | Factor once with Lu or Cholesky, pass [n,r] to solve | Output plus factor storage |
| Tall full-column-rank least squares | Qr | Thin Q and R plus packing and optional panel workspace |
| Rank-deficient or underdetermined least squares | PivotedQr | Permutation, orthogonal factors and solve scratch |
| Singular vectors or principal directions | Svd | Thin factors. Cyclic sweeps are intended for small and medium matrices |
| Real symmetric eigenproblem | SymmetricEigen | Eigenvector buffer and O(n) scratch on the tridiagonal path |
| Sparse symmetric positive-definite system | CsrMatrix::solve_cg | Solution and three scratch vectors, no dense expansion |
| Repeated CSR products | CsrMatrix::matvec_into | Reusable caller-owned vector |
| Repeated GPU products | Vulkan::matmul_into | Reusable device output, synchronous submission |

## Spectral decompositions

```rust
use kernix::prelude::*;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a = matrix![2.0f64, 1.0; 1.0, 2.0]?;
    let eig = SymmetricEigen::factor(&a)?;
    assert_eq!(eig.values().storage_slice(), &[1.0, 3.0]);
    let svd = Svd::factor(&a)?;
    assert!((svd.singular_values().storage_slice()[0] - 3.0).abs() < 1e-12);
    let u = svd.u();
    assert_eq!(u.shape().dims(), &[2, 2]);
    Ok(())
}
```

The decomposition is A = U diag(s) Vᵀ. With r = min(m,n), U is [m,r] in
F order, s is length r in descending order and vt() is [r,n] in C order.
The eigenvectors are columns in F order, with ascending eigenvalues.
Use get or tensor views for logical indexing. storage_slice exposes physical
order. Vector signs and the choice of basis for repeated values can differ
between implementations. Compare reconstruction and orthogonality instead
of comparing the signs of individual entries.

The symmetric solver uses Householder tridiagonalization and shifted QL,
with Jacobi rotations for tiny or extreme-range inputs. SVD uses one-sided
Jacobi sweeps with a scaled fallback for extreme column norms. Both solvers
report nonconvergence at the iteration limit. Inputs and outputs must be finite. These are CPU operations and have
no recorded derivative. The existing PivotedQr method remains the preferred
minimum-norm solve when singular vectors are unnecessary.

## Sparse systems

```rust
use kernix::prelude::*;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a = CsrMatrix::from_triplets([2, 2], vec![
        (0, 0, 4.0f64), (0, 1, 1.0), (1, 0, 1.0), (1, 1, 3.0)
    ])?;
    let fit = a.solve_cg(&[1.0, 2.0], 1e-12, 16)?;
    if !fit.converged() {
        return Err("CG reached the iteration limit".into());
    }
    let mut check = [0.0; 2];
    a.matvec_into(fit.solution().storage_slice(), &mut check)?;
    assert!((check[0] - 1.0).abs() < 1e-11);
    Ok(())
}
```

CG requires an SPD matrix with both triangles stored. Exact symmetry,
a positive diagonal and encountered curvatures are checked. These checks do
not prove positive definiteness. A limit returns the last iterate with its
actual residual. Only a verified residual at or below tolerance sets
converged(). Arithmetic breakdown is an error. For badly conditioned systems
also check sensitivity to perturbations.

## GPU

Read the [Vulkan example and memory model](../crates/kernix-vulkan/README.md).
The feature is opt-in. The CPU matmul function keeps its original semantics.
Measure upload and readback separately from chains of resident matrix products.

The [coverage table](AUTOGRAD-COVERAGE.md) lists CPU gradient support.
See [API compatibility](API-STABILITY.md) for the module rules.
