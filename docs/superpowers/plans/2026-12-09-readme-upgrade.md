# README Upgrade Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace `README.md` with a layered public landing page (showcase → onboarding → reference) for `algorithmx/feature-script-parser`.

**Architecture:** One Markdown file. Hero/badges, quick-start, capabilities/stats, architecture diagram, CLI + real example session, condensed reference sections, documentation hub. Deep detail is trimmed and linked into `docs/`.

**Tech Stack:** Markdown, Mermaid, shields.io badges, GitHub-flavored rendering. No code changes.

## Global Constraints

* Canonical repo: `https://github.com/algorithmx/feature-script-parser`.
* Every number must match its cited source; no invented benchmarks.
* Every internal link must resolve to an existing file.
* Tone: precise engineering; no marketing superlatives.
* Scope: `README.md` only. Do not edit `Cargo.toml`, `docs/*`, or source.

---

### Task 1: Assemble verified content

**Files:**
- Read: `README.md`, `docs/RULES.md`, `docs/GATES.md`, `docs/ARCHITECTURE.md`, `CHANGELOG.md`
- Create: `README.md` (rewrite)

**Interfaces:**
- Consumes: rule count (111), test count (192), corpus/mutation figures, captured CLI output.
- Produces: the new `README.md`.

- [ ] **Step 1: Capture real CLI output**

Run from repo root (binary rebuilt from current `master`):

```bash
cargo build --release --locked
./target/release/fscript --version
./target/release/fscript lint tests/fixtures/fail/missing_header.fs; echo "exit=$?"
./target/release/fscript lint tests/fixtures/pass/slot.fs; echo "exit=$?"
./target/release/fscript lint tests/fixtures/fail/missing_header.fs --format json
./target/release/fscript lint tests/fixtures/fail/missing_header.fs --format sarif | head -c 1200
./target/release/fscript rules --json | python3 -c 'import sys,json;print(len(json.load(sys.stdin)))'
```

Expected: `fscript 0.1.0`; the two text reports shown above; `111`.

- [ ] **Step 2: Write the README**

Sections in order: title+badges; overview; at-a-glance stats; quick start; example session; architecture (Mermaid + crate table); CLI reference; language coverage; calibration; limits; testing/gates; layout; documentation hub; library usage; contributing + license. See the approved spec for the outline.

- [ ] **Step 3: Verify rendering and links**

```bash
grep -oE '\]\(([^)]+)\)' README.md | sed -E 's/.*\((.*)\)/\1/' | grep -vE '^(https?:|mailto:|#)' | while read -r p; do [ -e "$p" ] || echo "BROKEN: $p"; done
```

Expected: no `BROKEN:` lines. Confirm every heading anchor in the TOC matches a heading.

- [ ] **Step 4: Confirm facts and figures**

Recheck each stats-table value against its source line; confirm the example session blocks are byte-for-byte the captured output.

- [ ] **Step 5: Commit (only if the user asks)**

```bash
git add README.md
git commit -m "README: rebuild as a layered landing page"
```

---

## Self-review

* Spec coverage: all 15 outline sections mapped to Step 2; the four visuals are placed (badges §1, stats §3, example §5, diagram §6).
* Placeholders: none.
* Consistency: repo URL, rule count, and schema names (`fs-lint/1`, `fs-check/1`) used consistently.
