#!/usr/bin/env python3
"""Audit runtime and development lockfiles without hiding upstream findings."""
import argparse
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, default=ROOT / "web/advisories")
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    failed = False
    for name, lockfile in [("library", "Cargo.lock"), ("benchmark", "benchmarks/harness/Cargo.lock")]:
        result = subprocess.run(
            ["cargo", "audit", "--file", lockfile, "--json"],
            cwd=ROOT, stdout=subprocess.PIPE, text=True,
        )
        try:
            report = json.loads(result.stdout)
        except json.JSONDecodeError as error:
            raise SystemExit("cargo-audit did not return JSON") from error
        if result.returncode not in (0, 1):
            raise SystemExit(f"cargo-audit failed with {result.returncode}")
        (args.output / f"{name}.json").write_text(result.stdout, encoding="utf-8")
        found = report["vulnerabilities"]["count"]
        print(f"{name}: {found} vulnerabilities, warnings={list(report['warnings'])}")
        failed |= bool(result.returncode or found)
    raise SystemExit(1 if failed else 0)


if __name__ == "__main__":
    main()
