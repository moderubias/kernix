"""Summarize exploratory checks separately from the randomized full run."""

import csv
from statistics import median

from summarize import load


def summarize(stem, builds, count):
    data = load(stem + ".jsonl.gz")
    with open(stem + ".tsv", "w", encoding="utf-8", newline="") as out:
        report = csv.writer(out, delimiter="\t", lineterminator="\n")
        report.writerow(["workload", "version", "pairs", "median_paired_ratio", "wins"])
        for name in sorted({k[1] for k in data}):
            for build in builds:
                ratios = [
                    data[i, name, "time", build]["per_call"]["p50_ns"]
                    / data[i, name, "time", "old"]["per_call"]["p50_ns"]
                    for i in range(count)
                ]
                report.writerow([name, build, count, round(median(ratios), 5),
                                 sum(value < 1 for value in ratios)])


if __name__ == "__main__":
    summarize("recheck", ["new", "final"], 12)
    summarize("refine", ["final", "simd"], 6)
