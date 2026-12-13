---
name: featurescript-cad
description: Write, review, debug, and refactor correct, effective, elegant Onshape FeatureScript for parametric CAD modeling, from simple custom features to advanced multi-operation and pattern-aware features. Use for FeatureScript (.fs), Feature Studios, Part Studio build functions, dialogs and preconditions, Context/Id/Query design, sketches, solids and surfaces, Loft/Sweep/Extrude/Revolve, booleans, feature patterns, manipulators, editing logic, subfeature status, compatibility, derived geometry, custom tables, or regeneration errors. Emphasizes current Standard Library source, robust queries and IDs, explicit units, clean architecture, performance, and live Onshape verification.
---

# FeatureScript CAD

## Non-negotiables

- Treat the target Feature Studio's generated header, imported versions, autocomplete, and current Onshape Standard Library as authoritative. Never invent a version number, function signature, enum value, or definition-map field.
- Preserve an existing module's `FeatureScript` and `import` headers. When no header is supplied, return definitions suitable for insertion below the generated imports; do not fabricate a standalone module header. Ask for the current header if a standalone `.fs` module is required.
- Never claim code compiles, regenerates, or was tested in Onshape unless that actually occurred. Distinguish static review from live verification.
- Preserve exported feature constant names after use. Also preserve existing parameter keys and operation IDs unless deliberately migrating compatibility.
- Prefer the smallest readable model that captures design intent. Do not reproduce the orchestration of Onshape's full Extrude feature when a primitive or one operation suffices.

## Load references deliberately

- Read [references/language-ui.md](references/language-ui.md) for syntax, units, enums, parameters, defaults, dialogs, and editing logic.
- Read [references/modeling.md](references/modeling.md) for Context, IDs, queries, sketches, operations, booleans, cleanup, transforms, and patterns.
- Read [references/examples.md](references/examples.md) when a complete introductory example would help; adapt rather than blindly copying.
- Read [references/advanced-architecture.md](references/advanced-architecture.md) for subfeatures, standard boolean post-processing, per-entity operations, nested patterns, interactive callbacks, compatibility, attributes, and derived contexts.
- Read [references/advanced-geometry.md](references/advanced-geometry.md) for Loft, Sweep, Revolve, surfaces, direct editing, transforms, copied geometry, evaluation-driven validation, mesh, and sheet metal.
- Read [references/advanced-examples.md](references/advanced-examples.md) for complete pattern-aware, delegated-pattern, partial-failure, and manipulator-driven implementations.
- Read [references/stdlib-source-guide.md](references/stdlib-source-guide.md) whenever an API is unfamiliar or a Standard Library feature is the closest implementation model.
- Read [references/verification.md](references/verification.md) before finalizing nontrivial code and whenever debugging.

## Create or modify a feature

1. **Define the modeling contract.** Identify the output geometry, placement references, dialog inputs and defaults, units, new/add/remove/intersect behavior, temporary bodies, and expected edge cases. Ask only when an ambiguity changes the geometry or interface; otherwise state concise assumptions.
2. **Preserve compatibility when editing.** Inspect the existing header, exported names, precondition fields, IDs, queries, and downstream references. Make the minimal coherent change rather than rewriting working orchestration.
3. **Verify every uncertain API and find the nearest implementation.** Check the target Feature Studio's autocomplete/hover documentation and current Standard Library source. For complex features, inspect the low-level operation, its high-level caller, and post-processing in the mirror. Prefer delegation when the Standard Library already implements the required orchestration.
4. **Design the dialog and data.** Give parameters readable names and appropriate bounds. Use exported enums plus lookup maps for discrete standards. Keep stored table quantities unit-correct. Remember that selection filters and `MaxNumberOfPicks` are client-side conveniences, not regeneration-time guarantees.
5. **Design the regeneration in layers.** Compute pure geometry first, then evaluate references, then mutate the `Context`. Pass queries unevaluated unless counting, validating, sorting, or iterating. Give every operation a unique hierarchical child ID and preserve contiguous creation history. Use `forEachEntity` for stable per-entity work and propagate subfeature status when delegating.
6. **Control side effects.** Scope booleans explicitly, remove temporary sketches/sheets/tools that are not consumed, and add `getRemainderPatternTransform` plus result transformation or `applyPattern` when feature-pattern support is required.
7. **Fail usefully.** Validate runtime query counts and geometric preconditions. Throw `regenError` with the faulty parameter keys or entities. Catch only errors intentionally handled; keep `try silent` narrow.
8. **Implement in small slices.** Prefer `const`, pure helpers, descriptive names, and comments that explain geometric intent or non-obvious robustness decisions. Deliver complete code without `TODO`, ellipses, fake fields, or pseudocode in executable blocks.
9. **Verify and report honestly.** Run the linter on the file (`fscript check`, then `fscript lint`), then Onshape static analysis, commit, monitored regeneration, and the test matrix in the verification reference. State exactly which levels were completed.

## Choose the modeling level

