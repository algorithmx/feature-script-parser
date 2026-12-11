#!/usr/bin/env python3
"""Locate exported FeatureScript Standard Library symbols and their source documentation."""

from __future__ import annotations

import argparse
import os
from dataclasses import dataclass
from pathlib import Path
import re
import sys


DECLARATION = re.compile(r"^export\s+(function|const|enum|type|predicate)\s+([A-Za-z_]\w*)")

# This skill lives at <workspace>/feature-script-parser/.agents/skills/featurescript-cad/scripts.
# The Standard Library copy it reads by default is the mirror in the sibling FS2CAD
# project, so lookups need no --std-root. Override with --std-root, $FS_STD_DIR or
# $FS_STD_CORPUS; an explicit path is used as-is and is not fallen back from.
_SCRIPT_DIR = Path(__file__).resolve().parent
_WORKSPACE = _SCRIPT_DIR.parents[4]
DEFAULT_STD_ROOTS = (
    _WORKSPACE / "FS2CAD" / "onshape-std-library-mirror",
    _WORKSPACE / "FS2CAD",
)


@dataclass(frozen=True)
class Declaration:
    name: str
    kind: str
    path: Path
    relative_path: str
    line: int


def index_library(root: Path) -> tuple[list[Declaration], dict[Path, list[str]]]:
    declarations: list[Declaration] = []
    sources: dict[Path, list[str]] = {}
    for path in sorted(root.rglob("*.fs")):
        try:
            text = path.read_text(encoding="utf-8")
        except (OSError, UnicodeError) as error:
            print(f"warning: cannot read {path}: {error}", file=sys.stderr)
            continue
        lines = text.splitlines()
        sources[path] = lines
        relative = path.relative_to(root).as_posix()
        for index, line in enumerate(lines, 1):
            match = DECLARATION.match(line)
            if match:
                declarations.append(Declaration(match.group(2), match.group(1), path, relative, index))
    return declarations, sources


def documentation_start(lines: list[str], declaration_index: int) -> int:
    """Return zero-based start of the nearest doc block after the previous export."""
    previous_export = -1
    for index in range(declaration_index - 1, -1, -1):
        if lines[index].startswith("export "):
            previous_export = index
            break
    for index in range(declaration_index - 1, previous_export, -1):
        if lines[index].lstrip().startswith("/**"):
            for end in range(index + 1, declaration_index):
                if "*/" in lines[end]:
                    return index
    return declaration_index


def signature_end(lines: list[str], declaration: Declaration) -> int:
    """Return zero-based inclusive end of a declaration signature or enum body."""
    start = declaration.line - 1
    first = lines[start]
    if declaration.kind == "enum":
        depth = 0
        seen_open = False
        for index in range(start, len(lines)):
            depth += lines[index].count("{")
            if "{" in lines[index]:
                seen_open = True
            depth -= lines[index].count("}")
            if seen_open and depth == 0:
                return index
        return start

    if declaration.kind in {"function", "predicate"} or "function" in first:
        for index in range(start, min(start + 12, len(lines))):
            if "{" in lines[index] or ";" in lines[index]:
                return index
        return start

    for index in range(start, min(start + 24, len(lines))):
        if ";" in lines[index]:
            return index
    return start


def print_declaration(declaration: Declaration, sources: dict[Path, list[str]], max_lines: int) -> None:
    lines = sources[declaration.path]
    start_index = declaration.line - 1
    doc_start = documentation_start(lines, start_index)
    end = signature_end(lines, declaration)
    start = min(doc_start, start_index)
    excerpt = lines[start : end + 1]
    print(f"\n--- {declaration.name} ({declaration.kind}) {declaration.relative_path}:{declaration.line} ---")
    if len(excerpt) > max_lines:
        excerpt = excerpt[:max_lines]
        excerpt.append(f"... [truncated to {max_lines} lines; read the cited source file for the remainder]")
    print("\n".join(excerpt))


def resolve_std_root(explicit: str | None, parser: argparse.ArgumentParser) -> Path:
    """Resolve the Standard Library root: an explicit path, then $FS_STD_DIR /
    $FS_STD_CORPUS, then the sibling FS2CAD mirror."""
    if explicit:
        root = Path(explicit).expanduser().resolve()
        if not root.is_dir():
            parser.error(f"Standard Library directory not found: {explicit}")
        return root

    tried: list[str] = []
    for variable in ("FS_STD_DIR", "FS_STD_CORPUS"):
        value = os.environ.get(variable)
        if value:
            tried.append(f"{variable}={value}")
            root = Path(value).expanduser().resolve()
            if root.is_dir():
                return root
    for candidate in DEFAULT_STD_ROOTS:
        tried.append(str(candidate))
        if candidate.is_dir():
            return candidate.resolve()

    parser.error(
        "Standard Library directory not found; pass --std-root (tried: "
        + ", ".join(tried)
        + ")"
    )


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Look up exported symbols in a local Onshape Standard Library mirror."
    )
    parser.add_argument("symbols", nargs="*", help="Exact exported symbol names, including overloads")
    parser.add_argument("--std-root", help="Standard Library mirror to read (default: $FS_STD_DIR/$FS_STD_CORPUS, else the sibling FS2CAD mirror)")
    parser.add_argument("--search", help="Case-insensitive substring search over symbol and module names")
    parser.add_argument("--module", help="Restrict results to a module filename such as geomOperations.fs")
    parser.add_argument("--limit", type=int, default=50, help="Maximum search results (default: 50)")
    parser.add_argument("--max-lines", type=int, default=220, help="Maximum lines per exact lookup (default: 220)")
    args = parser.parse_args()

    if args.search and args.symbols:
        parser.error("use either exact symbols or --search, not both")
    if not args.search and not args.symbols:
        parser.error("provide at least one symbol or --search")
    if args.limit < 1 or args.max_lines < 1:
        parser.error("--limit and --max-lines must be positive")

    root = resolve_std_root(args.std_root, parser)

    declarations, sources = index_library(root)
    if args.module:
        declarations = [item for item in declarations if item.path.name == args.module]

    if args.search:
        needle = args.search.casefold()
        matches = [
            item for item in declarations
            if needle in item.name.casefold() or needle in item.relative_path.casefold()
        ]
        for item in matches[: args.limit]:
            print(f"{item.name}\t{item.kind}\t{item.relative_path}:{item.line}")
        print(f"Search results: {min(len(matches), args.limit)} shown, {len(matches)} total")
        return 0 if matches else 1

    found = 0
    missing = 0
    for symbol in args.symbols:
        matches = [item for item in declarations if item.name == symbol]
        if not matches:
            print(f"Symbol not found: {symbol}", file=sys.stderr)
            missing += 1
            continue
        for item in matches:
            print_declaration(item, sources, args.max_lines)
            found += 1
    print(f"\nExact lookups: {found} declaration(s), {missing} missing symbol(s)")
    return 1 if missing else 0


if __name__ == "__main__":
    raise SystemExit(main())
