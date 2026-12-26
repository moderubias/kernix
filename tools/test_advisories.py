"""Both lockfiles must pass, including the former benchmark-only exceptions."""
import json
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import check_advisories


def audit_result(vulnerable):
    findings = [{
        "advisory": {"id": "RUSTSEC-2026-0367"},
        "package": {"name": "zip", "version": "8.6.0"},
    }] if vulnerable else []
    report = {"vulnerabilities": {"count": len(findings), "list": findings}, "warnings": {}}
    return subprocess.CompletedProcess([], int(vulnerable), stdout=json.dumps(report))


class AdvisoryTests(unittest.TestCase):
    def test_both_lockfiles_must_pass_and_reports_are_retained(self):
        for library, benchmark in [(False, False), (True, False), (False, True)]:
            results = [audit_result(library), audit_result(benchmark)]
            with (
                self.subTest(library=library, benchmark=benchmark),
                tempfile.TemporaryDirectory() as output,
                patch("builtins.print"),
                patch("sys.argv", ["check_advisories.py", "--output", output]),
                patch("check_advisories.subprocess.run", side_effect=results),
            ):
                with self.assertRaises(SystemExit) as exit_status:
                    check_advisories.main()
                self.assertEqual(exit_status.exception.code, int(library or benchmark))
                for name, result in zip(["library", "benchmark"], results):
                    self.assertEqual((Path(output) / f"{name}.json").read_text(), result.stdout)


if __name__ == "__main__":
    unittest.main()