- Use a primitive such as `fCuboid` or `fCylinder` when it directly represents the desired solid.
- Use an `op*` operation for precise control over one kernel operation and its definition map.
- Use a high-level feature or subfeature when its existing orchestration—draft, boolean scope, manipulators, status propagation—is actually needed.
- Use an `ev*` evaluation to measure or derive geometry; use a `q*` function to describe selection. Do not treat geometry values such as `Plane` or `Vector` as topological entities.

## Verify with the linter

This repository builds the FeatureScript parser and linter, `fscript`. It is the deep
correctness gate — parse, error recovery, semantic analysis, severities and wording
calibrated against Onshape 3132 — and it supersedes any text-only sanity script.

```bash
cargo build --release --locked          # from the feature-script-parser repository
./target/release/fscript --version      # fscript 0.1.0
```

| Command | Use |
|---|---|
| `fscript check <paths>` | Syntax/conformance diagnostics only (fastest) |
| `fscript lint <paths>` | Syntax **and** semantic analysis — the default gate |

`check` accepts no `--std`, `--import-map`, `--max-warnings`, `--timeout`,
`--eval-budget` or `--max-file-size`; those are `lint`-only.

```
fscript lint <path>... [--format text|json|sarif] [--config <file.json>]
    [--allow <rule>] [--info <rule>] [--warn <rule>] [--deny <rule>]
    [--std <dir> | --no-std] [--import-map <map.json>] [--max-warnings <n>]
    [--timeout <seconds>] [--eval-budget <steps>] [--max-file-size <bytes>]
```

**Exit status.** `0` nothing found (warnings within `--max-warnings`); `1` any
error-severity finding, an unreadable path, or more warnings than allowed; `2` the
invocation failed (bad flag, malformed config). A missing input path is `1`, a bad flag
is `2`.

**Output.** text (`file:line:col: severity[rule]: message`, source line, caret, doc
link); JSON `fs-lint/1` (`lint`) or `fs-check/1` (`check`), a stable schema; SARIF
2.1.0 for code-scanning feeds. In JSON always read `file_errors` and `truncated_files` —
their absence is not a clean bill of health.

**Best precision.**

1. Pass `--std <dir>` matching the target FeatureScript version; `--no-std` forces
   documentation-index mode. Auto-detection uses `$FS_STD_DIR`/`$FS_STD_CORPUS`, the
   linted file's own directory, then an ancestor holding `onshape-std-library-mirror`
   (or `feature_script_std`, `onshape-std-library`, `std-*`).
2. Pass `--import-map <map.json>` when studios import other Feature Studios; unresolved
   imports relax unknown-name reporting.
3. Keep the `FeatureScript <n>;` header accurate; severities are version-aware.
4. Tune severity with `--allow/--info/--warn/--deny` or `.fslint.json`
   (`{"rules":{"unused-variable":"allow"},"std_dir":"...","import_map":"..."}`).
   Command-line flags override the config file, which overrides registry defaults.
5. Bound hostile input with `--timeout`, `--eval-budget` and `--max-file-size`
   (default 16 MiB).

Discover rules with `fscript rules --json` (id, category, basis, tier, documentation URL,
Onshape evidence, behaviour flags); rule ids in messages are stable identifiers.

**Scope & pitfalls.** `fscript` is an offline, self-contained, kernel-free examiner (Tier 1 static
compiler parity + Tier 2 decidable runtime contracts and pure-2D profile checks). It does **not**
simulate 3D B-rep topology (e.g. non-manifold booleans or Parasolid loft healing) — check `coverage`
in `fs-lint/1` JSON (`unverified_kernel_ops`, `opaque_operation_helpers`), and never treat a local
OCCT mirror pass as equivalent to Onshape/Parasolid loft or boolean validation. `check` does not
run semantic rules; never compare a `--no-std` run with a `--std` run; files with syntax errors
still get semantic analysis of the recovered tree; exit `0` can still contain warnings
(`--max-warnings 0` for strict gating).

The linter does not check process hygiene — leftover `TODO`/`FIXME` markers, invalid
operation-ID literals, a missing `"Feature Type Name"` annotation, or stray
`debug`/`println` calls. Review for those explicitly before delivery.

## Look up Standard Library APIs

`stdlib_lookup.py` reads the sibling `FS2CAD` project's `onshape-std-library-mirror` by
default:

```bash
python3 scripts/stdlib_lookup.py opLoft opSweep qCreatedBy
python3 scripts/stdlib_lookup.py --search remainderpattern
```

Override the default with `--std-root <dir>`, `$FS_STD_DIR` or `$FS_STD_CORPUS`.

Read the cited source for relevant control flow and high-level orchestration. Do not paste the mirror's `✨` placeholders or assume its revision matches the target Feature Studio.

## Deliver

Provide the code first or as the dominant content. Add only:

- assumptions or compatibility notes that affect use;
- the target insertion point when no module header was supplied;
- verification status and, if live testing was unavailable, the shortest Onshape test procedure;
- any manufacturing limitation, such as a plain bore being used instead of a modeled thread.
