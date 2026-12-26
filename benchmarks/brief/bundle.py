"""Portable assets and checksums for GitHub Releases. No generated pages in Git."""
import hashlib
from pathlib import Path
import zipfile


def checksums(files):
    return "".join(f"{hashlib.sha256(data).hexdigest()}  {name}\n"
                   for name, data in sorted(files.items())).encode()


def bundle(source, dest, assets, data, paired):
    base = Path(__file__).parents[1]
    version = data["version"]
    prefix = f"kernix-{version}"
    files = {f"{prefix}-benchmarks.{kind}": (assets/f"{prefix}-benchmarks.{kind}").read_bytes()
             for kind in ("html", "pdf")}
    files["results.csv"] = (dest / "results.csv").read_bytes()
    (assets/f"{prefix}-results.csv").write_bytes(files["results.csv"])
    for name in ("raw.json", "supplement.json", "source.tar.gz", "driver.Cargo.toml",
                 "driver.Cargo.lock", "DETAILS.md"):
        files[name] = (source / name).read_bytes()
    if paired:
        files["paired.json"] = (paired / "paired.json").read_bytes()
    for path in ["solver_peers.py", "harness/examples/solver_peers.rs", "harness/src/profile.rs",
                 "assets/OFL.txt"]:
        files["driver/"+path] = (base / path).read_bytes()
    files["README.txt"] = f"""Kernix {version} CPU comparison
Measured library revision {data['source']}

Open {prefix}-benchmarks.html locally in a modern browser. All chart data
and fonts are embedded. The PDF has searchable vector tables. results.csv
contains every observed library/workload result in nanoseconds and bytes.
The full unrounded inputs are raw.json and supplement.json.

The main suite was measured on the committed source archived in source.tar.gz.
The supplement uses the two included solver_peers programs against those
library sources. For 0.14.0, add the Rust example to benchmarks/harness/examples
in an extracted copy of the archived source. The Rust profiler is unchanged.
See https://github.com/moderubias/kernix/tree/main/benchmarks for the protocol.
Check SHA256SUMS after extraction. Each line names one file in this directory.
""".encode()
    files["SHA256SUMS"] = checksums(files)
    output = assets/f"{prefix}-evidence.zip"
    with zipfile.ZipFile(output, "w", compression=zipfile.ZIP_DEFLATED) as archive:
        for name, content in sorted(files.items()):
            entry = zipfile.ZipInfo(f"{prefix}/{name}", date_time=(*map(int, data["day"].split("-")), 0, 0, 0))
            archive.writestr(entry, content, compress_type=zipfile.ZIP_DEFLATED)
    public = {path.name: path.read_bytes() for path in [
        output, assets/f"{prefix}-results.csv", assets/f"{prefix}-benchmarks.html",
        assets/f"{prefix}-benchmarks.pdf"]}
    (assets/f"{prefix}-SHA256SUMS.txt").write_bytes(checksums(public))
