"""Shared locations for the corpus tools. Override any of them with the environment:

FSCRIPT_BIN   linter binary            (default: <repo>/target/release/fscript)
FS_STD_DIR    approved std mirror      (default: <repo>/../onshape-std-library-mirror)
FS_CORPUS_DIR local corpus directory   (default: <repo>/../corpus; NOT in the repo)
FS_PULL_DIR   browser downloads        (default: ~/Downloads; fs-pull-*.json)
FS_RUNS_DIR   measurement output       (default: ./runs)

The corpus holds third-party sources with no license: local testing only, never
copied into the repo, a zip or a fixture (see README.md).
"""
import os, pathlib

ROOT = pathlib.Path(__file__).resolve().parents[2]
BIN = os.environ.get('FSCRIPT_BIN', str(ROOT / 'target/release/fscript'))
STD = os.environ.get('FS_STD_DIR', str(ROOT.parent / 'onshape-std-library-mirror'))
CORPUS = os.environ.get('FS_CORPUS_DIR', str(ROOT.parent / 'corpus'))
MODELS = os.path.join(CORPUS, 'dcowden-featurescript-fs')
SNAPSHOT = os.path.join(CORPUS, 'std-3132-snapshot')
PULL = os.environ.get('FS_PULL_DIR', os.path.expanduser('~/Downloads'))
RUNS = os.environ.get('FS_RUNS_DIR', 'runs')
STD_INDEX = str(ROOT / 'crates/fs-analysis/data/std_index.json')
