# Investigation Report: Root Causes of the Recorded Onshape False All-Clears

**Date:** 2026-12-13
**Scope:** Code-level root-cause analysis of the seven cases recorded in
[`examples/orca/false-clears/ONSHAPE_FALSE_CLEARS.md`](false-clears/ONSHAPE_FALSE_CLEARS.md)
(B1, B2, A1, A2, A3, A4, A5), plus a check of the rejected items in its §4. Read-only
investigation against repository HEAD `9cdef11` using the already-built
`target/release/fscript` 0.1.0; no source code or tests were modified.

---

## 1. Objective

For each issue recorded in `ONSHAPE_FALSE_CLEARS.md`, determine *why* the local parser/linter
(`fscript check` / `fscript lint`) failed to report what the real Onshape cloud reported:

1. Which analysis pass (or missing analysis) was responsible in the current codebase.
2. Whether the gap is a parser/scope/model defect, a deliberately conservative static-analysis
   boundary, or an undecidable geometric-kernel/runtime failure.
3. For the two cases already remediated in source (B1, B2), why the new rules catch them and
   where their remaining boundaries sit.

The recorded evidence in `ONSHAPE_FALSE_CLEARS.md` is accurate on the observed behavior; this
report adds the precise code paths underneath each verdict.

## 2. Methodology

- Read the case register (`ONSHAPE_FALSE_CLEARS.md`), the bundle layout
  (`examples/orca/false-clears/README.md`), and the ORCA
  [`integration-report.json`](fingers/integration-report.json).
- Re-ran `./target/release/fscript lint <file> --std onshape-std-library-mirror --max-warnings 0`
  on all five exact-byte A1–A5 snapshots and all five reconstructed pre-fix B1/B2 sources
  (full outputs in §8). A1–A5 still exit 0 with `0/0/0`; B1 and B2-06/08/09/10 exit 1.
- Traced the analyzer pipeline in `crates/fs-analysis/src/lib.rs`, `model.rs`, `scope/calls.rs`,
  `operations.rs`, `eval.rs`, and the interpreter in `crates/fs-interp/src/`.
- Cross-checked the Standard Library sources in `onshape-std-library-mirror/` (`common.fs`,
  `valueBounds.fs`, `vector.fs`, `units.fs`) and the exact offending lines in the persisted
  A1–A5 snapshots.
- Compared against `docs/EXAMPLE_ROUND_ROOT_CAUSES.md` (RC-9, RC-10). Note that RC-10 describes
  the pre-remediation analyzer (five passes, no operation pass); the current tree has six passes,
  including `operations::check`.

## 3. Key Findings

### 3.0 Summary matrix

| Case | Onshape phase that objected | Linter status today | Root cause class |
|---|---|---|---|
| **B1** | Static compile (`Duplicate top level symbol name 'LENGTH_BOUNDS'`) | **Fixed** (`error[duplicate-imported-top-level]`) | Local-only namespace universe; fixed by comparing top-level `const`s against `std_scope` |
| **B2** | Regeneration (`@opBoolean: CANNOT_RESOLVE_ENTITIES`) | **Fixed for literal ids** (`warning[invalid-operation-body-query]`) | Missing operation/body provenance pass; fixed by `operations.rs`, helper/conditional/pattern ids remain unknown |
| **A1** | Regeneration (`Can not add number and ValueWithUnits (map)`) | **Open** (exit 0) | Untyped `vector(x, y, z)` overload + no expression-level unit/dimension inference; interpreter only evaluates call-free `as T` sites |
| **A2** | Regeneration (`LOFT_INVALID`, `LOFT_DIRECTION_ERROR`, `LOFT_FAILED`) | **Open** (exit 0) | Kernel-level profile validity (self-intersection, winding/start-vertex order, coincident-face pairwise lofts); no geometric evaluator |
| **A3** | Regeneration (`LOFT_INVALID`) | **Open** (exit 0) | Kernel-level multi-station transition failure in the pairwise-span loft chain, even after CCW winding normalization |
| **A4** | Regeneration (`LOFT_FAILED`) | **Open** (exit 0) | Kernel-level cavity loft failure caused by a disconnected section island at `z = 9.0` |
| **A5** | Regeneration (`BOOLEAN_NON_MANIFOLD_RESULT`) | **Open** (exit 0) | Kernel-level 3D topology (non-manifold boolean result of scaled cavity subtraction); statically undecidable in general |

