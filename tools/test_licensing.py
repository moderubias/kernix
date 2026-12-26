"""Keep visible credit, Cargo licensing and the five license passports in sync."""
import hashlib
import json
from pathlib import Path
import tomllib
import unittest

ROOT = Path(__file__).resolve().parents[1]


class LicenseTests(unittest.TestCase):
    def test_workspace_and_published_crates(self):
        manifest = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
        spdx = manifest["workspace"]["package"]["license"]
        self.assertEqual(spdx, "MIT OR Apache-2.0")
        for root in [ROOT, *sorted((ROOT / "crates").glob("*/Cargo.toml"))]:
            with self.subTest(root=root):
                if root == ROOT:
                    name = "kernix"
                else:
                    package = tomllib.loads(root.read_text(encoding="utf-8"))["package"]
                    self.assertTrue(package["license"]["workspace"])
                    name, root = package["name"], root.parent
                readme = (root / "README.md").read_text(encoding="utf-8")
                self.assertIn("Kiyoshima Open License", readme)
                self.assertIn("KIYOSHIMA.json", readme)
                self.assertIn(spdx, readme)
                passport = json.loads((root / "KIYOSHIMA.json").read_bytes())
                self.assertEqual(passport["project"]["name"], name)
                self.assertEqual(passport["profile"], "open")
                declaration = passport["license"]
                self.assertEqual(declaration["spdx_expression"], spdx)
                self.assertEqual(declaration["authoritative_file"], "LICENSE")
                notice = (root / "LICENSE").read_bytes()
                self.assertTrue(notice.decode().startswith(name + " — licensing notice"))
                self.assertIn(f"SPDX-License-Identifier: {spdx}".encode(), notice)
                digest = hashlib.sha256(notice).hexdigest()
                self.assertEqual(digest, declaration["sha256"])
                self.assertEqual(digest, passport["provenance"]["legal_text_digest"])
                components = declaration["supporting_files"]
                self.assertEqual({f["spdx_id"] for f in components}, {"MIT", "Apache-2.0"})
                for item in components:
                    data = (root / item["path"]).read_bytes()
                    self.assertEqual(hashlib.sha256(data).hexdigest(), item["sha256"])
                    self.assertEqual(data, (ROOT / item["path"]).read_bytes())
