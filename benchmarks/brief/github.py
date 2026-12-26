"""GitHub-native summaries of the release tables. No generated HTML in Git."""

from html import escape

from .model import FEATURED, LIBRARIES, PEERS

REPO = "https://github.com/moderubias/kernix"


def outputs(version):
    base = f"{REPO}/releases/download/v{version}/kernix-{version}"
    return (f"[Interactive HTML ↓]({base}-benchmarks.html) · [PDF ↓]({base}-benchmarks.pdf) · "
            f"[Full evidence ↓]({base}-evidence.zip)")


def display(v):
    """Short labels only. CSV and exact source precision are shipped separately."""
    if v is None:
        return "—"
    if abs(v) >= 1e5:
        return f"{v:,.0f}"
    return f"{v:.{3 if v < 10 else 2 if v < 1000 else 1}f}".rstrip("0").rstrip(".")


def svg(data):
    # Uniform physical width, independent zero-based scales. One scale per task.
    rows = {w["id"]: w for w in data["rows"]}
    body = ['<svg xmlns="http://www.w3.org/2000/svg" width="1160" height="628" '
            'viewBox="0 0 1160 628" role="img" aria-labelledby="t d">',
            '<title id="t">Kernix CPU peer timings in microseconds</title>',
            '<desc id="d">Four workloads on one machine. Bars start at zero. Shorter is faster.</desc>',
            '<rect width="1160" height="628" rx="16" fill="#f3f7f8"/>',
            '<g font-family="Arial, Helvetica, sans-serif" fill="#112d3a">']

    def label(x, y, value, size=19, color="#193441", bold=False, end=False):
        body.append(f'<text x="{x}" y="{y}" font-size="{size}" fill="{color}" '
                    f'font-weight="{700 if bold else 400}" text-anchor="{"end" if end else "start"}">'
                    f'{escape(str(value))}</text>')

    label(32, 41, f"Kernix {data['version']}   /   CPU", size=22, bold=True)
    label(1128, 41, "Median time (µs)     ·     Shorter is faster", size=21, end=True)
    for i, key in enumerate(FEATURED):
        row = rows[key]
        x, y = 22 + (i % 2) * 568, 63 + (i // 2) * 270
        body.append(f'<rect x="{x}" y="{y}" width="548" height="252" rx="12" fill="#fff" stroke="#dbe5e8"/>')
        title = {"Matmul": "Matrix multiplication",
                 "Batched multiplication": "Batched matmul"}.get(row["title"], row["title"])
        dims = row["size"]
        label(x+20, y+36, title, size=23, bold=True)
        label(x+528, y+36, f"{dims}  /  {row['dtype']}", color="#516677", end=True)
        items = sorted(((lib, v["p50"]/1000) for lib, v in row["values"].items()
                        if lib in PEERS or lib == "kernix"), key=lambda v: v[1])
        hi = max(v for _, v in items)
        gap = min(43, 182/len(items))
        for j, (lib, val) in enumerate(items):
            line = round(y + 59 + (182 - len(items)*gap)/2 + (j+.5)*gap)
            is_k = lib == "kernix"
            ink = "#007668" if is_k else "#334e60"
            label(x+20, line+7, LIBRARIES[lib], color=ink, bold=is_k)
            for width, color in [(296, "#eff3f5"), (val*296/hi, "#009c86" if is_k else "#829baa")]:
                body.append(f'<rect x="{x+137}" y="{line-7}" width="{width:.3f}" height="14" '
                            f'rx="3" fill="{color}"/>')
            label(x+528, line+7, display(val), color=ink, bold=is_k, end=True)
    label(32, 607, data["cpu"].replace(" 64-Core Processor", ""), color="#445d6a")
    label(1128, 607, "One worker    ·    Separate scale per chart    ·    Rounded values", color="#445d6a", end=True)
    return "\n".join(body+["</g></svg>", ""])


def head_to_head(data):
    lines = ["| Library | Version | Shared cases | Lower Kernix median | Lower peer median | Equal |",
             "|---|---|---:|---:|---:|---:|"]
    for lib in PEERS:
        shared = [(w["values"]["kernix"]["p50"], w["values"][lib]["p50"])
                  for w in data["rows"] if lib in w["values"]]
        counts = [sum(a < b for a,b in shared), sum(a > b for a,b in shared), sum(a == b for a,b in shared)]
        lines.append(f"| {LIBRARIES[lib]} | {data['libraries'][lib]} | {len(shared)} | "
                     + " | ".join(map(str, counts)) + " |")
    return "\n".join(lines)


def table(data, metric):
    lines = []
    for group in dict.fromkeys(r["group"] for r in data["rows"]):
        tasks = [r for r in data["rows"] if r["group"] == group]
        libs = [lib for lib in ("kernix", *PEERS)
                if any(r["values"].get(lib, {}).get(metric) is not None for r in tasks)]
        lines += [f"## {group}", "", "| Operation | Shape · dtype | "
                  + " | ".join(LIBRARIES[k] for k in libs) + " |", "|---|---|"+"---:|"*len(libs)]
        for row in tasks:
            values = [row["values"].get(lib, {}).get(metric) for lib in libs]
            valid = [v for v in values if v is not None]
            cells = []
            for v in values:
                if metric in ("p50","p95"):
                    label = display(v/1000 if v is not None else None)
                else:
                    label = f"{v:,}" if v is not None else "—"
                cells.append(f"**{label}**" if len(valid)>1 and v == min(valid) else label)
            lines.append(f"| {row['title']} | {row['size']} · {row['dtype']} | "
                         + " | ".join(cells)+" |")
        lines.append("")
    return "\n".join(lines)


def render(dest, data):
    version = data["version"]
    common = ("[Median](README.md) · [p95](p95.md) · [Peak bytes](memory.md) · "
              "[Allocations](allocations.md) · [CSV](results.csv) · [Method](../../README.md#method)")
    explanatory = (
        "Bold marks the smallest recorded value on rows with two or more observations. "
        "A dash means no comparable value. These are point estimates on a shared machine. "
        "Compare across a row only.\n\n"
        "The CSV includes separate internal dense and refactor references. NumPy uses "
        "dense operands for sparse workloads. The parallel rows request two workers and "
        "reuse the output. Other rows request one worker.\n")
    paired = [r for r in data["rows"] if r["pair"]]
    if paired:
        common += " · [vs 0.14.0](versions.md)"
        lines = [f"# Kernix {version} vs 0.14.0", "", common, "",
                 "Each row uses nine fresh-process pairs. Negative changes indicate lower latency. "
                 "The interval resamples process-level p50 ratios, with no adjustment for multiple tests. "
                 "It is separate from the p95 of individual calls. "
                 "See the [paired samples](paired.json.gz) and [interior-axis study](axis/README.md).",
                 "", "| Operation | Shape · dtype | Change | 95% interval | Direction |",
                 "|---|---|---:|---:|---|"]
        for row in paired:
            p = row["pair"]
            direction = "Lower" if p["high"] < 1 else "Higher" if p["low"] > 1 else "Inconclusive"
            lines.append(f"| {row['title']} | {row['size']} · {row['dtype']} | {p['ratio']-1:+.2%} "
                         f"| {p['low']-1:+.2%} to {p['high']-1:+.2%} | {direction} |")
        (dest/"versions.md").write_text("\n".join(lines)+"\n", encoding="utf-8")
    for metric, file, title in [
        ("p50", "README.md", "Median latency · µs"),
        ("p95", "p95.md", "95th percentile latency · µs"),
        ("peak", "memory.md", "Peak additional Rust allocation · bytes"),
        ("allocs", "allocations.md", "Rust allocation calls"),
    ]:
        sections = [f"# Kernix {version} · {title}", common, outputs(version),
                    f"**{data['cpu']}** · Rust {data['rust']} · Linux · "
                    f"[Measured source {data['source'][:8]}]({REPO}/tree/{data['source']})"]
        if metric == "p50":
            sections += ["![Four selected workloads](overview.svg)", "## Head-to-head medians",
                         head_to_head(data),
                         "Each peer covers a different set of operations. Counts include near ties. "
                         "The SGD update has no external match."]
        if metric in ("peak", "allocs"):
            sections.append("Measured in a separate instrumented process after warmup. Excludes "
                            "pre-existing inputs and native allocations. NumPy and SciPy have no "
                            "Rust counters. A zero is a measured result.")
        sections += [explanatory.rstrip(), table(data, metric).rstrip(),
                     "[Raw samples](raw.json.gz) · [Supplement](supplement.json.gz) · "
                     "[Driver lockfile](driver.Cargo.lock) · [Release history](../../results/README.md)"]
        (dest/file).write_text("\n\n".join(sections)+"\n", encoding="utf-8")
    (dest/"overview.svg").write_text(svg(data), encoding="utf-8")