### 3.1 B1 — Local constant redeclares an imported Standard Library symbol

**Evidence:**
- Import and re-export chain:
  - `examples/orca/false-clears/reverification/reconstructed/B1-example-07-drafted-enclosure.fs:2,21`
    imports `onshape/std/common.fs` unqualified and declares `const LENGTH_BOUNDS = ...`.
  - `onshape-std-library-mirror/common.fs:32-33` re-exports `units.fs` and `valueBounds.fs`.
  - `onshape-std-library-mirror/valueBounds.fs:266` declares `export const LENGTH_BOUNDS` (live
    3132 places it at `265:14`).
- Original miss (RC-9): before remediation, `duplicate-top-level` only iterated
  `model.globals` (declarations in the linted file). Imported symbols live in a separate
  universe (`std_scope`), so nothing compared the two.
- Current remediation: `crates/fs-analysis/src/model.rs:740-744`:
  ```rust
  if model.std_scope.as_ref().is_some_and(|scope| scope.contains_key(name)) {
      for g in gs.iter().filter(|g| g.kind == GKind::Const && !feature_spans.contains(&(g.span.start, g.span.end))) {
          out.push(Finding::new("duplicate-imported-top-level", g.span, format!("Duplicate top level symbol name '{name}'")));
      }
  }
  ```
  `std_scope` is populated only for *unqualified* imports — std imports at `model.rs:203-219`
  and resolved Feature Studio imports at `model.rs:220-237`. Namespaced imports populate
  `namespaces` / `ns_scopes` (`model.rs:179-202`) instead, so `Std::LENGTH_BOUNDS` does not
  falsely collide with a local `LENGTH_BOUNDS`.

**Root-cause interpretation:** This was a genuine static-model omission, not a runtime issue.
The fix is correctly scoped to non-feature top-level `const` declarations colliding with visible
unqualified exports. Functions, operators, enums, types, and `defineFeature` constants
(`feature_spans`, e.g. `extendSurface`) are deliberately excluded because existing Onshape 3132
fixtures show those coexist silently via overloading or feature-name shadowing (`rules.rs:234`,
tested in `crates/fscript/tests/example_round/batches_2_3.rs:218-235`).

### 3.2 B2 — `qCreatedBy` targets a tools-only `UNION` operation id

**Evidence:**
- A tools-only `opBoolean` `UNION` (`keepTools` / `makeSolid` absent or false) creates no body
  under its own operation id; it preserves the earliest tool body's identity. Targeting
  `qCreatedBy(id + "fuse", EntityType.BODY)` therefore resolves to zero entities at regeneration.
- Current remediation in `crates/fs-analysis/src/operations.rs`:
  - `record_call` (`operations.rs:642-651`) classifies a tools-only `UNION` as
    `ProducerKind::Union` (vs `Body` or `Opaque`).
  - `check_query` (`operations.rs:1335-1347`) emits `invalid-operation-body-query` when a
    `qCreatedBy(..., EntityType.BODY)` targets a `ProducerKind::Union` with no non-union child
    operation (`has_non_union_descendant`).
  - `boolean-union-tools` (`operations.rs:1253-1286`) checks the inverse relation: a `UNION`
    target whose creator is absent from `tools` when grouping is off.
- Confirmed first-hand: the four reconstructed sources now exit 1 with
  `warning[invalid-operation-body-query]` at 06:216:27, 08:213:29, 09:214:29, 10:201:29.

**Remaining root cause for the ORCA residual gap (`verification_gaps`):**
The provenance analysis is *intraprocedural and literal-only*:
1. `eval_val_depth` (`operations.rs:420-447`) returns `StaticVal::Unknown` for any call to a
   user-defined function. Thus `const bodyId = THUMB_loft(...)` or `INDEX_loft(...)` loses the
   link between the returned `spanIds[0]` and the union helper's child operations.
2. Non-std calls taking `(context, id, ...)` are recorded as `ProducerKind::Opaque` under an
   `OpaquePrefix` (`operations.rs:720-726`). The collector never maps call-site arguments back to
   the helper's `targetId` / `toolIds` parameters.
3. Inside a helper function itself, `check_query` skips unknown producer ids when
   `!is_feature_root` (`operations.rs:1349`), so a `qCreatedBy(targetId, ...)` inside
   `THUMB_subtractBodies` is not cross-checked against the caller's bodies.
