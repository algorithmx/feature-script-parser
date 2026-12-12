#!/usr/bin/env python3
"""Record one linter run for the ORCA STEP-to-FeatureScript conversion.

Every invocation stores a self-contained record under
``examples/orca/linter-logs/<NNN>-<slug>/``:

* ``command.txt``   -- exact argv, working directory, timestamp, std version used
* ``input-<name>``  -- byte-for-byte snapshot of each linted input file
* ``stdout.txt``    -- the linter's stdout verbatim
* ``stderr.txt``    -- the linter's stderr verbatim
* ``exit-code.txt`` -- the process exit status
* ``report.md``     -- the same facts rendered for reading

``INDEX.md`` in the log folder is appended with one line per run. A persistent
``.run_lint.lock`` file in the same folder serializes run-index allocation and
INDEX updates; it is not a run directory and must be left in place.

Usage::

    python3 examples/orca/tools/run_lint.py <slug> [-- <fscript arguments>]

With no ``--`` section it runs the project's default gate::

    lint <module> --std onshape-std-library-mirror --max-warnings 0

The module defaults to ``examples/orca/orca-hand-core.fs``.
"""

import argparse
import contextlib
import datetime
import fcntl
import os
import shutil
import subprocess
import sys

REPO_ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
LOG_ROOT = os.path.join(REPO_ROOT, "examples", "orca", "linter-logs")
DEFAULT_MODULE = os.path.join(REPO_ROOT, "examples", "orca", "orca-hand-core.fs")
DEFAULT_ARGS = ["lint", DEFAULT_MODULE, "--std", "onshape-std-library-mirror", "--max-warnings", "0"]


def find_fscript():
    override = os.environ.get("FS_LINT")
    if override:
        return override
    candidate = os.path.join(REPO_ROOT, "target", "release", "fscript")
    if os.path.isfile(candidate):
        return candidate
    raise SystemExit("fscript not found at target/release/fscript; build it or set FS_LINT")


def next_index():
    os.makedirs(LOG_ROOT, exist_ok=True)
    indices = []
    for name in os.listdir(LOG_ROOT):
        head = name.split("-", 1)[0]
        if head.isdigit():
            indices.append(int(head))
    return (max(indices) + 1) if indices else 1


@contextlib.contextmanager
def log_lock():
    """Serialize index allocation and index updates across linter processes."""
    os.makedirs(LOG_ROOT, exist_ok=True)
    with open(os.path.join(LOG_ROOT, ".run_lint.lock"), "a") as handle:
        fcntl.flock(handle.fileno(), fcntl.LOCK_EX)
        try:
            yield
        finally:
            fcntl.flock(handle.fileno(), fcntl.LOCK_UN)


def snapshot_inputs(args, run_dir):
    """Copy every positional argument that names an existing file into run_dir.

    Snapshots live inside the run directory so each run keeps the exact input
    bytes it saw, even after later edits to the module.
    """
    copies = []
    for arg in args:
        if os.path.isfile(arg):
            base = os.path.basename(arg)
            target = os.path.join(run_dir, "input-" + base)
            shutil.copy2(arg, target)
            with open(arg, "rb") as handle:
                digest = __import__("hashlib").sha256(handle.read()).hexdigest()
            copies.append((base, target, digest, os.path.getsize(arg)))
    return copies


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("slug", help="short hyphenated label for this run, e.g. gear-iteration-3")
    parser.add_argument("args", nargs="*", help="fscript arguments after '--'")
    ns = parser.parse_args()

    argv = ns.args if ns.args else list(DEFAULT_ARGS)
    if argv and argv[0] == "--":
        argv = argv[1:]
    if not argv:
        argv = list(DEFAULT_ARGS)

    fscript = find_fscript()
    with log_lock():
        index = next_index()
        run_dir = os.path.join(LOG_ROOT, f"{index:03d}-{ns.slug}")
        os.makedirs(run_dir, exist_ok=True)

    stamp = datetime.datetime.now().isoformat(timespec="seconds")

    with open(os.path.join(run_dir, "command.txt"), "w") as handle:
        handle.write(f"timestamp: {stamp}\n")
        handle.write(f"working directory: {REPO_ROOT}\n")
        handle.write(f"fscript: {fscript}\n")
        handle.write("argv:\n")
        for item in argv:
            handle.write(f"  {item}\n")

    inputs = snapshot_inputs(argv, run_dir)
    proc = subprocess.run([fscript, *argv], cwd=REPO_ROOT, capture_output=True, text=True)
    with open(os.path.join(run_dir, "stdout.txt"), "w") as handle:
        handle.write(proc.stdout)
    with open(os.path.join(run_dir, "stderr.txt"), "w") as handle:
        handle.write(proc.stderr)
    with open(os.path.join(run_dir, "exit-code.txt"), "w") as handle:
        handle.write(f"{proc.returncode}\n")

    summary = "\n".join(line for line in proc.stdout.splitlines() if "file(s):" in line or "files," in line)
    report = [
        f"# Run {index:03d} - {ns.slug}",
        "",
        f"- **Timestamp:** {stamp}",
        f"- **Command:** `{' '.join(argv)}`",
        f"- **Working directory:** `{REPO_ROOT}`",
        f"- **Exit code:** {proc.returncode}",
        "",
        "## Input snapshots",
        "",
    ]
    if inputs:
        for base, _target, digest, size in inputs:
            report.append(f"- `{base}` - sha256 `{digest}`, {size} bytes")
    else:
        report.append("- none")
    report += ["", "## Linter output", "", "```text", summary.rstrip() or "(no summary lines)", "```", ""]
    with open(os.path.join(run_dir, "report.md"), "w") as handle:
        handle.write("\n".join(report))

    index_path = os.path.join(LOG_ROOT, "INDEX.md")
    header = (
        "# Linter run log - ORCA STEP-to-FeatureScript conversion\n\n"
        "One row per recorded `fscript` invocation. Each run directory holds the\n"
        "exact command, a snapshot of every input file, and the verbatim output.\n\n"
        "| # | slug | exit | summary |\n|---:|---|---:|---|\n"
    )
    with log_lock():
        if not os.path.exists(index_path):
            with open(index_path, "w") as handle:
                handle.write(header)
        first = summary.splitlines()[0] if summary else "(no output)"
        with open(index_path, "a") as handle:
            handle.write(f"| {index:03d} | [{ns.slug}]({index:03d}-{ns.slug}/report.md) | {proc.returncode} | {first} |\n")

    print(f"run {index:03d}-{ns.slug} -> exit {proc.returncode}")
    print(summary)
    return 0


if __name__ == "__main__":
    sys.exit(main())
