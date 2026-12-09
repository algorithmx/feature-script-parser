"""A failed measurement must stop a release gate even if the output directory is reused."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


class MeasurementTests(unittest.TestCase):
    def test_an_empty_linter_response_cannot_reuse_a_previous_report(self):
        measure = Path(__file__).resolve().parents[1] / 'measure.py'
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            (root / 'dcowden-featurescript-fs' / 'model').mkdir(parents=True)
            report = root / 'runs' / 'candidate' / 'models_mirror.json'
            report.parent.mkdir(parents=True)
            report.write_text('{"diagnostics": []}')
            # Python itself, invoked as "python lint ...", cannot produce a lint report.
            result = subprocess.run(
                [sys.executable, measure, 'candidate', sys.executable],
                env=dict(os.environ, FS_CORPUS_DIR=temp, FS_RUNS_DIR=str(root / 'runs')),
                cwd=temp, capture_output=True, text=True,
            )
            self.assertNotEqual(result.returncode, 0)
            self.assertIn('models_mirror', result.stderr)
