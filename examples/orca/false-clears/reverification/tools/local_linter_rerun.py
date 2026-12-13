#!/usr/bin/env python3
"""Re-run the local linter on every recorded false all-clear and write the record.

Inputs, all inside this bundle:
  * A1-A5  cases/<case>/source-orca-fingers.fs      exact bytes that produced the verdicts
  * B1/B2  reconstructed/*.fs                        pre-fix reconstructions (reconstruct_prefix.py)

For each input the record carries sha256, bytes, the header version, the `fscript check`
and `fscript lint` stdout and exit codes, and the linter build (version, binary mtime,
git HEAD). Output: ../local-linter-rerun.txt and ../local-linter-rerun.json.

Run from the repository root:
    cargo build --release --locked
    python3 -I examples/orca/false-clears/reverification/tools/local_linter_rerun.py
"""
import datetime
import hashlib
import json
import re
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
BUNDLE = HERE.parent.parent
REPO = BUNDLE.parents[2]
FSCRIPT = REPO / "target" / "release" / "fscript"
STD = "onshape-std-library-mirror"
OUT_TXT = HERE.parent / "local-linter-rerun.txt"
OUT_JSON = HERE.parent / "local-linter-rerun.json"

# sha256 the report documents for the exact-byte snapshots (ONSHAPE_FALSE_CLEARS.md section 5)
EXPECTED = {
    "A1": "c50b2080606a752f16720ceca12a48ad84836f719315d9588f222a2bab847545",
    "A2": "9f0cea96e5abba2e941751f42e74354ca582fedfbc4c027e5fb5969840d69c32",
    "A3": "14c46c08655ba66f2feb517b0df73c8b4546c5707b320296b2cf85b4807cbf94",
    "A4": "4af4371b6630b30bf8b468981e004bf02d092ca3c4de2b25216bd171d3f82a39",
    "A5": "4dbd7a207df389d502891ce5b36c23f4a030e4a702785eab8bcc69c39088f690",
}

INPUTS = [(f"A{i}", BUNDLE / "cases" / d / "source-orca-fingers.fs") for i, d in enumerate(
    [
        "A1-unitless-zero-vector",
        "A2-thumb-loft-failures",
        "A3-metacarpal-persistent-loft",
        "A4-trapezial-cavity-island",
        "A5-non-manifold-boolean",
    ],
    start=1,
)] + [
    ("B1", HERE.parent / "reconstructed" / "B1-example-07-drafted-enclosure.fs"),
    ("B2-06", HERE.parent / "reconstructed" / "B2-06-example-06-bolted-flange.fs"),
    ("B2-08", HERE.parent / "reconstructed" / "B2-08-example-08-p-clip.fs"),
    ("B2-09", HERE.parent / "reconstructed" / "B2-09-example-09-lofted-gusset.fs"),
    ("B2-10", HERE.parent / "reconstructed" / "B2-10-example-10-mirrored-bracket.fs"),
]


def run(cmd: list[str]) -> dict:
    p = subprocess.run(cmd, cwd=REPO, capture_output=True, text=True)
    return {"cmd": cmd, "stdout": p.stdout, "stderr": p.stderr, "exit": p.returncode}


def git(*args: str) -> str:
    return subprocess.run(["git", "--no-pager", *args], cwd=REPO, capture_output=True, text=True).stdout.strip()


def summary(stdout: str) -> str:
    m = re.search(r"^1 file\(s\): .*$|^1 files, .*$", stdout, re.M)
    return m.group(0) if m else "(no summary line)"


def main() -> int:
    if not FSCRIPT.exists():
        print(f"missing {FSCRIPT}; run: cargo build --release --locked", file=sys.stderr)
        return 2
    newer = git("ls-files", "crates") and [
        p for p in git("ls-files", "crates").splitlines()
        if (REPO / p).exists() and (REPO / p).stat().st_mtime > FSCRIPT.stat().st_mtime
    ]
    build = {
        "fscript": str(FSCRIPT.relative_to(REPO)),
        "version": run([str(FSCRIPT), "--version"])["stdout"].strip(),
        "binaryMtime": datetime.datetime.fromtimestamp(FSCRIPT.stat().st_mtime, datetime.timezone.utc).isoformat(timespec="seconds"),
        "gitHead": git("log", "-1", "--format=%h %s"),
        "trackedSourcesNewerThanBinary": newer,
    }
    records = []
    for case, path in INPUTS:
        data = path.read_bytes()
        text = data.decode("utf-8")
        m = re.match(r"FeatureScript (\d+);", text)
        chk = run([str(FSCRIPT), "check", str(path)])
        lint = run([str(FSCRIPT), "lint", str(path), "--std", STD, "--max-warnings", "0"])
        records.append(
            {
                "case": case,
                "file": str(path.relative_to(REPO)),
                "sha256": hashlib.sha256(data).hexdigest(),
                "matchesDocumentedSha256": (hashlib.sha256(data).hexdigest() == EXPECTED[case]) if case in EXPECTED else None,
                "bytes": len(data),
                "headerVersion": int(m.group(1)) if m else None,
                "check": {"exit": chk["exit"], "stdout": chk["stdout"], "stderr": chk["stderr"]},
                "lint": {"exit": lint["exit"], "stdout": lint["stdout"], "stderr": lint["stderr"]},
            }
        )

    lines = [
        "Local linter re-run on the recorded false all-clears",
        "date: " + datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds"),
        "repo: " + str(REPO),
        "linter: %s (%s), binary mtime %s" % (build["fscript"], build["version"], build["binaryMtime"]),
        "git HEAD: " + build["gitHead"],
        "tracked sources newer than the binary: %s" % (build["trackedSourcesNewerThanBinary"] or "none"),
        "",
        "commands (run from the repository root):",
        "  fscript check <file>",
        "  fscript lint <file> --std %s --max-warnings 0" % STD,
        "",
        "=" * 100,
    ]
    for r in records:
        lines += [
            "### %s  %s" % (r["case"], r["file"]),
            "sha256 %s  bytes %d  header FeatureScript %s;  documented-sha match: %s"
            % (r["sha256"], r["bytes"], r["headerVersion"], r["matchesDocumentedSha256"]),
            "",
            "$ fscript check %s" % r["file"],
            r["check"]["stdout"].rstrip(),
            "EXIT=%d" % r["check"]["exit"],
            "",
            "$ fscript lint %s --std %s --max-warnings 0" % (r["file"], STD),
            r["lint"]["stdout"].rstrip(),
            "EXIT=%d" % r["lint"]["exit"],
            "",
            "-" * 100,
        ]
    OUT_TXT.write_text("\n".join(lines) + "\n", encoding="utf-8")
    OUT_JSON.write_text(json.dumps({"build": build, "records": records}, indent=1) + "\n", encoding="utf-8")
    for r in records:
        print("%-6s check exit %d | lint exit %d | %s" % (r["case"], r["check"]["exit"], r["lint"]["exit"], summary(r["lint"]["stdout"])))
    print("wrote", OUT_TXT.relative_to(REPO), "and", OUT_JSON.relative_to(REPO))
    return 0


if __name__ == "__main__":
    sys.exit(main())