4. Conditional or pattern-derived producers join to `ProducerKind::Opaque` (`operations.rs:26-33`),
   which `check_query` treats as safe (`operations.rs:1360`).

This explains why the ORCA `verification_gaps` entry ("tools-only UNION attribution for loft
helpers") remains open even though B2 is closed.

### 3.3 A1 — Unitless zero mixed with `Length` inside `vector(...)`

**Evidence:**
- Offending call: `examples/orca/false-clears/cases/A1-unitless-zero-vector/source-orca-fingers.fs:330,337`
  passes `vector(0, y0, 0)` and `vector(0, 0, z0)` as the `origin` of `INDEX_extrude`, which
  evaluates `plane(origin + offset, ...)` at line 314.
- Why the Standard Library accepts it statically:
  - `onshape-std-library-mirror/vector.fs:53-56`:
    `export function vector(x, y, z) returns Vector { return [x, y, z] as Vector; }`.
    Parameters `x, y, z` carry **no `is` constraints**.
  - `vector.fs:24-28`: `canBeVector` checks only `value is array` and `@size(value) > 0`. Even a
    lint-time `typecheck` of `[0, y0, 0] as Vector` would return `true`.
- Why Onshape throws at regeneration: `vector.fs:163-172` overloads `operator+(Vector, Vector)`
  as element-wise `vector1[i] += element`. `offset` holds `ValueWithUnits` lengths; element 0
  adds unitless `0` (a `number`) to a `ValueWithUnits`. `units.fs:558-563` defines
  `operator+(ValueWithUnits, ValueWithUnits)` (requiring equal units), and there is no
  `operator+(number, ValueWithUnits)` overload — hence `Can not add number and ValueWithUnits (map)`.
- Why the linter is silent:
  1. `call-argument-type` (`crates/fs-analysis/src/scope/calls.rs:150-194`) checks overloads only
     via `compatible` (`calls.rs:387-415`) against declared `is` parameter constraints. Because
     `vector(x, y, z)` has none, any three arguments satisfy it.
  2. `infer_depth` (`calls.rs:422-493`) tracks coarse standard types/tags, not physical
     dimensions, and returns `None` for arithmetic binary operators (`calls.rs:438-444`).
  3. `eval::check_typechecks` (`crates/fs-analysis/src/eval.rs:143-190`) only evaluates
     call-free `expr as T` in constant contexts (`contains_call` skips calls at `eval.rs:162`).
     It never evaluates function bodies, `origin + offset`, or `plane(...)`.
  4. The interpreter uses `StubKernel` (`crates/fs-interp/src/kernel.rs:125-149`), which returns
     `NotHandled` for every geometry builtin (`@opExtrude`, `@newSketchOnPlane`, etc.), so there
     is no execution of `INDEX_extrude` that could surface the runtime type error.

**Root-cause interpretation:** A1 is a **dimension/type-system gap**, not a parser bug. The
failure is statically decidable for the common case (a numeric literal in a `vector(...)` whose
other elements or downstream `+` operand are known lengths, or an explicit `+`/`-` mixing a
number and a length), and matches the "beyond Onshape static" class (Onshape's own static pass
accepted the same bytes). Legal unitless-direction vectors such as `vector(0, -8.5) * millimeter`
must be distinguished from a mixed-element length vector passed to a length position.

### 3.4 A2 — Four thumb loft features fail on the live kernel

**Evidence:**
- Offending construction (`examples/orca/false-clears/cases/A2-thumb-loft-failures/source-orca-fingers.fs:3433-3471`):
  `THUMB_loft` loops over adjacent pairs of sections, sketches both profiles, calls a two-profile
  `opLoft` (`line 3450`), deletes the sketches, and finally unions all spans via
  `THUMB_unionBodies`.
- Profile defects in the same snapshot:
  - `THUMB_TRAPEZIAL_CAVITY` at `"position" : 9.000000` (`lines 2806-2814`) lists
    `vector(8.31, -10.14), vector(7.94, -10.14), vector(8.94, -9.14)` at its start. The closing
    segment `(7.31, -9.14) → (8.31, -10.14)` and the segment `(7.94, -10.14) → (8.94, -9.14)`
    cross at `(8.125, -9.955)` — a twisted bottom edge / self-intersecting loop.
  - `THUMB_DISTAL_SKIN_CAVITY` (`position 27.5`) had a similar defect, and
    `THUMB_DISTAL_BODY_SECTIONS` / `THUMB_DISTAL_SKIN_SECTIONS` had winding-sign flips and
    inconsistent start-vertex correspondence.
- Why OCCT passed while Onshape failed: OCCT auto-aligns profile winding and start vertices and
  tolerates certain twisted/self-intersecting approximations or coincident-face unions; Onshape's
  loft kernel does not auto-correct them and rejects the invalid profiles or coincident-face
  span unions with `LOFT_INVALID` / `LOFT_DIRECTION_ERROR` / `LOFT_FAILED`.
- Why the linter is silent: `fs-syntax` parses the arrays and `skLineSegment` calls as ordinary
  syntax; `scope` checks function arity; `operations.rs:976-999` records `opLoft` as a body
  producer without inspecting `profileSubqueries` or profile geometry. There is no polygon
  simplicity, signed-area/winding, angular-start-order, or station-spacing check anywhere in
  `crates/` (the only "winding" hit is an unrelated angle-wrapping doc string in
  `std_index.json`).

### 3.5 A3 — Winding-normalized metacarpal still fails (`LOFT_INVALID`)

**Evidence:**
- Snapshot `examples/orca/false-clears/cases/A3-metacarpal-persistent-loft/source-orca-fingers.fs:3433-3471`
  still uses the pairwise two-section ruled-span loop and `THUMB_unionBodies` (`spanUnion`).
- The metacarpal table (`lines 2560-2732`) was normalized to consistent CCW winding, yet it
  still contains closely spaced stations (e.g. the `-8.00` / `-7.99` pair in the distal tables
  and the `-2.0` station, later dropped by `THUMB_MIN_SECTION_SPACING_MM = 0.5`) and sharp
  20-point cross-section transitions across stations.

**Root-cause interpretation:** A2 had *two* independent kernel triggers: bad profile geometry
(winding/self-intersection) and the pairwise-span + coincident-face-union construction with
near-coincident stations. Fixing the first did not fix the second. Switching to a single
multi-section `opLoft` plus spacing filtering (`≥ 0.5 mm`) cleared A3. As with A2, there is no
static geometry model in the linter, so `0/0/0` is expected.

### 3.6 A4 — Disconnected cavity island (`LOFT_FAILED`)

**Evidence:**
- Snapshot `examples/orca/false-clears/cases/A4-trapezial-cavity-island/source-orca-fingers.fs:2775-2816`:
  `THUMB_TRAPEZIAL_CAVITY` has four main sections (`z = -6, 0, 3.5, 8`) spanning
  `x ≈ [-3.04, 6.96]`, followed by a fifth section at `"position" : 9.000000` whose points all
  lie in `x ∈ [7.31, 8.94]`, `y ∈ [-10.14, 10.14]` — completely detached from the preceding
  profile and outside the trapezial shell wall.
- Lofting from the `z = 8` central section to this `z = 9` island forces a twisted, self-crossing
  ruled transition that exits the outer body, causing `LOFT_FAILED` inside `THUMB_loft` (also
  reproduced by the standalone cavity probe `orcaTrapProbeCavity`, independent of the boolean).

**Root-cause interpretation:** Same missing capability as A2/A3: station-to-station geometric
continuity / island detection over literal section tables. Once again Onshape static analysis
and the linter agreed (clean); only the geometric kernel rejected it.

### 3.7 A5 — Non-manifold boolean (`BOOLEAN_NON_MANIFOLD_RESULT`)

**Evidence:**
- Offending code (`examples/orca/false-clears/cases/A5-non-manifold-boolean/source-orca-fingers.fs:3505-3521, 3592-3600`):
  the trapezial shell unions `bodyId`, `bottomStalkId`, and `topStalkId`, lofts a scaled cavity
  (`THUMB_scaleSection` by `THUMB_WALL_SCALE_REFERENCE / wallMM`), and subtracts it via
  `THUMB_subtractBodies` → `opBoolean(..., "operationType" : BooleanOperationType.SUBTRACTION)`.
- Why the linter is silent:
  - `operations.rs:642-671` records any non-union `opBoolean` (including `SUBTRACTION`) as
    `ProducerKind::Opaque` and only checks its `targets`/`tools` query provenance — never its
    topological outcome.
  - The cavity sections are computed dynamically (`THUMB_scaleSection` in a `for` loop, scaled by
    the runtime `definition.wallThickness` parameter), and the target/tool relationship depends
    on 3D surface intersections of lofted bodies.
  - `StubKernel` has no solid model at all. Even a full execution of the FeatureScript code in
    `fs-interp` could not detect a non-manifold result without a real B-rep kernel implementing
    Parasolid-equivalent boolean semantics.

**Root-cause interpretation:** A5 is a **true static-analysis boundary**, not an oversight.
Boolean manifoldness is not statically decidable in general. The delivered fix (replacing the
hollow/stalk trapezial construction with a single solid outer-section loft) was the right kind
of remediation, and this class belongs to live cloud regeneration rather than a lint rule.

### 3.8 Review of the "rejected / non-divergent" items (§4 of the source report)

- **Positive controls & reverse-direction mutants:** Confirmed the linter catches deliberate
  syntax/semantic mutants; no gap there.
- **Stale Part Studio notices & probe artifacts:** Monitor state from older feature instances
  (mismatched stack line numbers), not a linter divergence. Worth keeping the stack-line check in
  any future cloud harness.
- **Module header note:** The linter prints `std library: onshape-std-library-mirror (FeatureScript 2960)`
  while the files target `FeatureScript 3132;`. The mirror lags live Onshape by one minor line
  shift (e.g. `valueBounds.fs:266` vs live `265:14`), which `apply_version_policy`
  (`lib.rs:299-350`) already accounts for on name history. It did not cause any of the misses.

## 4. Architecture Overview

The analyzer (`crates/fs-analysis/src/lib.rs:206-289`) runs six passes over the recovered AST:

```text
Parsed Module (fs-syntax)
  │
  ├─ 1. model::check_structure   ── top-level names, enums, operators, B1 (std_scope vs globals)
  ├─ 2. scope::check             ── name resolution + schema-driven call arity/type/map checks
  │                                 └─ calls.rs: coarse `is`-constraint check; no units, untyped `vector(x,y,z)` (A1)
  ├─ 3. operations::check        ── intraprocedural id/query provenance; B2
  │                                 └─ literal ids only; user helpers → OpaquePrefix (ORCA residual)
  ├─ 4. feature::check           ── defineFeature dialog / precondition schema
  ├─ 5. bounds::check            ── LengthBoundSpec / quantity bounds
  └─ 6. eval::check_typechecks   ── fs-interp on call-free `expr as T` only (with StubKernel)
                                    └─ never evaluates function bodies or op* kernels (A1–A5)
```

The critical boundary: **the linter has no geometry kernel and no expression-level unit/dimension
inference.** `fs-interp` can evaluate pure FeatureScript arithmetic and overloads (including
`vector.fs`'s `operator+`), but `check_typechecks` never invokes it on call expressions or
feature bodies, and `StubKernel` stops at the first `@op*`/`@sk*` builtin.

## 5. Risk & Impact

- **Low residual risk for B1:** the fixed rule covers the confirmed failure mode; widening it to
  functions/enums/types without live Onshape evidence would risk false positives.
- **Moderate residual risk for B2:** the ORCA `INDEX_loft` / `MIDDLE_loft` / `PINKY_loft`
  helpers still return `spanIds[0]` after a tools-only union (`spanUnion`). As noted in
  `integration-report.json` (`verification_gaps`), live regeneration confirmed the delivered
  module in Part Studio 23, but static provenance cannot yet prove helper-mediated union targets.
- **Guaranteed regeneration failure not caught statically for A1-shaped code:** any future helper
  mixing unitless numeric literals with `ValueWithUnits` in a length vector will pass `check`
  and `lint` cleanly and fail in a Part Studio. This is the highest-value remaining static gap.
- **Expected static silence for A2–A5:** no lint rule can guarantee loft acceptance or boolean
  manifoldness. Treating a clean `fscript lint` as geometric verification would be a process
  error; live Part Studio regeneration is required.

## 6. Gaps & Uncertainties

| # | Gap | Impact | Follow-up |
|---|---|---|---|
| 1 | Original pre-fix bytes of B1 and B2 were not preserved; re-verification used reconstructed sources | Low — reconstructions reproduce the exact live Onshape messages | None needed unless historical byte-archaeology is required |
| 2 | No live Onshape calls were run in *this* investigation (read-only local code trace) | Live verdicts rely on the 2026-12-12 re-verification in `ONSHAPE_FALSE_CLEARS.md` §6 | Already covered by the bundle's two live passes + pass 3 |
| 3 | Whether Onshape 3132 rejects mixed-unit `ValueWithUnits + ValueWithUnits` (e.g. `millimeter + meter`) at runtime the same way as `units.fs:559` (`lhs.unit == rhs.unit`) | Affects how precise an A1 unit check should be (dimension-only vs exact unit string) | Test one live case if a unit-consistency rule is designed |
| 4 | A2/A3 exact single sub-trigger (coincident-face union vs near-coincident stations vs vertex correspondence) inside Onshape's closed-source loft kernel | A literal-table guard can flag suspicious tables but cannot predict every kernel rejection | Keep any literal loft-table check conservative and warning-severity |

## 7. Conclusions

1. **`ONSHAPE_FALSE_CLEARS.md` is technically sound.** My independent code trace and local linter
   rerun confirm every recorded verdict: B1 and B2 are caught by the current linter; A1–A5 still
   exit 0 with zero findings.
2. **There are three distinct root causes, not one:**
   - **Static model omissions (B1, B2):** missing comparison against `std_scope` (B1) and missing
     operation/body provenance dataflow (B2). Both were remediated; B2's remaining boundary is
     intraprocedural literal-id tracking (`operations.rs:420-447, 720-726`).
   - **Missing unit/dimension inference (A1):** `vector(x, y, z)` is untyped in the std, and the
     linter checks only `is` constraints and call-free `as T` typechecks. A literal-aware
     unit-mixing check is feasible and high-value, matching §7 P0-3 of the source report.
   - **Geometric-kernel behavior (A2–A5):** profile self-intersection, winding/start-vertex
     alignment, station spacing/islands, and non-manifold booleans. None of these are visible to
     a parser or a `StubKernel`-backed static analyzer; they belong to the live cloud
     verification gate (§7 P1-5/6).
3. **No code changes were made.** The deliverable of this pass is this report only. When a fix
   pass is authorized, the evidence supports prioritizing (a) expression-level unit mixing (A1)
   and (b) interprocedural/call-site provenance summaries for the ORCA loft helpers (B2 residual),
   while keeping loft/boolean kernel checks in the live harness.

## 8. Appendix — Local reproduction (2026-12-13)

Command run from the repository root:

```bash
for f in examples/orca/false-clears/cases/A{1,2,3,4,5}-*/source-orca-fingers.fs \
         examples/orca/false-clears/reverification/reconstructed/*.fs; do
  echo "=== $f ==="
  ./target/release/fscript lint "$f" --std onshape-std-library-mirror --max-warnings 0
  echo "exit=$?"
done
```

Observed output (abridged to verdict lines):

```text
A1-unitless-zero-vector/source-orca-fingers.fs           0 error(s), 0 warning(s), 0 info   exit=0
A2-thumb-loft-failures/source-orca-fingers.fs            0 error(s), 0 warning(s), 0 info   exit=0
A3-metacarpal-persistent-loft/source-orca-fingers.fs     0 error(s), 0 warning(s), 0 info   exit=0
A4-trapezial-cavity-island/source-orca-fingers.fs        0 error(s), 0 warning(s), 0 info   exit=0
A5-non-manifold-boolean/source-orca-fingers.fs           0 error(s), 0 warning(s), 0 info   exit=0
B1-example-07-drafted-enclosure.fs:21:7                  error[duplicate-imported-top-level]: Duplicate top level symbol name 'LENGTH_BOUNDS'  exit=1
B2-06-example-06-bolted-flange.fs:216:27                 warning[invalid-operation-body-query]: qCreatedBy targets UNION operation id + "fuse"  exit=1
B2-08-example-08-p-clip.fs:213:29                        warning[invalid-operation-body-query]: qCreatedBy targets UNION operation id + "merge"  exit=1
B2-09-example-09-lofted-gusset.fs:214:29                 warning[invalid-operation-body-query]: qCreatedBy targets UNION operation id + "fuse"  exit=1
B2-10-example-10-mirrored-bracket.fs:201:29              warning[invalid-operation-body-query]: qCreatedBy targets UNION operation fusedId  exit=1
```
