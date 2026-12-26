"""Read the paired JSONL stream and emit TSV. Run in the evidence directory."""

import csv
import gzip
import json
import math
from pathlib import Path
from statistics import median
import sys


def finite_number(value):
    if not math.isfinite(value):
        raise ValueError(f"nonfinite measurement: {value}")
    return value


def load(path):
    records = {}
    with gzip.open(path, "rt", encoding="utf-8") as lines:
        for line in lines:
            i, name, mode, version, _, data = json.loads(
                line, parse_float=lambda x: finite_number(float(x)),
                parse_constant=lambda x: finite_number(float(x)),
            )
            key = i, name, mode, version
            if key in records:
                raise ValueError(f"duplicate result {key}")
            records[key] = data
    return records


def main():
    names = Path("workloads.txt").read_text(encoding="utf-8").splitlines()
    records = load("final-samples.jsonl.gz")
    report = csv.writer(sys.stdout, delimiter="\t", lineterminator="\n")
    report.writerow([
        "workload", "pairs", "old_p50_us", "final_p50_us", "old_p95_us",
        "final_p95_us", "median_paired_ratio", "best_ratio", "worst_ratio",
        "wins", "old_peak_B", "final_peak_B", "old_allocs", "final_allocs",
    ])
    for name in names:
        count = sum(n == name and m == "time" and v == "old" for _, n, m, v in records)
        if count not in (5, 9):
            raise ValueError(f"unexpected pair count for {name}: {count}")
        timings, peaks, allocs = [], [], []
        for version in ("old", "final"):
            allocator = records.pop((0, name, "resources", version))["rust_allocator"]
            peaks.append(allocator["peak_live_requested_bytes"])
            allocs.append(allocator["allocation_calls"])
            calls = []
            for i in range(count):
                sample = records.pop((i, name, "time", version))["per_call"]
                if len(sample["samples_ns"]) != 256 or not 0 < sample["p50_ns"] <= sample["p95_ns"]:
                    raise ValueError(f"invalid sample for {name}")
                calls.append(sample)
            timings.append(calls)
        ratios = [b["p50_ns"] / a["p50_ns"] for a, b in zip(*timings, strict=True)]
        latencies = [
            round(median(x[key] for x in calls) / 1000, 3)
            for key in ("p50_ns", "p95_ns") for calls in timings
        ]
        report.writerow([
            name, count, *latencies, round(median(ratios), 5), round(min(ratios), 5),
            round(max(ratios), 5), sum(x < 1 for x in ratios), *peaks, *allocs,
        ])
    if records:
        raise ValueError(f"unmatched measurement: {next(iter(records))}")


if __name__ == "__main__":
    main()
