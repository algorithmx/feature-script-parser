#!/usr/bin/env python3
"""Reproduce the recorded local verdict (lint 0/0/0, exit 0) with the pre-rule linter.

The B1 and B2 verdicts in ONSHAPE_FALSE_CLEARS.md were observed on 2026-12-10, before the rules
`duplicate-imported-top-level` and `invalid-operation-body-query` existed; both rules entered in
one commit. This script
  1. resolves the parent of that commit and checks that neither rule name occurs in its tree,
  2. exports that tree with `git archive` and builds it into a throwaway target directory,
  3. runs the resulting `fscript check` / `fscript lint` on the pre-fix reconstructions
     (../reconstructed, built by reconstruct_prefix.py), and
  4. writes ../local-linter-prerule.txt and ../local-linter-prerule.json.

The export carries the repository's .cargo/config.toml, whose build.target-dir is the shared
target directory that holds the current linter. CARGO_TARGET_DIR is therefore forced to the
throwaway directory, the directory cargo reports is compared with the repository's before the
build starts, and the current binary's sha256 is recorded before and after.

Run from anywhere (needs cargo):
    python3 -I examples/orca/false-clears/reverification/tools/local_linter_prerule.py
"""
import datetime
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
REVERIFICATION = HERE.parent
REPO = HERE.parents[4]
STD = "onshape-std-library-mirror"
CURRENT = REPO / "target" / "release" / "fscript"
OUT_TXT = REVERIFICATION / "local-linter-prerule.txt"
OUT_JSON = REVERIFICATION / "local-linter-prerule.json"

RULE_COMMIT = "e4337b9"
RULES = ("duplicate-imported-top-level", "invalid-operation-body-query")
INPUTS = [
    "B1-example-07-drafted-enclosure.fs",
    "B2-06-example-06-bolted-flange.fs",
    "B2-08-example-08-p-clip.fs",
    "B2-09-example-09-lofted-gusset.fs",
    "B2-10-example-10-mirrored-bracket.fs",
]


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def git(*args: str) -> str:
    p = subprocess.run(["git", "--no-pager", *args], cwd=REPO, capture_output=True, text=True)
    if p.returncode != 0:
        raise SystemExit(f"git {' '.join(args)} failed: {p.stderr.strip()}")
    return p.stdout


def names_a_rule(tree: str) -> bool:
    """True when either rule name occurs under crates/ in the given tree."""
    cmd = ["git", "--no-pager", "grep", "-q", "-e", RULES[0], "-e", RULES[1], tree, "--", "crates"]
    p = subprocess.run(cmd, cwd=REPO, capture_output=True, text=True)
    if p.returncode not in (0, 1):
        raise SystemExit(f"git grep failed: {p.stderr.strip()}")
    return p.returncode == 0


def describe(commit: str) -> dict:
    return {
        "sha": git("rev-parse", commit).strip(),
        "subject": git("log", "-1", "--format=%h %ad %s", "--date=iso-strict", commit).strip(),
    }


def cargo_target_dir(cwd: Path, env: dict) -> Path:
    cmd = ["cargo", "metadata", "--format-version", "1", "--no-deps"]
    p = subprocess.run(cmd, cwd=cwd, env=env, capture_output=True, text=True)
    if p.returncode != 0:
        raise SystemExit(f"cargo metadata failed in {cwd}: {p.stderr.strip()}")
    return Path(json.loads(p.stdout)["target_directory"]).resolve()


def run(binary: Path, *args: str) -> dict:
    p = subprocess.run([str(binary), *args], cwd=REPO, capture_output=True, text=True)
    return {"exit": p.returncode, "stdout": p.stdout, "stderr": p.stderr}


def summary(stdout: str) -> str:
    m = re.search(r"^1 file\(s\): .*$|^1 files, .*$", stdout, re.M)
    return m.group(0) if m else "(no summary line)"


