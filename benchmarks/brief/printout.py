"""Vector pages for the same observations as the explorer and CSV."""
from pathlib import Path

from .github import display
from .model import LIBRARIES, PEERS

INK, MUTED, GREEN = "#102B3B", "#486277", "#006B5F"
PALE, MINT, ROW = "#E8F0F3", "#DDF5ED", "#F5F8F9"


def write_pdf(path, data):
    from reportlab.lib.colors import HexColor
    from reportlab.pdfbase import pdfmetrics
    from reportlab.pdfbase.ttfonts import TTFont
    from reportlab.pdfgen import canvas

    for name, weight in [("Plex", "Regular"), ("PlexBold", "SemiBold")]:
        font = Path(__file__).parents[1] / "assets" / f"IBMPlexSans-{weight}.ttf"
        pdfmetrics.registerFont(TTFont(name, str(font)))
    width, height = 900, 640
    version = data["version"]
    rows = data["rows"]
    doc = canvas.Canvas(str(path), pagesize=(width, height), invariant=1)
    doc.setTitle(f"Kernix {version} | CPU benchmarks")
    doc.setAuthor("Kernix")
    doc.setCreator("Kernix benchmark tools")
    doc.setSubject("CPU latency and Rust allocation measurements on "+data["day"])
    paired = [r for r in rows if r["pair"]]
    total = 9 + (2 if paired else 0)

    def rect(x, y, w, h, color):
        doc.setFillColor(HexColor(color))
        doc.rect(x, height-y-h, w, h, stroke=0, fill=1)

    def text(x, y, label, size=10, color=INK, bold=False, right=False, limit=None):
        font = "PlexBold" if bold else "Plex"
        label = str(label)
        length = pdfmetrics.stringWidth(label, font, size)
        if limit and length > limit:
            size *= limit / length
            length = limit
        if size < 7 or (right and x-length < 0) or (not right and x+length > width):
            raise ValueError(f"text outside print grid: {label}")
        doc.setFont(font, size)
        doc.setFillColor(HexColor(color))
        (doc.drawRightString if right else doc.drawString)(x, height-y, label)

    def frame(title, note, number):
        rect(0, 0, width, 39, INK)
        text(32, 25, f"KERNIX    /    {version}", 13, "#ABF2DD", True)
        text(868, 25, f"CPU BENCHMARKS     /     {data['day']}", 10, "#DFEDF0", True, True)
        text(32, 78, title, 26, INK, True)
        text(33, 99, note, 11, MUTED)
        rect(32, 601, 836, 1, PALE)
        text(32, 621, f"{data['cpu']}    /    Linux    /    Rust {data['rust']}    /    {data['source'][:12]}", 9, MUTED)
        text(868, 621, f"{number:02d}   /   {total:02d}", 10, INK, True, True)

    frame("CPU performance by workload", "Six external libraries and two internal references. Measurements on one shared Linux host.", 1)
    for x, label, value in [(32, "WORKLOADS", len(rows)), (315, "RECORDED RESULTS", data["total"]),
                            (598, "HEAD-TO-HEAD CASES", sum(any(k in PEERS for k in r["values"]) for r in rows))]:
        rect(x, 120, 270, 65, ROW)
        text(x+14, 143, label, 10, MUTED, True)
        text(x+14, 174, value, 25, GREEN, True)
    text(32, 219, "Lower observed median on shared cases", 17, bold=True)
    text(32, 240, "Library", 10, MUTED, True)
    for x, heading in [(256, "Shared"), (733, "Kernix lower"), (862, "Peer lower")]:
        text(x, 240, heading, 10, MUTED, True, True)
    for i, peer in enumerate(PEERS):
        y = 247 + i*30
        shared = [r["values"] for r in rows if peer in r["values"]]
        lower = sum(r["kernix"]["p50"] < r[peer]["p50"] for r in shared)
        higher = sum(r["kernix"]["p50"] > r[peer]["p50"] for r in shared)
        text(32, y+16, f"{LIBRARIES[peer]}  {data['libraries'][peer]}", 11, bold=True)
        text(256, y+16, len(shared), 11, right=True)
        rect(286, y+6, 355, 11, PALE)
        rect(286, y+6, 355*lower/len(shared), 11, "#008675")
        rect(641-355*higher/len(shared), y+6, 355*higher/len(shared), 11, "#8FA6B4")
        text(733, y+16, lower, 11, GREEN, True, True)
        text(862, y+16, higher, 11, MUTED, True, True)
    text(32, 445, "Each peer covers different operations. Near ties count. Use the individual rows to choose a workload.", 11, MUTED)
    text(32, 485, "Reading the tables", 16, bold=True)
    notes = [
        "Pages 2-5 show per-call latency. The main suite records 256 warm calls. Supplemental cases pool five sets of 51 calls.",
        "Pages 6-9 use warmed Rust allocation counters. Native and already-live memory are excluded. A dash means unavailable.",
        "One worker requested, except two for parallel output reuse. NumPy uses dense arrays on sparse tasks. SGD has no matching peer.",
        "Internal references and raw samples are included in the CSV and evidence bundle. Scheduling and frequency are uncontrolled.",
        "Release intervals use nine independent process pairs per case and no adjustment for multiple tests." if paired else
        "The 0.14.0 API introduced SVD, symmetric eigendecomposition, sparse conjugate gradients and Vulkan execution.",
    ]
    for i, note in enumerate(notes):
        text(32, 508+18*i, note, 11, MUTED, limit=820)
    doc.showPage()

    def table_page(section, heading, note, labels, fields, page, highlight):
        frame(heading, note, page)
        rect(32, 115, 836, 24, INK)
        text(40, 131, "Operation and dimensions", 10, "#FFFFFF", True)
        step = 544/len(labels)
        for j, name in enumerate(labels):
            text(316+step*(j+1), 131, name, 10, "#FFFFFF", True, True, step-8)
        for i, row in enumerate(section):
            y = 139+15.6*i
            if i%2 == 0:
                rect(32, y, 836, 15.6, ROW)
            label = f"{row['title']}  {row['size']}  {row['dtype']}"
            text(40, y+11.5, label, 9.6, limit=269)
            values = fields(row)
            valid = [v for v in values if v is not None]
            for j, value in enumerate(values):
                best = highlight and len(valid)>1 and value==min(valid)
                if best:
                    rect(324+step*j, y, step, 15.6, MINT)
                label = value if isinstance(value, str) else display(value)
                text(316+step*(j+1), y+11.5, label, 9.6, GREEN if best else INK, best, True, step-7)
        doc.showPage()

    page = 2
    for metric, title in [("p50", "Median call time (µs)"), ("p95","95th percentile call time (µs)"),
                          ("peak", "Peak additional requested bytes"), ("allocs","Rust allocation calls")]:
        latency = metric in ("p50", "p95")
        libs = ("kernix", *(PEERS if latency else PEERS[:4]))

        def fields(row):
            numbers = [row["values"].get(lib, {}).get(metric) for lib in libs]
            return [n/1000 if n is not None and latency else n for n in numbers]

        for part in range(2):
            section = rows[29*part:29*(part+1)]
            table_page(section, title, f"Part {part+1} of 2. Lower is better. The lowest observed value is shaded when comparable. Values are rounded.",
                       [LIBRARIES[k] for k in libs], fields, page, True)
            page += 1
    if paired:
        def changes(row):
            info = row["pair"]
            values = [f"{(info[key]-1)*100:+.2f}%" for key in ("ratio","low","high")]
            return values + ["Lower" if info["high"]<1 else "Higher" if info["low"]>1 else "Inconclusive"]

        for part in range(2):
            table_page(paired[26*part:26*(part+1)], "Change in median latency vs 0.14.0",
                       f"Part {part+1} of 2. Negative indicates faster. Intervals bootstrap the paired p50 ratios across processes.",
                       ["Change", "95% low", "95% high", "Latency"], changes, page, False)
            page += 1
    doc.save()
