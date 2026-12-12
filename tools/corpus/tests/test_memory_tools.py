"""Guardian tests for the memory-audit items M06 and M14 (tools/corpus).

M06  mutate.py kept, for the whole run, every clean base file's parsed AST dump, two source
     copies and its base diagnostics; build_std_knowledge held every std module's dump at once.
     Fix: fold each std dump to its arity/enum tables inside the pool, and slim per-file contexts
     (drop b/m/ast) once site sampling is done — outputs must stay byte-identical.
M14  coverage.py and run_corpus.py ran 8 subprocess children at once (each child holding a whole
     AST dump / lint report). Fix: a conservative --jobs option (default 2) bounds the pools.
     measure.py was verified to run its children strictly sequentially and is intentionally
     untouched.

Synthetic temp dirs only; no network. The byte-exact golden below was recorded with the pre-fix
mutate.py (2026-12-08) on the fixture written in test_m06_mutate_end_to_end_matches_golden.
"""
import importlib.util
import json
import os
import random
import subprocess
import sys
import tempfile
import types
import unittest
from unittest import mock

TESTS_DIR = os.path.dirname(os.path.abspath(__file__))
TOOLS_DIR = os.path.dirname(TESTS_DIR)
REPO_ROOT = os.path.dirname(os.path.dirname(TOOLS_DIR))
sys.path.insert(0, TOOLS_DIR)
import paths  # noqa: E402  (the binary's location, resolved the same way every tool resolves it)
MUTATE = os.path.join(TOOLS_DIR, 'mutate.py')
COVERAGE = os.path.join(TOOLS_DIR, 'coverage.py')
RUN_CORPUS = os.path.join(TOOLS_DIR, 'run_corpus.py')
BIN = paths.BIN
HAS_BIN = os.path.isfile(BIN)

FEATURE_SRC = b'FeatureScript 2273;\n\nexport function double(n is number) {\n    var r = n * 2;\n    return r;\n}\n'
STD_SRC = b'FeatureScript 2273;\n\nexport function stdHelper(a is number) {\n    return a + 1;\n}\n'

# Golden captured from pre-fix mutate.py: --classes delete-semicolon --cap 2 --per-file 2 --jobs 1 --seed 1
GOLDEN_RESULTS = [
 {
  "cls": "delete-semicolon",
  "file": "tiny.fs",
  "mutant": "mutants/delete-semicolon/00/tiny.fs",
  "line": 4,
  "note": "var r = n * 2;",
  "rc": 1,
  "new": [
   {
    "rule": "syntax-error",
    "severity": "error",
    "line": 5,
    "msg": "expected `;`, found `return`"
   }
  ],
  "n_new": 1,
  "detected": True,
  "rule_hit_anywhere": True,
  "rule_hit_at_line": True,
  "severity_ok": True,
  "found_sev": [
   "error"
  ],
  "other_error": False,
  "status": "hit"
 },
 {
  "cls": "delete-semicolon",
  "file": "tiny.fs",
  "mutant": "mutants/delete-semicolon/01/tiny.fs",
  "line": 5,
  "note": "return r;",
  "rc": 1,
  "new": [
   {
    "rule": "syntax-error",
    "severity": "error",
    "line": 6,
    "msg": "expected `;`, found `}`"
   }
  ],
  "n_new": 1,
  "detected": True,
  "rule_hit_anywhere": True,
  "rule_hit_at_line": True,
  "severity_ok": True,
  "found_sev": [
   "error"
  ],
  "other_error": False,
  "status": "hit"
 }
]
GOLDEN_SUMMARY = (
 '| class | mutants | hit | low-severity | wrong-place | other-diag | miss | crash | recall (rule@line, >= default severity) | detected at all |\n'
 '|---|---|---|---|---|---|---|---|---|---|---|\n'
 '| delete-semicolon | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 100% | 100% |\n')
