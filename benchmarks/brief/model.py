"""One checked dataset for the GitHub table, offline report, CSV and printout."""

import gzip
import hashlib
import json
import math
import re
from pathlib import Path
import tomllib

import evidence
import presentation
import report

LIBRARIES = {
    "kernix": "Kernix", "faer": "faer", "nalgebra": "nalgebra", "ndarray": "ndarray",
    "candle": "Candle", "numpy": "NumPy", "scipy": "SciPy",
    "kernix-dense": "Kernix dense", "refactor": "Kernix refactor",
}
PEERS = tuple(list(LIBRARIES)[1:7])
FAMILIES = {
    "matmul": "Matrix products", "algebra": "Factorizations & solves",
    "spectral": "Spectral methods", "sparse": "Sparse matrices",
    "training": "Training & autodiff", "parallel": "Parallel products",
    "contraction": "Tensor contractions", "statistics": "Activations", "construction": "Creation",
}
EXTRAS = {
    "svd_24x24_f64": ("Thin SVD", "24 × 24"),
    "svd_64x64_f64": ("Thin SVD", "64 × 64"),
    "svd_96x32_f64": ("Thin SVD", "96 × 32"),
    "symmetric_eigen_24_f64": ("Symmetric eigen", "24 × 24"),
    "symmetric_eigen_64_f64": ("Symmetric eigen", "64 × 64"),
    "cg_2048_f64": ("Conjugate gradients", "2048 × 2048 · tridiagonal"),
    "csr_matvec_into_2048_f64": ("CSR × vector · reuse", "2048 × 2048 · tridiagonal"),
}
FEATURED = (
    "matmul_128_f64", "svd_24x24_f64",
    "qr_256x64_f64", "matmul_batched_4x16x32x16_f32",
)


def digest(content):
    return hashlib.sha256(content).hexdigest()


def read(source, name):
    path = Path(source) / name
    return path.read_bytes() if path.exists() else gzip.decompress(Path(str(path) + ".gz").read_bytes())


def finite(obj):
    if isinstance(obj, dict):
        for value in obj.values():
            finite(value)
    elif isinstance(obj, list):
        for value in obj:
            finite(value)
    elif isinstance(obj, float) and not math.isfinite(obj):
        raise ValueError("nonfinite evidence")


def latency(samples):
    if not samples or not all(isinstance(x, (int, float)) and math.isfinite(x) and x > 0 for x in samples):
        raise ValueError("missing or invalid per-call sample")
    ordered = sorted(samples)
    return [ordered[math.ceil(q * len(ordered)) - 1] for q in (0.50, 0.95)]


def measurement(row, supplemental):
    finite(row)
    if supplemental:
        rounds = row["samples_ns"]
        if len(rounds) != 5 or any(len(x) != 51 for x in rounds):
            raise ValueError("expected five groups of 51 samples")
        samples = [v for group in rounds for v in group]
        p50, p95 = latency(samples)
        allocator = row.get("rust_allocator")
        errors = row["max_errors"]
        if len(errors) != 5 + int(allocator is not None) or any(x < 0 or x >= 1e-10 for x in errors):
            raise ValueError("bad solver validation record")
    else:
        call = row["timing"]["per_call"]
        samples = call["samples_ns"]
        p50, p95 = call["p50_ns"], call["p95_ns"]
        if len(samples) != 256 or latency(samples) != [p50, p95]:
            raise ValueError("invalid main-suite distribution")
        if not row["timing"].get("accuracy"):
            raise ValueError("missing numerical validation")
        allocator = row["resources"]["rust_allocator"]
    allocs = allocator["allocation_calls"] if allocator else None
    peak = allocator["peak_live_requested_bytes"] if allocator else None
    if allocator and (min(allocs, peak) < 0 or allocator["live_requested_byte_delta_after_drop"] != 0):
        raise ValueError("inconsistent allocator counters")
    return dict(p50=p50, p95=p95, peak=peak, allocs=allocs, samples=len(samples))


def description(name):
    if name in EXTRAS:
        label, size = EXTRAS[name]
        family = "spectral" if name.startswith(("svd_", "symmetric_")) else "sparse"
        contract = ("Full thin factors and vectors · owned outputs · nalgebra input clone timed"
                    if family == "spectral" else
                    "SPD system · zero initial guess · relative tolerance 1e−12 · 128 steps maximum"
                    if name.startswith("cg_") else
                    "CSR and vector prepared · output reused · 1 worker")
    else:
        label, size, _ = report.label(name)
        if not size:
            raise ValueError(f"unlabelled workload {name}")
        label = label.replace("Matrix multiplication", "Matmul").replace("Column-pivoted", "Pivoted")
        size = size.replace("; ", " · ")
        if name.startswith(("matmul_", "parallel_")) and " · " in size:
            x, y = size.split(" · ", 1)
            if x == y:
                size = x
        family = presentation.family(name)
        contract = presentation.contract(name)
    return dict(id=name, title=label, size=size, dtype=name.split("_")[-1],
                group=FAMILIES[family], contract=contract)


