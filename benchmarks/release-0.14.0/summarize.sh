#!/usr/bin/env bash
# Run in a checkout with benchmarks/requirements.txt installed.
set -euo pipefail
cd "$(dirname "$0")"
export PYTHONPATH="$PWD/.."
export PYTHONDONTWRITEBYTECODE=1
for d in initial .; do
  (
    cd "$d"
    python3 "$PYTHONPATH/audit-0.13.1/summarize.py" > comparison.tsv
    python3 "$PYTHONPATH/audit-0.13.1/intervals.py" > intervals.tsv
  )
done
