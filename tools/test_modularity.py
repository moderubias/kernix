"""Regression cases for production-boundary checks."""
from pathlib import Path
import tempfile
import unittest

from check_modularity import LINE_LIMIT, violations


class ModularityTests(unittest.TestCase):
    def test_limit_and_renamed_target_dependency(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            crate = root / 'crates' / 'core'
            (crate / 'src').mkdir(parents=True)
            manifest = crate / 'Cargo.toml'
            manifest.write_text('[package]\nname="kernix-core"\n', encoding='utf-8')
            module = crate / 'src' / 'lib.rs'
            module.write_text('// line\n' * LINE_LIMIT, encoding='utf-8')
            self.assertEqual(list(violations(root)), [])
            module.write_text('// line\n' * (LINE_LIMIT + 1), encoding='utf-8')
            self.assertEqual(len(list(violations(root))), 1)
            module.write_text('include!("large.rs");', encoding='utf-8')
            with manifest.open('a', encoding='utf-8') as out:
                out.write('[target.linux.dependencies]\nmath={package="kernix-ops"}\n')
            self.assertEqual(len(list(violations(root))), 2)