def grid():
    entries = {name: set(libs) for name, libs in evidence.CASES.items()}
    for name in entries:
        if name.startswith("parallel_"):
            entries[name].add("numpy")
    for name in EXTRAS:
        if name.startswith("cg_"):
            entries[name] = {"kernix", "scipy"}
        elif name.startswith("csr_"):
            entries[name] = {"kernix", "faer"}
        else:
            entries[name] = {"kernix", "nalgebra", "faer", "numpy", "scipy"}
    return entries


def paired_rows(pairs, meta):
    if pairs is None:
        return {}
    finite(pairs)
    if not any(pkg["name"] == "kernix" and pkg["version"] == "0.14.0"
               for pkg in pairs["baseline"]["library_packages"]):
        raise ValueError("unexpected baseline version")
    if len(pairs["blocks"]) != 9:
        raise ValueError("missing paired process block")
    if any(pairs["current"][key] != meta[key] for key in ("run_id", "revision", "binary_sha256")):
        raise ValueError("paired results refer to another binary")
    if set(pairs["results"]) != set(evidence.CASES) or pairs["rounds"] != 9:
        raise ValueError("unexpected baseline workload coverage")
    result = {}
    for w, row in pairs["results"].items():
        ratio, lo, hi = (row[k] for k in ("median_ratio", "ci95_low", "ci95_high"))
        if not 0 < lo <= ratio <= hi or len(row["pairs_ns"]) != 9:
            raise ValueError("invalid paired interval")
        actual = [[b["measurements"][w+"/"+key]["per_call"]["p50_ns"]
                   for key in ("current", "baseline")] for b in pairs["blocks"]]
        if actual != row["pairs_ns"] or any(a<=0 or b<=0 for a,b in actual):
            raise ValueError("paired process samples do not match")
        if sorted(a/b for a,b in actual)[4] != ratio:
            raise ValueError("unverified paired median")
        result[w] = dict(ratio=ratio, low=lo, high=hi)
    return result


def dataset(source, pairs=None):
    raw_bytes = read(source, "raw.json")
    raw = json.loads(raw_bytes)
    extra = json.loads(read(source, "supplement.json"))
    meta = raw["metadata"]
    if not re.fullmatch(r"[a-f0-9]{40}", meta["revision"]):
        raise ValueError("invalid Git revision")
    if (meta["dirty_before"] or meta["dirty_after"] or extra["revision"] != meta["revision"]
            or extra["raw_sha256"] != digest(raw_bytes)):
        raise ValueError("unclean or mismatched measured source")
    if (extra["cpu"] != meta["environment"]["affinity_cpu"] or extra["rounds"] != 5
            or any(item["affinity_cpus"] != extra["parallel"]
                   for item in meta["explicit_execution"].values())):
        raise ValueError("inconsistent worker setup")
    versions = {x["name"]: x["version"] for x in tomllib.loads(read(source, "driver.Cargo.lock").decode())["package"]}
    libraries = {lib: versions["candle-core" if lib == "candle" else lib]
                 for lib in ("kernix", "faer", "ndarray", "nalgebra", "candle")}
    libraries.update(numpy=meta["numpy_version"], scipy=meta["scipy_version"])
    if libraries["kernix"] != next(p["version"] for p in meta["library_packages"] if p["name"] == "kernix"):
        raise ValueError("driver and measured library differ")
    if any(not re.fullmatch(r"\d+\.\d+\.\d+", v) for v in libraries.values()):
        raise ValueError("expected numeric package versions")
    base = paired_rows(pairs, meta)
    workloads = {name: dict(description(name), values={}, pair=base.get(name)) for name in grid()}
    for study in [raw, extra]:
        for key, row in study["results"].items():
            name, lib = key.split("/")
            if name not in workloads or lib not in LIBRARIES or lib in workloads[name]["values"]:
                raise ValueError(f"unknown or duplicate observation {key}")
            value = measurement(row, study is extra)
            if (value["allocs"] is None) != (lib in ("numpy", "scipy")):
                raise ValueError(f"missing or spurious allocator data for {key}")
            workloads[name]["values"][lib] = value
    for name, expected in grid().items():
        if workloads[name]["values"].keys() != expected:
            raise ValueError(f"incomplete workload {name}")
    groups = list(FAMILIES.values())
    rows = sorted(workloads.values(), key=lambda w: (groups.index(w["group"]), w["title"],
                  w["dtype"], int(w["size"].split()[0]) if w["size"].split()[0].isdigit() else 0))
    return dict(version=libraries["kernix"], libraries=libraries, names=LIBRARIES,
                cpu=report.cpu_name(meta["environment"]), rust=meta["environment"]["rustc"].split()[1],
                source=meta["revision"], day=meta["timestamp_utc"][:10], rows=rows,
                total=sum(len(r["values"]) for r in rows), peers=list(PEERS))
