"""Shared locations for the corpus tools. Override any of them with the environment:

FSCRIPT_BIN    linter binary             (default: the release build, where it is found)
FS_STD_DIR     approved std mirror       (default: <repo>/onshape-std-library-mirror, else beside the repo)
FS_CORPUS_DIR  local corpus directory    (default: <repo>/corpus, else beside the repo; never committed)
FS_PULL_DIR    browser downloads         (default: ~/Downloads; fs-pull-*.json)
FS_RUNS_DIR    measurement output        (default: ./runs)
FS_RECORDED_RUNS  the v4 round's recorded runs (default: <repo>/corpus-v4/runs; read-only)

The corpus holds third-party sources with no license: local testing only, never committed to
the repository, a zip, a release or a fixture (see README.md).
"""
import os, pathlib

ROOT = pathlib.Path(__file__).resolve().parents[2]

def _first(*candidates):
    """The first of `candidates` (relative to ROOT) that is an existing directory; else the first."""
    for c in candidates:
        if (ROOT / c).is_dir():
            return str(ROOT / c)
    return str(ROOT / candidates[0])

BIN = os.environ.get('FSCRIPT_BIN') or str(ROOT / 'target/release/fscript')
if not os.environ.get('FSCRIPT_BIN'):
    # `target` may be a symlink to a shared build directory, or the build may have gone
    # to CARGO_TARGET_DIR: look where the binary actually is, in that order.
    _candidates = [ROOT / 'target/release/fscript']
    if os.environ.get('CARGO_TARGET_DIR'):
        _candidates.append(pathlib.Path(os.environ['CARGO_TARGET_DIR']) / 'release/fscript')
    for _c in _candidates:
        if os.path.isfile(_c):
            BIN = str(_c)
            break
STD = os.environ.get('FS_STD_DIR') or _first('onshape-std-library-mirror', '../onshape-std-library-mirror')
CORPUS = os.environ.get('FS_CORPUS_DIR') or _first('corpus', '../corpus')
MODELS = os.path.join(CORPUS, 'dcowden-featurescript-fs')
SNAPSHOT = os.path.join(CORPUS, 'std-3132-snapshot')
PULL = os.environ.get('FS_PULL_DIR') or os.path.expanduser('~/Downloads')
RUNS = os.environ.get('FS_RUNS_DIR') or 'runs'
RECORDED_RUNS = os.environ.get('FS_RECORDED_RUNS') or str(ROOT / 'corpus-v4' / 'runs')
STD_INDEX = str(ROOT / 'crates/fs-analysis/data/std_index.json')

# The recorded runs and dumps were made on a machine whose workspace root was this path: the
# repository was a child of it, with the corpus data beside it. Here that data sits inside the
# repository, so the repository root takes the place of the workspace root.
CLOUD_ROOT = '/workspace/fs-linter/'

def local(path):
    """A file path from a recorded run or dump, mapped onto this repository when it was
    recorded under CLOUD_ROOT; any other path is returned unchanged."""
    if not path.startswith(CLOUD_ROOT):
        return path
    rest = path[len(CLOUD_ROOT):]
    if rest.startswith(ROOT.name + '/'):
        rest = rest[len(ROOT.name) + 1:]
    return str(ROOT / rest)