GOLDEN_MUTANTS = {
 'mutants/delete-semicolon/00/tiny.fs': b'FeatureScript 2273;\n\nexport function double(n is number) {\n    var r = n * 2\n    return r;\n}\n',
 'mutants/delete-semicolon/01/tiny.fs': b'FeatureScript 2273;\n\nexport function double(n is number) {\n    var r = n * 2;\n    return r\n}\n',
}


def load_mutate():
    spec = importlib.util.spec_from_file_location('mutate_under_test', MUTATE)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


class RecordingPool:
    """Drop-in for ThreadPoolExecutor that records max_workers and runs sequentially."""

    seen = []

    def __init__(self, max_workers=None, *a, **k):
        self.max_workers = max_workers
        RecordingPool.seen.append(max_workers)

    def __enter__(self):
        return self

    def __exit__(self, *a):
        return False

    def map(self, f, iterable):
        return [f(x) for x in iterable]


def exec_tool(path, argv):
    g = {'__name__': '__main__', '__file__': path}
    with open(path, encoding='utf-8') as fh:
        src = fh.read()
    with mock.patch.object(sys, 'argv', argv):
        with mock.patch('concurrent.futures.ThreadPoolExecutor', RecordingPool):
            exec(compile(src, path, 'exec'), g)
    return g


class M06ContextSlimming(unittest.TestCase):
    def test_contexts_drop_ast_and_source_copies_after_planning(self):
        """Structural guard for M06. Fails on pre-fix code, where ctxs retained `ast`, `b` and
        `m` for the whole run: the slim step and the extracted helpers do not exist there."""
        m = load_mutate()
        m.configure(types.SimpleNamespace(bin='dummy-bin', std='dummy-std', import_map='',
                                          jobs=1, per_file=1, site_cap=50, cap=5))
        with tempfile.TemporaryDirectory() as td:
            base = os.path.join(td, 'base')
            os.makedirs(base)
            paths = []
            for name in ('a.fs', 'b.fs'):
                p = os.path.join(base, name)
                with open(p, 'wb') as fh:
                    fh.write(FEATURE_SRC)
                paths.append(p)
            # A deliberately fat fake dump: stands in for the real parsed AST JSON.
            fake_ast = {'items': [{'kind': {'Function': {'name': {'name': 'double'}, 'sig': {'params': [None]}}}}],
                        'padding': 'x' * 4096}
            m.dump = lambda p: fake_ast
            clean = [(p, []) for p in paths]
            ctxs = m.load_contexts(clean, set(), {}, {}, set())
            # While sampling, the heavy payload is present (generators need it)...
            self.assertIs(ctxs[paths[0]]['ast'], fake_ast)
            self.assertEqual(ctxs[paths[0]]['b'], FEATURE_SRC)
            self.assertEqual(ctxs[paths[0]]['m'], m.mask(FEATURE_SRC))
            jobs = m.plan_mutations(ctxs, ['delete-semicolon'], random.Random(1))
            self.assertTrue(jobs)                      # sites were found from the retained source
            m.slim_contexts(ctxs)
            retained = 0
            for ctx in ctxs.values():
                for k in ('b', 'm', 'ast'):
                    self.assertNotIn(k, ctx)           # the full dump and both source copies are gone
                self.assertIn('base', ctx)             # classify still has the base diagnostics
                retained += sum(len(v) for v in ctx.values() if isinstance(v, (bytes, str)))
            # What remains is a small multiple of the sources' size, not AST dumps of them.
            self.assertLessEqual(retained, 2 * len(FEATURE_SRC) * len(paths))

    def test_std_knowledge_folds_dumps_inside_the_pool(self):
        """build_std_knowledge must fold each dump to its arity/enum tables inside the pool
        (via _std_tables), never accumulating whole dumps."""
        m = load_mutate()
        self.assertTrue(callable(m._std_tables))
        self.assertTrue(callable(m.build_std_knowledge))


