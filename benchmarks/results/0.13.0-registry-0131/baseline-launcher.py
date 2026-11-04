"""Measure all Kernix workloads; peer versions are already measured by the candidate run.

Run from the clean measured repository with its benchmark Python environment.
Only the process schedule changes; fixtures, validation, binaries and timing do not.
"""
import sys

sys.path.insert(0, "benchmarks")
import evidence

evidence.CASES = {workload: ["kernix"] for workload in evidence.CASES}
sys.argv = [
    "benchmarks/evidence.py", "0.13.0-registry-0131",
    "--registry-baseline", "0.13.0", "--require-openblas",
]
evidence.main()
