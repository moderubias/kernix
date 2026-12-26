#!/usr/bin/env python3
"""Build a portable release explorer and a GitHub table from one CPU study."""
import argparse
import csv
import gzip
import io
import json
from pathlib import Path

import presentation
from brief import bundle, github, model, printout

BRIEF = Path(__file__).with_name("brief")


def csv_text(data):
    string = io.StringIO()
    out = csv.writer(string, lineterminator="\n")
    out.writerow(["workload", "library", "version", "role", "calls", "p50_ns",
                  "p95_ns", "rust_allocations", "peak_requested_bytes"])
    for row in data["rows"]:
        for name in model.LIBRARIES:
            if name in row["values"]:
                v = row["values"][name]
                role = "candidate" if name == "kernix" else "external" if name in model.PEERS else "internal"
                out.writerow([row["id"], name, data["libraries"].get(name, data["version"]), role,
                              v["samples"], v["p50"], v["p95"], v["allocs"], v["peak"]])
    return string.getvalue()


def html(data, sheet):
    style = presentation.font_css() + (BRIEF/"explorer.css").read_text(encoding="utf-8")
    page = (BRIEF/"explorer.html").read_text(encoding="utf-8")
    script = (BRIEF/"explorer.js").read_text(encoding="utf-8")
    payload = json.dumps(data, ensure_ascii=False, allow_nan=False, separators=(",", ":"))
    return (page.replace("</head>", "<!--"+presentation.font_license()+"--></head>")
            .replace("{{STYLE}}", style).replace("{{SCRIPT}}", script)
            .replace("{{VERSION}}", data["version"])
            .replace("{{SOURCE}}", github.REPO + "/tree/" + data["source"])
            .replace("{{CSV}}", sheet).replace("{{DATA}}", payload.replace("<", "\\u003c")))


def build(source, dest, assets, paired=None):
    pairs = json.loads(model.read(paired, "paired.json")) if paired else None
    data = model.dataset(source, pairs)
    version = data["version"]
    prefix = f"kernix-{version}-benchmarks"
    dest = dest/version
    dest.mkdir(parents=True, exist_ok=True)
    assets.mkdir(parents=True, exist_ok=True)
    sheet = csv_text(data)
    github.render(dest, data)
    (dest/"results.csv").write_text(sheet, encoding="utf-8", newline="")
    (assets/f"{prefix}.html").write_text(html(data, sheet), encoding="utf-8", newline="")
    printout.write_pdf(assets/f"{prefix}.pdf", data)
    for name in ["raw.json", "supplement.json"] + (["paired.json"] if pairs else []):
        content = model.read(paired if name == "paired.json" else source, name)
        (dest/(name+".gz")).write_bytes(gzip.compress(content, compresslevel=6, mtime=0))
    for name in ["driver.Cargo.toml", "driver.Cargo.lock"]:
        (dest/name).write_bytes(model.read(source, name))
    if (source / "source.tar.gz").exists():
        raw = json.loads(model.read(source, "raw.json"))
        if model.digest((source/"source.tar.gz").read_bytes()) != raw["metadata"]["source_sha256"]:
            raise ValueError("unexpected source snapshot")
        supplement = json.loads(model.read(source, "supplement.json"))
        if supplement["driver_sha256"] != model.digest(Path(__file__).with_name("solver_peers.py").read_bytes()):
            raise ValueError("supplement driver changed")
        bundle.bundle(source, dest, assets, data, paired)
    print(f"{version}: {len(data['rows'])} workloads, {data['total']} observations")


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("source", type=Path)
    cli.add_argument("--paired", type=Path)
    cli.add_argument("--dest", type=Path, default=Path(__file__).with_name("peers"))
    cli.add_argument("--assets", type=Path, default=Path("web/release"))
    args = cli.parse_args()
    build(args.source, args.dest, args.assets, args.paired)
