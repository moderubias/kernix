"""Small, reproducible regression corpus from the immutable pre-0.14 reports."""
import argparse
from decimal import Decimal
import gzip
import json
from pathlib import Path

import presentation as p
import report

FIXTURE = Path(__file__).with_name("fixtures") / "history.json.gz"


def identity(meta, name):
    return dict(
        run_id=meta.get("run_id", name),
        revision=meta.get("revision", "unrecorded"),
        library_packages=[
            {"name": "kernix", "version": next(
                (i["version"] for i in meta.get("library_packages", []) if i["name"] == "kernix"),
                meta.get("version", "historical"),
            )}
        ],
    )


def extract(root):
    for path in sorted([*root.glob("*/raw.json"), *root.glob("*/paired.json")]):
        data = p.load(path)
        paired = path.name == "paired.json"
        meta = data["current" if paired else "metadata"]
        env = meta.get("environment")
        entry = dict(
            name=path.parent.name, paired=paired, meta=identity(meta, path.parent.name),
            cpu=report.cpu_name(env) if env else meta.get("cpu", "CPU unrecorded"),
        )
        if paired:
            keys = ("median_ratio", "ci95_low", "ci95_high")
            entry.update(
                rounds=data["rounds"], baseline=identity(data["baseline"], "baseline"),
                results={w: {k: str(v[k]) for k in keys} for w, v in data["results"].items()},
            )
        else:
            normalized = p.normalize(data)
            entry.update(
                statistic="batch_means" if normalized["metadata"]["_batch_only"] else "per_call",
                results={key: str(p.median(v)) for key, v in normalized["results"].items()},
            )
        yield entry


def records(path=FIXTURE):
    """Expand only the data used by the precision and chart-layout tests."""
    with gzip.open(path, "rt", encoding="utf-8") as file:
        entries = json.load(file)
    for entry in entries:
        meta, results = entry["meta"], entry["results"]
        if entry["paired"]:
            data = dict(
                current=meta, baseline=entry["baseline"], rounds=entry["rounds"],
                results={w: {k: Decimal(x) for k, x in v.items()} for w, v in results.items()},
            )
        else:
            metric = entry["statistic"]
            meta["_batch_only"] = metric == "batch_means"
            data = dict(
                metadata=meta,
                results={k: {"timing": {metric: {"p50_ns": Decimal(v)}}} for k, v in results.items()},
            )
        yield dict(data=data, cpu=entry["cpu"], paired=entry["paired"], run=entry["name"], directory=entry["name"])


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("archive", type=Path)
    cli.add_argument("--output", type=Path, default=FIXTURE)
    args = cli.parse_args()
    rows = list(extract(args.archive))
    if not rows:
        cli.error("No raw or paired reports found")
    payload = json.dumps(rows, sort_keys=True, separators=(",", ":"), allow_nan=False)
    args.output.parent.mkdir(exist_ok=True, parents=True)
    args.output.write_bytes(gzip.compress(payload.encode(), mtime=0))
