#!/usr/bin/env python3
"""Supplement the 51 CPU cases with the new 0.14 solvers and output reuse.

Run with a clean evidence.py result directory and both Rust solver_peers builds.
The Rust program and Python workers validate their fixture before recording calls.
"""
import argparse
import hashlib
import json
import math
import os
from pathlib import Path
import random
import subprocess
import sys
import time

ROUNDS = 5
N_CALLS = 51


def check_error(delta):
    import numpy as np
    if not np.isfinite(delta).all():
        raise ValueError("nonfinite solver result")
    value = float(np.abs(delta).max())
    if value >= 1e-10:
        raise ValueError(f"absolute error {value} exceeds budget")
    return value


def record(name, library, call, error):
    for _ in range(5):
        call()
    samples = []
    for _ in range(N_CALLS):
        start = time.perf_counter_ns()
        call()
        samples.append(time.perf_counter_ns() - start)
    print(json.dumps(dict(workload=name, library=library, max_error=error,
                          result=dict(samples_ns=samples)), allow_nan=False))


def dense(library, m, n):
    import numpy as np
    if library == "numpy":
        algebra = np.linalg
    else:
        import scipy.linalg as algebra

    i, j = np.indices((m, n))
    a = (i + j + i * j * 3) % 23 / 23.0 + 3.0 * (i == j)
    identity = np.eye(n)
    svd = lambda: algebra.svd(a, full_matrices=False)
    u, s, vt = svd()
    error = max(check_error((u * s) @ vt - a), check_error(u.T @ u - identity),
                check_error(vt @ vt.T - identity))
    record(f"svd_{m}x{n}_f64", library, svd, error)
    if m == n:
        eigh = lambda: algebra.eigh(a)
        values, v = eigh()
        error = max(check_error((v * values) @ v.T - a), check_error(v.T @ v - identity))
        record(f"symmetric_eigen_{n}_f64", library, eigh, error)


def scipy_cg():
    import numpy as np
    import scipy.sparse as sparse
    from scipy.sparse.linalg import cg
    n = 2048
    matrix = sparse.diags([-1., 4., -1.], [-1, 0, 1], shape=(n, n), format="csr")
    x = (np.arange(n) % 31) / 31.
    b = 4 * x - np.r_[0., x[:-1]] - np.r_[x[1:], 0.]
    solve = lambda: cg(matrix, b, rtol=1e-12, atol=0., maxiter=128)
    result, info = solve()
    residual = np.linalg.norm(matrix @ result - b) / np.linalg.norm(b)
    if info != 0 or not math.isfinite(residual) or residual > 1e-12:
        raise ValueError("SciPy CG did not converge to the requested tolerance")
    record("cg_2048_f64", "scipy", solve, check_error(result - x))


def reuse():
    """Match the two-worker fixtures from harness/src/reuse.rs."""
    import numpy as np
    for n, dtype in [(64, "f64"), (128, "f32"), (128, "f64"), (256, "f64")]:
        values = np.arange(n*n).reshape(n, n)
        scalar = np.float32 if dtype == "f32" else np.float64
        a = (values % 23 / 16. - 0.5).astype(scalar)
        b = (values % 13 / 8. - 0.5).astype(scalar)
        output = np.empty_like(a)
        call = lambda: np.matmul(a, b, out=output)
        expected = np.einsum("ik,kj->ij", a, b, optimize=False, dtype=np.float64)
        error = check_error(call() - expected)
        if error:
            raise ValueError("dyadic fixture should be exact")
        record(f"parallel_matmul_into_{n}_{dtype}", "numpy", call, error)


def worker(name):
    if name == "reuse":
        return reuse()
    for m, n in [(24, 24), (96, 32), (64, 64)]:
        dense(name, m, n)
    if name == "scipy":
        scipy_cg()


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def run(args):
    raw = args.run / "raw.json"
    meta = json.loads(raw.read_text())["metadata"]
    cpu = meta["environment"]["affinity_cpu"]
    parallel = meta["explicit_execution"]["parallel_matmul_into_128_f32"]["affinity_cpus"]
    original = os.sched_getaffinity(0) if hasattr(os, "sched_getaffinity") else None
    if not original or cpu not in original or not set(parallel) <= original or len(parallel) != 2:
        raise ValueError("expected the original Linux CPU affinity and two-worker pair")
    if "openblas" not in str(meta["numpy_configuration"]).lower():
        raise ValueError("the NumPy reuse comparison expects OpenBLAS")
    rng = random.Random(141)
    report = dict(revision=meta["revision"], raw_sha256=sha(raw), rounds=ROUNDS,
                  cpu=cpu, parallel=parallel, workers=[], results={},
                  driver_sha256=sha(Path(__file__)), binary_sha256={
                      "time": sha(args.time), "resources": sha(args.resources)})
    try:
        for i in range(ROUNDS):
            order = ["rust", "numpy", "scipy", "reuse"]
            rng.shuffle(order)
            if i == 0:
                order.append("resources")
            for name in order:
                two = name == "reuse"
                os.sched_setaffinity(0, set(parallel) if two else {cpu})
                env = dict(os.environ, OPENBLAS_NUM_THREADS="2" if two else "1",
                           OMP_NUM_THREADS="1", MKL_NUM_THREADS="1", RAYON_NUM_THREADS="1")
                cmd = ([str(args.time.resolve())] if name == "rust" else
                       [str(args.resources.resolve())] if name == "resources" else
                       [sys.executable, __file__, "--worker", name])
                output = subprocess.check_output(cmd, env=env, text=True)
                report["workers"].append([i, name])
                for line in output.splitlines():
                    row = json.loads(line)
                    key = row["workload"] + "/" + row["library"]
                    rec = report["results"].setdefault(key, dict(samples_ns=[], max_errors=[]))
                    if not math.isfinite(row["max_error"]) or row["max_error"] >= 1e-10:
                        raise ValueError(f"invalid solver error: {key}")
                    rec["max_errors"].append(row["max_error"])
                    if name == "resources":
                        rec["rust_allocator"] = row["result"]
                    else:
                        samples = row["result"]["samples_ns"]
                        if len(samples) != N_CALLS or not all(isinstance(v, int) and v > 0 for v in samples):
                            raise ValueError(f"bad timing sample: {key}")
                        rec["samples_ns"].append(samples)
    finally:
        os.sched_setaffinity(0, original)
    if len(report["results"]) != 33 or any(len(r["samples_ns"]) != ROUNDS for r in report["results"].values()):
        raise ValueError("incomplete solver or output-reuse grid")
    with (args.run / "supplement.json").open("x", encoding="utf-8") as file:
        json.dump(report, file, allow_nan=False, separators=(",", ":"))


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--run", type=Path)
    cli.add_argument("--time", type=Path)
    cli.add_argument("--resources", type=Path)
    cli.add_argument("--worker", choices=["numpy", "scipy", "reuse"], help=argparse.SUPPRESS)
    options = cli.parse_args()
    if options.worker:
        worker(options.worker)
    elif not all((options.run, options.time, options.resources)):
        cli.error("--run, --time, and --resources are required")
    else:
        run(options)
