#!/usr/bin/env python3
"""Rewrite `// expect:` / `// expect-std:` lines of fail fixtures from the
linter's current output (doc-index mode and std mode), honouring `// ignore:`.
Prints the per-file change so every update can be reviewed. Usage:
    tools/update_fixture_expectations.py [fixture.fs ...]   (default: all fail fixtures)
"""
import json, subprocess, sys, pathlib, collections
ROOT = pathlib.Path(__file__).resolve().parent.parent
BIN = ROOT / "target/release/fscript"
# Same candidates as the tests (tests/support/std_dir.rs): inside the repository, or beside it.
STD = next((d for d in (ROOT / "onshape-std-library-mirror", ROOT.parent / "onshape-std-library-mirror") if (d / "geometry.fs").is_file()), None)
if STD is None:
    sys.exit("no Standard Library copy found: clone https://github.com/javawizard/onshape-std-library-mirror "
             "into the repository root (std mode needs it to compute `// expect-std:` lines)")

def lint(path, std):
    args = [str(BIN), "lint", "--format", "json"] + (["--std", str(STD)] if std else ["--no-std"]) + [str(path)]
    out = subprocess.run(args, capture_output=True, text=True).stdout
    return [(d["rule"], d["line"]) for d in json.loads(out)["diagnostics"]]

def update(path, std_only_file):
    for _ in range(4):
        lines = path.read_text().split("\n")
        ignore = {l[len("// ignore: "):].strip() for l in lines if l.startswith("// ignore: ")}
        old = sorted(l for l in lines if l.startswith("// expect: ") or l.startswith("// expect-std: "))
        a = sorted(x for x in lint(path, False) if x[0] not in ignore) if not std_only_file else []
        b = sorted(x for x in lint(path, True) if x[0] not in ignore)
        ca, cb = collections.Counter(a), collections.Counter(b)
        common = ca & cb
        new = [f"// expect: {r} @ {n}" for (r, n) in sorted(common.elements())]
        # std/ fixtures only run in std mode: plain `expect:` there.
        std_tag = "expect" if std_only_file else "expect-std"
        new += [f"// {std_tag}: {r} @ {n}" for (r, n) in sorted((cb - common).elements())]
        if not std_only_file and ca - common:
            print(f"  !! {path.name}: doc-index-only findings {sorted((ca - common).elements())} cannot be expressed")
        if sorted(new) == old:
            return
        first = next((i for i, l in enumerate(lines) if l.startswith("// expect: ") or l.startswith("// expect-std: ")), None)
        if first is None:
            first = next(i for i, l in enumerate(lines) if not l.startswith("//"))
        rest = [l for l in lines if not (l.startswith("// expect: ") or l.startswith("// expect-std: "))]
        k = sum(1 for l in lines[:first] if not (l.startswith("// expect: ") or l.startswith("// expect-std: ")))
        path.write_text("\n".join(rest[:k] + new + rest[k:]))
        o, n = collections.Counter(x.split(" @ ")[0] for x in old), collections.Counter(x.split(" @ ")[0] for x in new)
        if o != n:
            print(f"{path.relative_to(ROOT)}: -{dict(o - n)} +{dict(n - o)}")

files = [pathlib.Path(a).resolve() for a in sys.argv[1:]] or sorted((ROOT / "tests/fixtures/fail").glob("*.fs")) + sorted((ROOT / "tests/fixtures/std/fail").glob("*.fs"))
for f in files:
    update(f, "/std/" in str(f))