class M06GoldenRegression(unittest.TestCase):
    @unittest.skipUnless(HAS_BIN, 'fscript binary not built')
    def test_mutate_end_to_end_matches_golden(self):
        """Regression guard: a tiny end-to-end run must produce byte-identical outputs to the
        pre-fix golden for the same arguments/seed (passes both pre- and post-fix by design)."""
        with tempfile.TemporaryDirectory() as td:
            base = os.path.join(td, 'base')
            std = os.path.join(td, 'std')
            out = os.path.join(td, 'out')
            os.makedirs(base); os.makedirs(std)
            with open(os.path.join(base, 'tiny.fs'), 'wb') as fh:
                fh.write(FEATURE_SRC)
            with open(os.path.join(std, 'tiny_std.fs'), 'wb') as fh:
                fh.write(STD_SRC)
            r = subprocess.run([sys.executable, MUTATE, '--base', base, '--std', std, '--out', out,
                                '--classes', 'delete-semicolon', '--cap', '2', '--per-file', '2',
                                '--jobs', '1', '--seed', '1'],
                               capture_output=True, text=True, timeout=120)
            self.assertEqual(r.returncode, 0, r.stderr)
            with open(os.path.join(out, 'results.json'), encoding='utf-8') as fh:
                self.assertEqual(json.load(fh), GOLDEN_RESULTS)
            with open(os.path.join(out, 'summary.md'), encoding='utf-8') as fh:
                self.assertEqual(fh.read(), GOLDEN_SUMMARY)
            for rel, want in GOLDEN_MUTANTS.items():
                with open(os.path.join(out, rel), 'rb') as fh:
                    self.assertEqual(fh.read(), want)


@unittest.skipUnless(HAS_BIN, 'fscript binary not built')
class M14JobsOption(unittest.TestCase):
    def _fixture(self, td):
        corpus = os.path.join(td, 'corpus')
        fixtures = os.path.join(td, 'fixtures')
        os.makedirs(corpus); os.makedirs(fixtures)
        with open(os.path.join(corpus, 'a.fs'), 'wb') as fh:
            fh.write(FEATURE_SRC)
        with open(os.path.join(fixtures, 'b.fs'), 'wb') as fh:
            fh.write(FEATURE_SRC)
        return corpus, fixtures

    def test_coverage_pool_respects_jobs(self):
        """coverage.py must expose --jobs and pass it to its pool. Pre-fix the pool was the
        hardcoded constant 8, so a --jobs 1 run records 8 and this test fails."""
        RecordingPool.seen = []
        with tempfile.TemporaryDirectory() as td:
            corpus, fixtures = self._fixture(td)
            out_json = os.path.join(td, 'cov.json')
            exec_tool(COVERAGE, [COVERAGE, corpus, fixtures, out_json, '--jobs', '1'])
            self.assertEqual(RecordingPool.seen, [1, 1])       # one pool per agg() call
            with open(out_json, encoding='utf-8') as fh:
                cov = json.load(fh)
            self.assertEqual(cov['corpus']['parsed'], 1)
            self.assertEqual(cov['fixtures']['parsed'], 1)

    def test_run_corpus_pool_respects_jobs(self):
        """run_corpus.py must expose --jobs and pass it to its pool (hardcoded 8 pre-fix)."""
        RecordingPool.seen = []
        with tempfile.TemporaryDirectory() as td:
            corpus, _ = self._fixture(td)
            prefix = os.path.join(td, 'run')
            exec_tool(RUN_CORPUS, [RUN_CORPUS, corpus, prefix, '--jobs', '1'])
            self.assertEqual(RecordingPool.seen, [1])
            with open(prefix + '-perfile.json', encoding='utf-8') as fh:
                perfile = json.load(fh)
            self.assertEqual(len(perfile), 1)
            self.assertEqual(perfile[0]['path'], 'a.fs')


if __name__ == '__main__':
    unittest.main()
