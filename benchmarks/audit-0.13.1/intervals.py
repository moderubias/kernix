"""Use the project's process-pair bootstrap. Run with PYTHONPATH=.."""

import csv
from pathlib import Path
import sys

from compare import paired_interval
from summarize import load


def main():
    data = load("final-samples.jsonl.gz")
    report = csv.writer(sys.stdout, delimiter="\t", lineterminator="\n")
    report.writerow(["workload", "median_paired_ratio", "ci95_low", "ci95_high"])
    for seed, name in enumerate(Path("workloads.txt").read_text().splitlines(), 1301):
        ids = sorted(i for i, n, mode, v in data if n == name and mode == "time" and v == "old")
        pairs = [
            (data[i, name, "time", "final"]["per_call"]["p50_ns"],
             data[i, name, "time", "old"]["per_call"]["p50_ns"])
            for i in ids
        ]
        interval = paired_interval(pairs, seed=seed)
        report.writerow([name, *(round(interval[k], 5) for k in ("median_ratio", "ci95_low", "ci95_high"))])


if __name__ == "__main__":
    main()
