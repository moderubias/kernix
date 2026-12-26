"""Release tables must remain complete, precise and tied to the measured source."""
import csv
import gzip
import json
from pathlib import Path
import tempfile
import unittest

from brief import github, model
import peer_report


ROOT = Path(__file__).with_name("peers")


class ReleaseDataTests(unittest.TestCase):
    def test_published_tables_match_every_observation(self):
        for version in ("0.14.0", "0.14.1"):
            with self.subTest(version=version):
                path = ROOT / version
                pairs = json.loads(model.read(path, "paired.json")) if version == "0.14.1" else None
                data = model.dataset(path, pairs)
                self.assertEqual(data["version"], version)
                self.assertEqual((len(data["rows"]), data["total"]), (58, 208))
                self.assertEqual(sum(r["pair"] is not None for r in data["rows"]), 51 if pairs else 0)
                shared = sum(any(p in r["values"] for p in model.PEERS) for r in data["rows"])
                self.assertEqual(shared, 57)
                sheet = peer_report.csv_text(data)
                self.assertEqual(sheet, (path / "results.csv").read_text(encoding="utf-8"))
                self.assertEqual(len(list(csv.DictReader(sheet.splitlines()))), 208)
                with tempfile.TemporaryDirectory() as temp:
                    target = Path(temp)
                    github.render(target, data)
                    names = ["README.md", "p95.md", "memory.md", "allocations.md", "overview.svg"]
                    if pairs:
                        names.append("versions.md")
                    for name in names:
                        self.assertEqual((target/name).read_text(encoding="utf-8"),
                                         (path/name).read_text(encoding="utf-8"), name)

    def test_zero_and_missing_allocators_are_distinct(self):
        observations = model.dataset(ROOT/"0.14.0")["rows"]
        by_id = {r["id"]:r["values"] for r in observations}
        self.assertEqual(by_id["csr_matvec_into_2048_f64"]["kernix"]["peak"], 0)
        self.assertIsNone(by_id["cg_2048_f64"]["scipy"]["peak"])
        self.assertNotIn("refactor", model.PEERS)
        self.assertNotIn("kernix-dense", model.PEERS)

    def test_workload_does_not_change_with_the_chart_position(self):
        data = model.dataset(ROOT/"0.14.0")
        expected = {"matmul_128_f64", "qr_256x64_f64", "svd_24x24_f64",
                    "matmul_batched_4x16x32x16_f32"}
        self.assertEqual(set(model.FEATURED), expected)
        doc = github.svg(data)
        for row in data["rows"]:
            if row["id"] in expected:
                self.assertIn(row["size"], doc)
                for v in row["values"].values():
                    self.assertIn(">"+github.display(v["p50"]/1000)+"</text>", doc)

    def test_bad_samples_and_nonfinite_errors_fail_closed(self):
        for value in (float("nan"), float("inf"), -1, 0):
            with self.assertRaises(ValueError):
                model.latency([1, 2, value])
        sample = dict(samples_ns=[[1]*51]*5, max_errors=[0.0]*4+[float("nan")])
        with self.assertRaisesRegex(ValueError, "nonfinite"):
            model.measurement(sample, True)
        sample["max_errors"][-1] = 1.0
        with self.assertRaisesRegex(ValueError, "validation"):
            model.measurement(sample, True)

    def test_mismatched_release_files_rejected(self):
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp)
            (path/"raw.json.gz").write_bytes((ROOT/"0.14.0/raw.json.gz").read_bytes())
            (path/"supplement.json.gz").write_bytes((ROOT/"0.14.1/supplement.json.gz").read_bytes())
            with self.assertRaisesRegex(ValueError, "mismatched"):
                model.dataset(path)
            raw = json.loads(gzip.decompress((path/"raw.json.gz").read_bytes()))
            bad = raw["results"]["matmul_128_f64/kernix"]
            bad["timing"]["per_call"]["p50_ns"] += 1
            with self.assertRaisesRegex(ValueError, "distribution"):
                model.measurement(bad, False)
