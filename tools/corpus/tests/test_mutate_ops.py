"""End-to-end recall guardian for semantic and operation mutators in tools/corpus/mutate.py.

Runs against the committed delivered studios in `examples/` (copied to a clean temp dir so
untracked scratch files never affect site counts) and requires 100% `hit` recall across every
operation, control-flow, duplicate-symbol, and conditional-field mutation class.
"""
import glob
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest

TESTS_DIR = os.path.dirname(os.path.abspath(__file__))
TOOLS_DIR = os.path.dirname(TESTS_DIR)
REPO_ROOT = os.path.dirname(os.path.dirname(TOOLS_DIR))
sys.path.insert(0, TOOLS_DIR)
import paths  # noqa: E402

MUTATE = os.path.join(TOOLS_DIR, 'mutate.py')
BIN = paths.BIN
STD = paths.STD
HAS_ENV = os.path.isfile(BIN) and os.path.isdir(STD)

OP_CLASSES = [
    'pattern-name-mismatch',
    'query-union-id',
    'union-omit-target-from-tools',
    'std-const-collision',
    'changed-duplicate-const',
    'missing-conditional-field',
    'control-reformat',
]


@unittest.skipUnless(HAS_ENV, 'fscript binary or std library mirror not available')
class SemanticOperationMutationRecallTests(unittest.TestCase):
    def test_delivered_examples_achieve_complete_semantic_and_operation_recall(self):
        examples_dir = os.path.join(REPO_ROOT, 'examples')
        sources = sorted(glob.glob(os.path.join(examples_dir, 'example-*.fs')))
        orca_core = os.path.join(examples_dir, 'orca', 'orca-hand-core.fs')
        if os.path.isfile(orca_core):
            sources.append(orca_core)
        self.assertGreaterEqual(len(sources), 16)

        with tempfile.TemporaryDirectory() as td:
            base = os.path.join(td, 'base')
            out = os.path.join(td, 'out')
            os.makedirs(base)
            for src in sources:
                shutil.copyfile(src, os.path.join(base, os.path.basename(src)))

            proc = subprocess.run(
                [
                    sys.executable,
                    MUTATE,
                    '--base', base,
                    '--std', STD,
                    '--bin', BIN,
                    '--out', out,
                    '--classes', ','.join(OP_CLASSES),
                    '--cap', '10',
                    '--per-file', '2',
                    '--jobs', '2',
                    '--seed', '1',
                    '--require-complete-recall',
                ],
                capture_output=True,
                text=True,
                timeout=120,
            )
            self.assertEqual(proc.returncode, 0, proc.stderr + '\n' + proc.stdout)

            with open(os.path.join(out, 'results.json'), encoding='utf-8') as fh:
                results = json.load(fh)

            by_cls = {cls: [r for r in results if r['cls'] == cls] for cls in OP_CLASSES}
            for cls, items in by_cls.items():
                self.assertTrue(items, f'expected at least one mutant for {cls}')
                for item in items:
                    self.assertEqual(item['status'], 'hit', f'{cls} missed: {item}')

            # Verify that at least one pattern-name-mismatch mutant used the `if (true)` wrapper
            # and every query-union-id mutant used the conditional UNION wrapper.
            self.assertTrue(
                any('if (true)' in r['note'] for r in by_cls['pattern-name-mismatch']),
                by_cls['pattern-name-mismatch'],
            )
            self.assertTrue(
                all('conditional UNION' in r['note'] for r in by_cls['query-union-id']),
                by_cls['query-union-id'],
            )
            # Verify changed duplicate constants escalated to warning severity.
            for item in by_cls['changed-duplicate-const']:
                self.assertIn('warning', item['found_sev'], item)


if __name__ == '__main__':
    unittest.main()