def main() -> int:
    if not CURRENT.exists():
        raise SystemExit(f"missing {CURRENT}; run: cargo build --release --locked")
    rule_commit, base = describe(RULE_COMMIT), describe(f"{RULE_COMMIT}^")
    present = {"inBase": names_a_rule(base["sha"]), "inRuleCommit": names_a_rule(rule_commit["sha"])}
    if present["inBase"] or not present["inRuleCommit"]:
        raise SystemExit(f"unexpected rule presence: {present}")

    current_before = sha(CURRENT)
    plain_env = dict(os.environ)
    work = Path(tempfile.mkdtemp(prefix="fscript-prerule-"))
    try:
        src, target = work / "src", work / "target"
        src.mkdir()
        archive = work / "tree.tar"
        git("archive", "--format=tar", "-o", str(archive), base["sha"])
        with tarfile.open(archive) as tf:
            tf.extractall(src, filter="data")

        env = dict(os.environ, CARGO_TARGET_DIR=str(target), CARGO_BUILD_TARGET_DIR=str(target))
        if cargo_target_dir(src, env) == cargo_target_dir(REPO, plain_env):
            raise SystemExit("refusing to build: cargo would use the repository's target directory")

        started = datetime.datetime.now(datetime.timezone.utc)
        cmd = ["cargo", "build", "--release", "--locked"]
        p = subprocess.run(cmd, cwd=src, env=env, capture_output=True, text=True)
        seconds = (datetime.datetime.now(datetime.timezone.utc) - started).total_seconds()
        if p.returncode != 0:
            raise SystemExit("cargo build failed:\n" + p.stderr[-4000:])
        old = target / "release" / "fscript"
        build = {
            "tree": "git archive " + base["sha"][:7],
            "command": "CARGO_TARGET_DIR=<throwaway> cargo build --release --locked",
            "seconds": round(seconds, 2),
            "version": run(old, "--version")["stdout"].strip(),
            "binarySha256": sha(old),
            "binaryBytes": old.stat().st_size,
        }

        records = []
        for name in INPUTS:
            path = REVERIFICATION / "reconstructed" / name
            data = path.read_bytes()
            records.append(
                {
                    "case": name.split("-example")[0],
                    "file": str(path.relative_to(REPO)),
                    "sha256": hashlib.sha256(data).hexdigest(),
                    "bytes": len(data),
                    "check": run(old, "check", str(path)),
                    "lint": run(old, "lint", str(path), "--std", STD, "--max-warnings", "0"),
                }
            )
    finally:
        shutil.rmtree(work, ignore_errors=True)
    current_after = sha(CURRENT)

    current = {
        "path": str(CURRENT.relative_to(REPO)),
        "sha256Before": current_before,
        "sha256After": current_after,
        "untouched": current_before == current_after,
    }
    meta = {
        "date": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds"),
        "repo": str(REPO),
        "ruleCommit": rule_commit,
        "baseCommit": base,
        "ruleNameInBaseTree": present["inBase"],
        "ruleNameInRuleCommitTree": present["inRuleCommit"],
        "build": build,
        "currentBinary": current,
        "records": records,
    }
    lines = [
        "Pre-rule linter re-run on the pre-fix B1 / B2 reconstructions",
        "date: " + meta["date"],
        "repo: " + meta["repo"],
        "rule commit (introduces both rules): " + rule_commit["subject"],
        "built tree (parent of the rule commit): " + base["subject"],
        "rule names under crates/ in the built tree: " + ("present" if present["inBase"] else "none"),
        "rule names under crates/ in the rule commit: " + (", ".join(RULES) if present["inRuleCommit"] else "none"),
        "build: %s; %s (%.1f s, throwaway target directory)" % (build["tree"], build["command"], build["seconds"]),
        "binary: %s, sha256 %s, %d bytes" % (build["version"], build["binarySha256"], build["binaryBytes"]),
        "current linter %s: sha256 unchanged by this run: %s" % (current["path"], current["untouched"]),
        "",
        "commands (run from the repository root, with the built binary):",
        "  fscript check <file>",
        "  fscript lint <file> --std %s --max-warnings 0" % STD,
        "",
        "=" * 100,
    ]
    for r in records:
        lines += [
            "### %s  %s" % (r["case"], r["file"]),
            "sha256 %s  bytes %d" % (r["sha256"], r["bytes"]),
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
    OUT_JSON.write_text(json.dumps(meta, indent=1) + "\n", encoding="utf-8")
    for r in records:
        print(
            "%-6s check exit %d | lint exit %d | %s"
            % (r["case"], r["check"]["exit"], r["lint"]["exit"], summary(r["lint"]["stdout"]))
        )
    print("wrote", OUT_TXT.relative_to(REPO), "and", OUT_JSON.relative_to(REPO))
    return 0


if __name__ == "__main__":
    sys.exit(main())
