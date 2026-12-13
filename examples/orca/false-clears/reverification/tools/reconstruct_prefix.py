#!/usr/bin/env python3
"""Rebuild the pre-fix B1 / B2 sources from the post-fix files in this bundle.

The pre-fix bytes of the example-round cases were not preserved
(ONSHAPE_FALSE_CLEARS.md section 2, "Caveats"). Each output is the post-fix source with
exactly one documented fix reverted. Every substitution is asserted to match its expected
number of times, so the reconstruction is mechanical: nothing is hand-edited.

Run from anywhere:
    python3 -I examples/orca/false-clears/reverification/tools/reconstruct_prefix.py
"""
import hashlib
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
CASES = HERE.parent.parent / "cases"
OUT = HERE.parent / "reconstructed"

# (case id, post-fix source, output name, [(pattern, replacement, expected count)])
JOBS = [
    (
        "B1",
        CASES / "B1-imported-symbol-collision" / "example-07-drafted-enclosure.fs",
        "B1-example-07-drafted-enclosure.fs",
        # note-example-07: `const LENGTH_BOUNDS = { ... } as LengthBoundSpec;`
        [(r"\bENCLOSURE_LENGTH_BOUNDS\b", "LENGTH_BOUNDS", None)],
    ),
    (
        "B2-06",
        CASES / "B2-tools-only-union-target" / "sources" / "example-06-bolted-flange.fs",
        "B2-06-example-06-bolted-flange.fs",
        [
            (
                r"const fusedBody = qCreatedBy\(flangeId, EntityType\.BODY\);",
                'const fusedBody = qCreatedBy(id + "fuse", EntityType.BODY);',
                1,
            )
        ],
    ),
    (
        "B2-08",
        CASES / "B2-tools-only-union-target" / "sources" / "example-08-p-clip.fs",
        "B2-08-example-08-p-clip.fs",
        [
            (
                r'"targets" : qCreatedBy\(id \+ "band", EntityType\.BODY\)',
                '"targets" : qCreatedBy(id + "merge", EntityType.BODY)',
                1,
            )
        ],
    ),
    (
        "B2-09",
        CASES / "B2-tools-only-union-target" / "sources" / "example-09-lofted-gusset.fs",
        "B2-09-example-09-lofted-gusset.fs",
        [
            (
                r'"targets" : qCreatedBy\(id \+ "base", EntityType\.BODY\)',
                '"targets" : qCreatedBy(id + "fuse", EntityType.BODY)',
                1,
            )
        ],
    ),
    (
        "B2-10",
        CASES / "B2-tools-only-union-target" / "sources" / "example-10-mirrored-bracket.fs",
        "B2-10-example-10-mirrored-bracket.fs",
        [
            (
                r'"targets" : qCreatedBy\(extrudeId, EntityType\.BODY\)',
                '"targets" : qCreatedBy(fusedId, EntityType.BODY)',
                1,
            )
        ],
    ),
]


def sha(b: bytes) -> str:
    return hashlib.sha256(b).hexdigest()


def main() -> int:
    OUT.mkdir(parents=True, exist_ok=True)
    print("case   substitutions  post-fix sha256 (16)  reconstructed sha256 (16)  output")
    for case, src, name, subs in JOBS:
        text = src.read_text(encoding="utf-8")
        n_total = 0
        for pattern, repl, expected in subs:
            text, n = re.subn(pattern, repl, text)
            if expected is None:
                expected = n  # B1: every use of the renamed constant; the count is reported
            if n == 0 or n != expected:
                print(f"{case}: substitution {pattern!r} matched {n} times, expected {expected}", file=sys.stderr)
                return 1
            n_total += n
        out = OUT / name
        out.write_text(text, encoding="utf-8")
        print(f"{case:6} {n_total:13}  {sha(src.read_bytes())[:16]}  {sha(out.read_bytes())[:16]}  {out.name}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
