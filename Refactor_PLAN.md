## Refactor plan

### 1. Current Baseline (Post External Remediation)

The external pass (2026-12-13-offline-false-clears-remediation.md) closed the **recorded instances** of B1, B2, A1, A2, and A4 by adding units.rs, geometry2d.rs, `RuleTier`, `AnalysisCoverage`, `std_fallback_collides`, and 2-pass `summarize_helpers` in operations.rs.

Inspecting the resulting architecture reveals a deeper problem: **the external pass solved the specific snapshots by bolting isolated, pattern-matched heuristics onto a stateless pass pipeline.** Instead of removing the underlying architectural debt, it multiplied it — leaving concrete soundness bugs, false-positive hazards, duplicated subsystems, and a half-wired verification boundary that will fail on slight variations of the exact same defect classes.

---

### 2. Deep Architectural Problem Analysis

#### F1. Architectural Core: Stateless AST Passes & Five Disconnected Evaluators
In lib.rs, every pass still receives only `(&Module, &ModuleModel)` and immediately discards all intraprocedural facts it discovers:

```text
model::check_structure
  → scope::check        (computes scopes, shadowing, types, dims — then discards all of it)
  → operations::check   (re-builds scopes, const-folding, call graph, helper summaries — then discards all of it)
  → geometry2d::check   (re-builds a SECOND call graph, a FOURTH const-folder, ignores shadowing/Std::)
  → feature::check      (discovers definition.<param> kinds — never feeds them back to scope)
  → bounds::check       (discovers isLength/isAngle dimensions — never feeds them back to scope)
  → eval::check_typechecks (loads full fs-interp — siloed to call-free `as T` casts)
```

As a direct consequence, `fs-analysis` now maintains **five independent expression/constant evaluators** that cannot share facts:
1. `infer_depth` (calls.rs) — coarse type tags (`Option<String>`), depth 8, returns `None` for arithmetic `+`/`-`/`*`/`/`.
2. `infer_dim_depth` (calls.rs) — parallel recursive walk (`Option<ExprDim>`), depth 16, duplicating identifier/const/overload resolution while remaining invisible to `infer_depth` (so `call-argument-type`, `return-type-mismatch`, and `definition-field-type` still see `0 * millimeter` as untyped `None`).
3. `eval_val_depth` (operations.rs) — bespoke `StaticVal` + `Env` + global-const folder for IDs/queries/strings/enums.
4. `eval_literal_number` / `eval_length_or_number` / `length_unit_mm` (geometry2d.rs) — duplicates length-unit scaling tables outside units.rs, cannot resolve even a simple `const X = 8.31;` reference, and duplicates `unparen` (now implemented three times: `ast_util::strip_paren`, `operations::unparen`, `geometry2d::unparen`).
5. `Evaluator` (`fs-interp`) (eval.rs) — used only in bounds.rs and call-free constant `as T` sites.

---

#### F2. Self-Defeating `OpaquePrefix` Shadowing & Overfit Summaries in operations.rs
The new interprocedural layer in operations.rs has both a **confirmed logic bug** and **structural overfitting**:

1. **Bug: `OpaquePrefix` silently cancels `ReturnIdEffect::ParamSubId` and `ProducedBody`.**
   - When calling a summarized helper that is not a pure union (`pure_union_id_param == None`), operations.rs records `op_id` as `Opaque` **and** pushes `OpaquePrefix { prefix: op_id }` ([line 775](crates/fs-analysis/src/operations.rs#L775)).
   - Immediately afterward, `ReturnIdEffect::ParamSubId` records `ret_id = op_id + suffix` with `ProducerKind::Union` or `Body` ([line 783](crates/fs-analysis/src/operations.rs#L783)), and `ProducedBody` records `op_id + "#return"` as `Body` ([line 791](crates/fs-analysis/src/operations.rs#L791)).
   - However, both operations.rs and operations.rs check `covered_by_opaque_prefix(flow, id, ...)` **before** inspecting `joined_producer_kind(flow, id)`. Because `op_id` is a strict prefix of both `op_id + suffix` and `op_id + "#return"`, `covered_by_opaque_prefix` returns `true` — **silently suppressing `invalid-operation-body-query` on helper-returned UNION IDs and blanking out `resolve_creators` (`boolean-union-tools`) on helper-returned Body IDs.**
2. **Overfitting to ORCA's exact helper syntax:**
   - operations.rs hardcodes `param[0]` as `Context`, `param[1]` as `Id`, `local_overloads.len() == 1`, and a fixed 2-pass loop (`for _pass in 0..2`, breaking on 3-deep helper chains).
   - `ProducedBody` recognizes only literal `return arr[0];` — missing `const first = arr[0]; return first;`, `return arr[size(arr) - 1];`, and the idiomatic Onshape pattern of returning a `Query` (`return qCreatedBy(bodyId, EntityType.BODY);`).
   - operations.rs matches bare `Ident("qCreatedBy")` / `Ident("EntityType")` (ignoring `Std::` namespaces and local shadowing) and only recognizes `p[i]`, missing `for (var tid in toolIds) { ... qCreatedBy(tid, EntityType.BODY) ... }`.
3. **Missing body-lifecycle model (consumed tools & deletions):**
   - A destructive `opBoolean(UNION)` with tools `[A, B]` preserves `A` and **destroys `B`**. Querying `qCreatedBy(B, EntityType.BODY)` afterward throws the exact same `CANNOT_RESOLVE_ENTITIES` as querying `qCreatedBy(unionId)`, as does querying a body after `opDeleteBodies`. operations.rs only tracks producer kinds (`Body`/`Union`/`Opaque`), never body liveness/consumption.

---

#### F3. Physical-Dimension Soundness Leaks & Cross-Function Blindness in units.rs / `scope/`
The A1 fix catches `vector(0, y0, 0)` only because the bare `0` and `y0` appear inside the **same** `vector(...)` literal. Four structural gaps remain:

1. **`Dim::Other` collapses incompatible physical dimensions:**
   - units.rs maps `kilogram`, `second`, `newton`, `pascal`, `newtonMeter`, `joule`, and `hertz` all to `Dim::Other`.
   - units.rs treats `(Quantity(d1), Quantity(d2)) if d1 == d2` as valid — so **`1 * kilogram + 1 * second` and `1 * newton + 1 * pascal` pass silently** even though Onshape throws at runtime. (`Dim` was lifted directly from bounds.rs, which only ever needed `Length`/`Angle`/`Unitless`.)
2. **A1's actual runtime failure mechanism still escapes across a helper boundary:**
   - `vector(0, 0, 0)` is `Uniform(BareNumber)` (so `mixed-unit-vector` does **not** fire).
   - Passed into `INDEX_extrude(context, solidId, offset, origin, ...)` where `offset is Vector` and `origin is Vector`, calls.rs returns `None` for `Vector`. Inside `INDEX_extrude`, `origin + offset` gets `(None, None)` and passes silently.
   - Similarly, std functions with untyped `Vector` parameters that require `Length` vectors (`plane(origin, ...)`, `skLineSegment.{start, end}`) or unitless direction vectors (`opExtrude.direction`) have no vector-dimension contracts.
3. **Mutable `var`, `definition.<param>`, and vector indexing blindness:**
   - mod.rs discards initializer dimensions for any unconstrained `var` (`var x = 0 * millimeter; var y = x + 1;` → silent).
   - `definition.wallThickness + 5` inside a `defineFeature` body is silent even though the precondition already declared `isLength(definition.wallThickness, ...)`, because `feature`/`bounds` run *after* `scope` and share nothing with it.
   - `K::Index` is absent from calls.rs, so `WORLD_ORIGIN[0] + 1` is silent.
4. **Hardcoded std knowledge:** calls.rs hardcodes 5 std functions and units.rs hardcodes 4 constants (omitting `ZERO_VECTOR`, `XY_PLANE`, `norm` on mixed vectors, `dot`/`cross`, etc.).

---

#### F4. Unsound Grounding, Name-Hacks, and Unit Assumptions in geometry2d.rs
geometry2d.rs is the most architecturally brittle module added by the external pass:

1. **False-positive bomb in `ConsumerGrounding` (geometry2d.rs):**
   - Grounding does not track value flow from an array to `skLineSegment`/`opLoft`. It marks **every identifier referenced anywhere inside any function that transitively reaches `opLoft` or a `skLineSegment` loop** as a loft/sketch constant, and geometry2d.rs validates **every local `const` array of ≥4 2D vectors** in such a body.
   - Consequence: any unrelated 2D coordinate table (bolt-hole centers, spline control points, open polyline waypoints, cam offsets) used anywhere in a feature that happens to call `opLoft` or draw a sketch loop will be treated as a **closed polygon** and flagged for self-intersection.
2. **Hardcoded ORCA naming convention violating project policy:**
   - geometry2d.rs contains `else if n.ends_with("unionBodies") { self.has_union = true; }`, directly violating ARCHITECTURE.md (*"Do not special-case names"*). Because geometry2d.rs cannot read operations.rs's `HelperSummary`, it resorted to string-suffix matching.
   - Likewise, geometry2d.rs matches bare `Ident("opLoft")` / `Ident("skLineSegment")` without consulting `ModuleModel` (breaking on `Std::opLoft`, pipe calls, or shadowed locals).
3. **Fragile structural table parsing & hidden millimeter assumption:**
   - geometry2d.rs blindly picks `num_keys.first()` as the axial station coordinate (failing if a map has `{ "id": 1, "position": 0.0, "points": [...] }` or `{ "scale": 1.0, "z": 5.0, ... }`).
   - It uses `eval_literal_number` for station positions, rejecting unit-bearing stations like `"position": 5 * millimeter`, while hardcoding `delta.abs() < 0.1` ([line 401](crates/fs-analysis/src/geometry2d.rs#L401)) as millimeters — a table authored in meters (`0.005`, `0.010`) will false-positive on every section.
   - geometry2d.rs only tests strict proper crossings (`d1*d2 < 0 && d3*d4 < 0`), missing collinear overlapping edges and vertex-on-nonadjacent-edge pinch points.

---

#### F5. Imprecise `--no-std` Export Closure in model.rs (B1)
In model.rs, `std_fallback_collides` assumes that importing `common.fs` or `geometry.fs` imports **every symbol across all 217 modules** in `StdIndex`, while importing any other std module (e.g., `geomOperations.fs` or `feature.fs`) imports **only** symbols declared directly in that single file:
- **False positive in `--no-std`:** a local `const` matching a symbol from an unimported specialized module (e.g., sheet-metal or frame utilities not re-exported by `common.fs`) triggers an error in `--no-std` that neither `--std` nor Onshape reports.
- **False negative in `--no-std`:** importing an intermediate umbrella module (`geomOperations.fs`, `feature.fs`) misses transitive `export import` collisions because `std_index.json` lacks the std re-export graph.

---

#### F6. Half-Wired Two-Tier Boundary in `fs-lint` & `fscript`
The boundary between Tier 1 (`static-parity`) and Tier 2 (`runtime-contract`) exists in `RuleInfo` (rules.rs) but is not plumbed through execution or reporting:
1. **`RuleTier` is dead at runtime:** lib.rs omits `tier`, `Config` and main.rs have no `--tier` / `--deny-tier` / `--strict-contracts` flag, and differential.py cannot filter diagnostics by `tier == "static-parity"`.
2. **`AnalysisCoverage` is invisible in CLI text output & loses per-file identity:** lib.rs never mentions `coverage`, so human users still see `1 file(s): 0 error(s), 0 warning(s), 0 info` even when opaque helpers or 3D kernel ops were skipped. Multi-file runs flatten all files into one global count ([lines 525-538](crates/fs-lint/src/lib.rs#L525-L538)), and lines 536-538 promote `StdMode::None` to `StdMode::StdSource` whenever `std_dirs` is non-empty even if no file imported std.
3. **Default CLI exit code still produces false all-clears:** every Tier-2 deterministic-crash rule (`mixed-unit-vector`, `unit-dimension-mismatch`, `invalid-operation-body-query`, `sketch-polygon-self-intersection`, `loft-section-disconnected`) defaults to `Warning`, so plain `fscript lint file.fs` (without `--max-warnings 0`) still exits `0` on A1, A2, A4, and B2.

---

### 3. Structural Correlation Map

```mermaid
flowchart TD
    CORE["Root Architectural Flaw:<br/>Stateless AST-only passes with no shared semantic fact layer"]

    CORE --> F1["F1: 5 disconnected evaluators<br/>(infer_depth / infer_dim_depth / StaticVal / geometry2d / fs-interp)"]
    CORE --> F2["F2: operations.rs summaries<br/>(OpaquePrefix self-shadowing, rigid params, no body liveness)"]
    CORE --> F3["F3: units.rs / scope/<br/>(Dim::Other collapse, cross-helper vector blind spot, no precondition dims)"]
    CORE --> F4["F4: geometry2d.rs<br/>(unsound reachability grounding, ends_with('unionBodies'), unitless mm hack)"]

    DATA["Missing Static Metadata:<br/>No std re-export graph in std_index.json<br/>No declarative std dim contracts"]
    DATA --> F3
    DATA --> F5["F5: B1 --no-std imprecision<br/>(over-broad common.fs, no transitive closure)"]

    UX["Half-Wired Boundary:<br/>RuleTier & Coverage not plumbed into<br/>Diagnostic, Config/CLI, render_text, or differential harness"]
    UX --> F6["F6: Silent exit 0 on Tier-2 crashes;<br/>invisible blind spots in text output"]
```

---

### 4. Comprehensive Architectural Proposal

Rather than patching individual rules, refactor `fs-analysis` and `fs-lint` around **five cohesive layers**, preserving all repository invariants (offline, self-contained, zero external geometry crates, `StubKernel` geometry-free, additive `fs-lint/1` schema, strict clippy/memory budgets).

#### Layer 1 — Shared Semantic Fact Spine (`crates/fs-analysis/src/facts_ir.rs` or `context.rs`)
Invert the pipeline from "independent passes over raw AST" to **a staged fact spine** where early lightweight passes publish immutable facts consumed by later passes:

```text
Phase 0 (Module & Metadata):
  ModuleModel (with std re-export closure from std_index.json)
  + CallGraph (resolution-aware via ModuleModel: handles Std::, shadowing, pipe calls)
  + PreconditionFacts (extracted from feature preconditions: definition.<p> -> ParamDim/Type)

Phase 1 (Shared Pure Constant Folder — crates/fs-analysis/src/const_eval.rs):
  Single bounded evaluator over ModuleModel + units.rs (resolves local/global `const`
  numbers, physical lengths in canonical mm, strings, bools, enums, and `ast_util::strip_paren`).
  Replaces duplicated folding in geometry2d.rs and parts of operations.rs/bounds.rs.

Phase 2 (Unified Type & Dimension Pass — scope/):
  Consumes ModuleModel + PreconditionFacts + CallGraph; produces findings AND
  publishes lightweight FunctionDimSummaries (param/return dimension contracts).

Phase 3 (Interprocedural Operation & Body-Lifecycle Pass — operations.rs):
  Consumes ModuleModel + CallGraph + ConstEval; computes SCC-ordered HelperSummaries;
  produces findings AND publishes HelperSummaries + OperationCoverage.

Phase 4 (Dataflow-Grounded 2D Geometry Pass — geometry2d.rs):
  Consumes ModuleModel + CallGraph + ConstEval + HelperSummaries (NO string hacks!).

Phase 5 (Feature, Bounds, and Std Typechecks — feature.rs, bounds.rs, eval.rs):
  Unchanged semantics; bounds.rs shares units.rs & PreconditionFacts.
```

#### Layer 2 — Exact Physical-Dimension Algebra & Unified `StaticType` (Fixes F1 & F3)
1. **Replace `Dim::Other` with an exact 4-byte dimension exponent vector (`DimVec`) in units.rs:**
   ```rust
   #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
   pub struct DimVec {
       pub length: i8, // m
       pub angle: i8,  // rad
       pub mass: i8,   // kg
       pub time: i8,   // s
   }
   ```
   - Every std unit constant in `UNITS` maps to its exact `DimVec` (`newton = {1, 0, 1, -2}`, `pascal = {-1, 0, 1, -2}`, `joule = {2, 0, 1, -2}`, `hertz = {0, 0, 0, -1}`, `area = {2, 0, 0, 0}`, `volume = {3, 0, 0, 0}`) plus its SI conversion factor (`to_si: f64`, eliminating `geometry2d::length_unit_mm`).
   - Addition/subtraction requires `d1 == d2` (`kilogram + second` is now caught automatically); multiplication/division adds/subtracts exponents with checked `i8` arithmetic (eliminating hardcoded `Length * Area` special cases).
2. **Unify `infer_depth` and `infer_dim_depth` into a single `StaticType` in calls.rs:**
   - `struct StaticType { tag: Option<String>, dim: Option<ExprDim> }` — a single recursive walk over the AST derives both tag and dimension (`0 * millimeter` yields `tag: Some("ValueWithUnits"), dim: Some(Scalar(Quantity(LENGTH)))`).
   - Automatically upgrades `call-argument-type`, `return-type-mismatch`, and `definition-field-type` for arithmetic expressions.
3. **Close the remaining A1 blind spots:**
   - **Precondition plumbing:** `PreconditionFacts` binds `definition.<p>` to `LENGTH` / `ANGLE` / `BareNumber` inside the owning feature body.
   - **Vector indexing:** `v[i]` on `Vector(Uniform(s))` infers `Scalar(s)`.
   - **Flow-sensitive `var` dimensions:** track `Local.dim` from `var` initializers within straight-line blocks and join/invalidate to `None` across branches or incompatible assignments.
   - **Declarative std vector-dimension contracts** (in units.rs or `data/onshape_facts.json`): e.g., `plane(origin: LengthVec, normal: UnitlessVec)`, `skLineSegment.{start, end}: LengthVec`, `opExtrude.direction: UnitlessVec`, `opExtrude.depth: Length`, plus `ZERO_VECTOR` and `dot`/`cross`.
   - **1-pass interprocedural parameter/return dimension summaries** (topological over `CallGraph`): if a helper computes `param + offset` where `offset` is known `LengthVec` (or passes `param` to `plane(origin, ...)`), record `param_req: LengthVec` and check call sites — catching homogeneous `vector(0, 0, 0)` passed to `INDEX_extrude`!

#### Layer 3 — Sound Interprocedural Provenance & Body-Lifecycle Model in operations.rs (Fixes F2)
1. **Fix the `OpaquePrefix` shadowing bug immediately:**
   - Track an explicit `exact_known_ids` set (or check `flow.producers_by_id.get(id)` for `ProducerKind::Body | ProducerKind::Union` **before** falling back to `covered_by_opaque_prefix` for unknown descendants), so summarized `ParamSubId` / `#return` records are never masked by their parent call's `OpaquePrefix`.
2. **Generalize `HelperSummary` using `CallGraph` SCC order:**
   - Replace the 2-pass loop with bottom-up evaluation over reverse-topological SCCs of `CallGraph` (recursive SCCs safely fall back to `Opaque`; arbitrary non-recursive chains resolve completely).
   - Detect `Context` and `Id` parameter indices by type constraint (falling back to parameter name) rather than hardcoding positions `0` and `1`.
   - Support helpers returning a `Query` (`return qCreatedBy(bodyId, EntityType.BODY);`), indirect `const first = spanIds[0]; return first;`, and `for (var tid in toolIds)` in `ParamQueryScanner` (using `ModuleModel`-aware `std_callee_name` instead of bare `Ident` matching).
3. **Add a 3-state body-lifecycle model (`Alive`, `ConsumedByUnion { survivor }`, `Deleted`):**
   - When `opBoolean(UNION)` has `keepTools == false` and statically known tools `[t0, t1, ...]`, record `t1, ...` as `ConsumedByUnion { survivor: t0 }` at `(path, order)`.
   - When `opDeleteBodies` deletes a statically known `qCreatedBy(id, EntityType.BODY)`, record `id` as `Deleted` at `(path, order)`.
   - Report `invalid-operation-body-query` when a dominating `ConsumedByUnion` or `Deleted` event precedes a later `qCreatedBy(id, EntityType.BODY)` (extending B2 coverage to its direct runtime twins with zero kernel code).

#### Layer 4 — Dataflow-Grounded geometry2d.rs (Fixes F4)
1. **Replace reachability grounding with true argument/value grounding:**
   - Identify *sink parameters*: parameters whose elements are passed directly to closed `skLineSegment` chains or `opLoft` profile sketch helpers (resolved via `ModuleModel`, supporting `Std::` and pipe calls).
   - Validate a top-level or local `const` array **only** when it flows into a sink parameter (directly or through simple slice/filter helpers like `THUMB_spacingFilter`) — eliminating false positives on unrelated 2D tables in files that also call `opLoft`.
2. **Remove the `ends_with("unionBodies")` hack:**
   - Consume `HelperSummary::is_pure_union` from Layer 3 to identify union helpers structurally.
3. **Fix section-table extraction & 2D simplicity precision:**
   - Resolve scalar and length expressions through the shared `ConstEval` (supporting `const` vertex coordinates and unit-bearing stations like `5 * millimeter`).
   - Require the station key to be either the unique scalar/length key or matched against the key accessed by the loft helper (avoiding accidental `"id"`/`"scale"` picks).
   - Apply the `0.1 mm` tight-spacing threshold **only** when station units are known (canonicalized via units.rs's `to_si`) or explicitly configured; never assume bare numbers are millimeters.
   - Extend `first_self_intersection` to detect collinear overlapping segments and vertex-on-nonadjacent-edge pinch points.

#### Layer 5 — Exact `--no-std` Re-Export Closure & First-Class Tier/Coverage UX (Fixes F5 & F6)
1. **Precompute std re-export closure in `data/std_index.json` (B1):**
   - Extend extract_std_index.py to emit a tiny `"reexports": { "common.fs": ["valueBounds.fs", "units.fs", ...], "geomOperations.fs": [...] }` map derived from `export import` statements in the std mirror.
   - `ModuleModel::std_fallback_collides` then computes the exact transitive closure of `self.std_imports`, giving `--no-std` **exact parity** with `--std` on B1 (zero false positives on unimported modules, full coverage of intermediate umbrella imports).
   - Probe Onshape 3132 on local `var`/`enum`/`type` vs imported `const`/`enum`/`type` to replace the `GKind::Const`-only heuristic with an evidence-backed compatibility matrix.
2. **Plumb `RuleTier` and `AnalysisCoverage` end-to-end in `fs-lint` and `fscript`:**
   - Add `"tier": "static-parity" | "runtime-contract"` (additive) to `fs_lint::Diagnostic` and SARIF rule properties.
   - Add CLI/config controls:
     - `--tier static-parity | all` (lets differential.py calibrate Tier-1 static parity cleanly without ad-hoc rule lists).
     - `--strict-contracts` (or `--deny-tier runtime-contract`), promoting deterministic-crash Tier-2 rules (`mixed-unit-vector`, `unit-dimension-mismatch`, `invalid-operation-body-query`, `sketch-polygon-self-intersection`, `loft-section-disconnected`) to `Error` so strict offline gating exits `1` without needing `--max-warnings 0` on unrelated stylistic warnings.
   - Upgrade `AnalysisCoverage`:
     - Split `unverified_kernel_ops` into `kernel_ops` vs `high_risk_topology_ops` (`opLoft`, `opSweep`, `opBoolean`, `opShell`, `opFillet`, `opDraft`) and exclude dead/unused helper definitions.
     - Add per-file coverage to `fs-lint/1` JSON (`file_coverage` map, additive) and fix `StdMode` aggregation when no file imports std.
     - Print a concise single-line caveat in `render_text` whenever precision is degraded or 3D topology ops are present (e.g., `coverage: std-source; 2 opaque helper(s), 6 unverified 3D topology op(s) require live regeneration`).

---

### 5. Recommended Refactoring Sequence

| Phase | Scope | Key Risk Retired |
|---|---|---|
| **1 (Immediate correctness)** | Fix `OpaquePrefix` shadowing in operations.rs (Layer 3.1) + replace `Dim::Other` with `DimVec` in units.rs (Layer 2.1) + remove `ends_with("unionBodies")` / over-broad `LocalBodyChecker` grounding in geometry2d.rs (Layer 4.1–4.2) | Fixes live soundness bug in helper summaries, `kg + s` leak, and false-positive bomb on real FeatureScript tables |
| **2 (Shared semantic spine)** | Introduce `CallGraph`, `PreconditionFacts`, `ConstEval`, and unified `StaticType` (Layers 1 & 2.2–2.3) | Eliminates 5-evaluator duplication; closes cross-helper A1 (`vector(0,0,0)` → `INDEX_extrude`), `var`, and `definition.<p>` gaps |
| **3 (Provenance & closure depth)** | SCC-ordered `HelperSummary`, body-lifecycle (`ConsumedByUnion`/`Deleted`), and `std_index.json` re-export closure (Layers 3.2–3.3 & 5.1); also, by the assignment of 2026-12-13 (section 6), finishing the fact spine (Layer 1, spine Phases 3–5: `operations.rs` on `CallGraph` and `ConstEval`, the 2D pass's callee resolution through the graph, `bounds.rs` on `PreconditionFacts`) and Layer 4.3 (section-table precision) | Closes non-first-tool `UNION` & `opDeleteBodies` crashes, deep helper chains, and `--no-std` B1 parity; retires the last two evaluators of F1 (`StaticVal`, the 2D pass's own callee table) and the bounds pass's separate view of a specification |
| **4 (Boundary & UX completion)** | Add `tier` to `Diagnostic`, `--tier`/`--strict-contracts` CLI flags, per-file coverage, and `render_text` caveat line (Layer 5.2) | Makes the Tier-1 / Tier-2 / out-of-scope Tier-3 boundary operational for humans, CI gates, and differential scorecards |

### 6. Status

Recorded as each phase ends; the rounds themselves are in [CHANGELOG.md](CHANGELOG.md). Phases 1
and 2 are committed (`76dddc7`, `a5ab4aa`), the first rounds of Phase 3 as five commits
(`399cf17`, `9e7df01`, `8446b30`, `44a23fa`, `64d60f6`), all on 2026-12-14, and its second, third
and fourth rounds as three commits (`ad2ed6d`, `6c34c3f`, `316363a`), on 2026-12-21; its fifth
round as eleven step commits (`f9fb6f9`, `68d116e`, `ce1b802`, `c5c6337`, `3326c67`,
`29188d7`, `4489728`, `4e5a05d`, `8287850`, `afbd9bb`, `66cebad`), its record (`bb43ebf`), the
evidence of its live session (`77a418a`), the two steps that session decided (`3a430a3`,
`8d0f21f`) and the follow-up of 2026-12-23 (`e105b6d`), on 2026-12-22 and 2026-12-23; then
the gate made watchable (`16eb947`), on the owner's direction of 2026-12-23, and this
close-out; each after a commit was asked for. All of it was pushed at the close-out of
2026-12-23, on the owner's request: `master` to `origin/master`, 45 commits past
`origin/main`, which was left where it was. A round otherwise stays in the working tree until a
commit is asked for.

#### Phase 1: immediate correctness (Layers 2.1, 3.1, 4.1–4.2) — complete (2026-12-13)

| Layer | Delivered |
|---|---|
| 2.1 | `DimVec` is four exact exponents (length, angle, mass, time). `+`/`-` needs equal dimensions, `*` and `/` add and subtract exponents, and every unit carries its factor to SI. `kilogram + second`, `newton + pascal` and a velocity plus a bare number are reported; `geometry2d::length_unit_mm` is gone. |
| 3.1 | The opaque prefix a helper's call pushes carries the IDs that call produces exactly (`OpaquePrefix::known`) and does not cover them: a helper-returned UNION or body is concluded at the call. An opaque helper given a shorter ID still masks that ID, and what else lies under a call's ID stays unknown. |
| 4.1 | A literal array is a profile only where its values reach a closed `skLineSegment` loop: as an argument, through local aliases, `append`, or a helper that hands it on. An unrelated 2D table beside a sketch or a loft is left alone. |
| 4.2 | No name decides what a helper is. `geometry2d.rs` reads `HelperSummary::is_pure_union`, computed once and shared with the operation pass, and resolves callees through `ModuleModel` (namespaced, piped, never a shadowing local). |

Deviations: 4.1 follows a helper only when it hands the array on unchanged; a slice or filter
between the array and the sketch is not followed. Layer 4.3 is assigned to no phase (below).

Evidence: every new guardian fails on the previous source and passes on the new one; the
complete gate passed with the corpus identical to the `v20` baselines; the five recorded ORCA
snapshots and the delivered examples give the same diagnostics as before (CHANGELOG, "Refactor
phase 1").

#### Phase 2: shared semantic spine (Layers 1, 2.2–2.3) — complete (2026-12-13)

| Layer | Delivered |
|---|---|
| 1 | `facts_ir.rs`: `CallGraph` (every function body of the module as a unit, each callee resolved the way the module sees it, topological `order()`, `in_cycle`, `unsettled`) and `PreconditionFacts` (what each feature's precondition establishes about `definition.<p>`), built once per file before any body is walked. |
| 1 | `const_eval.rs`: one bounded constant folder (`ConstValue`: number, quantity, string, boolean, vector, array) with `units::canonical_unit` as the one place a unit becomes its dimension and factor. The 2D pass reads its points and stations from it, and splits calls with `CallGraph`'s `Call::parts`. |
| 2.2 | `infer_depth` and `infer_dim_depth` are one walk (`infer_at`): `StaticType { tag, dim, sym, computed }`, the tag following the dimension (`number`, `ValueWithUnits`, `Vector`). `call-argument-type` and `return-type-mismatch` see arithmetic, an element of a vector, a call of a function of the module and a precondition fact. |
| 2.3 | `definition.<p>` is what its precondition established, in the body of the feature that owns it; a specification under a condition establishes nothing, and a parameter the body assigns keeps no fact. `v[i]` on a uniform vector has the element's dimension. A `var` has the dimension of its last assignment, unknown after a construct whose parts may not run, and a sibling branch does not see what another assigned. |
| 2.3 | `FunctionDimSummaries` (`scope/dims.rs`): each called function is read once as its callers see it, over the call graph and to a fixed point across cycles; it records, per parameter, the dimensions its value is added to and the pairs that must share one, from code that surely runs only. A call is reported under `mixed-unit-vector` or `unit-dimension-mismatch` when every overload of its arity fails: `vector(0, 0, 0)` passed to a helper that adds `origin` to it is caught at the call. |
| 2.3 | The Standard Library's vector dimensions are data (`units::ResultDim`, `std_result_dim`): `vector`, `zeroVector`, `normalize`, `perpendicularVector`, `norm`, `squaredNorm`, `dot`, `cross`, `angleBetween`, each from its own definition. |

Deviations, each with its evidence:

* `definition-field-type` stays on literal values. The Standard Library passes `2 * PI` to
  `opRevolve.angleForward`, which it documents as `ValueWithUnits` (`primitives.fs`), so a
  computed value checked against the documented type is a false positive (`StaticType::computed`).
* The declarative vector contracts (`plane(origin: LengthVec, …)`, `skLineSegment`,
  `opExtrude.direction`) are not reporting rules. The Standard Library's own source does not
  keep them, so they are inference knowledge at most. `ZERO_VECTOR` is not added: it does not
  exist in the Standard Library.
* The summaries are not one pass. A function outside every call cycle is read once its callees
  are; a cycle is read until it settles (at most six rounds) and is dropped when it does not.
* A `ValueWithUnits` satisfies `is map` (`ValueWithUnits` is a map), so `compatible` treats it
  as a map and as no other standard type.
* `ConstEval` folds no enum value, and it replaces the folding of `geometry2d.rs` only (below).

Evidence: the 15 guardians of `static_type_dims.rs` fail on the phase-1 source except the 3
controls, and all pass now; three guardians written from reading the new code, one of them the
fifteenth, failed before their fixes. The complete gate passed on the final tree: 319 tests in
debug and 319 in release, none ignored; the 76 recorded Onshape checks; the corpus identical to
`v21` and `v21map`; the four mutation suites identical to their baselines; peak RSS 167,584 KiB.
The five recorded ORCA snapshots and the delivered examples are byte-identical to the phase-1
build. Against that build the corpus lost nothing and gained six findings:
`unit-dimension-mismatch` at `decalUtils.fs` 234 and 236, in each of the three reports of the
std copy.

Carried over:

* Phase 3 owns what belonged to no phase (assigned 2026-12-13; the row of section 5 says so):
  spine Phases 3–5 (section 4, Layer 1), where `operations.rs` still folds with its own
  `StaticVal` and reads no `CallGraph`, `geometry2d.rs` still resolves callees with its own
  table, `bounds.rs` has its own view of a spec and shares only `is_spec_map` with
  `PreconditionFacts`, and `FunctionDimSummaries` is returned by `scope::check` and read by no
  other pass yet; and Layer 4.3 (which key of a section table is the station, the spacing
  threshold only where the unit is known, collinear overlaps and pinch points). The five
  evaluators of F1 are now three folders (`ConstEval`, `StaticVal`, the interpreter's) and the
  one type walk.
* No longer open: a vector plus a scalar is reported since the live session of 2026-12-13,
  under `unit-dimension-mismatch` (CHANGELOG, "The live session of 2026-12-13"). That session
  also found the account's parser at 3149, re-ran the 76 recorded checks against it and
  recorded Onshape's silence on these sums as check 53.

What the two phases taught, for the next ones: measure against a pristine checkout, not an
intermediate build; treat a plan's fix as a hypothesis until a guardian fails on the old code;
write the guardian before integrating; run the rustdoc step locally before the gate; never
retype unchanged code (thread new parameters with a script and diff); and write the invariants
into the code, since a compacted context loses them. Phase 2 added three: a guardian written for
a suspected defect can pass for a reason of its own (the units are collected in reverse source
order; a vector against a scalar is "unknown"), so find out why it passed before moving on;
read the new code through once more after the tests are green, which found three latent defects
no failing test pointed at; and expect the pinned sets (the Standard Library's warnings, the
fixtures) to move when a rule broadens, and classify each move. Phase 3 added four: a plan's
claim about the runtime is a hypothesis like its fix (a `UNION` does not destroy its later tools;
`geomOperations.fs` says why); measure a parity where it can be seen (the third-party corpus never
redeclares an imported symbol: a constructed matrix shows the `--no-std` gap, 818 of 19,158); a
replacement cut between two anchors removes whatever lies between them (the extractor's helper
functions, caught by the gate's test of the tool, by nothing else), so a tool's own tests run
before the tree is called final; and a mode is what the configuration resolves, not what the test
calls it (the index mode asked for with a std copy configured ran on the source, and every
comparison agreed). The second round of Phase 3 added two: a guardian that stays silent is worth
what its mutations show (two conditions had no case until a mutation survived: a reassigned
parameter, a value given after the use); and write a guardian's case inside the model's reach,
not from the idiom (an ID built from a loop counter is outside the model, so a case using it
passed with nothing new behind it). And a condition no mutation needs is removed, not kept
(the per-use dedupe beside the one `lib.rs` already does). The third round of Phase 3 added three:
a rule's exemption read from Onshape's silence needs the cause of the silence before it is kept
(the two silent studios imported a library older than the names, and the whole exemption fell);
lint a check file from its final bytes before its live run, since a header that is wrong costs a
second session in the studio (three were); and name a line in a check header by what stands on
it, not by number, for the header's own length moves the code. The fourth round added three: a
tool's post-condition is worth more than the status its request returns (the cleanup's after-check
found a delete that deleted nothing); a probe returns what it measured before it takes the next
step (the first one lost its report in the one call that threw); and a write rule read closely
often already permits the observation (a scratch Part Studio is a scratch tab).

#### Phase 3: layers 3.2, 3.3 and 5.1, and two points of 4.3, complete (2026-12-14); the rest carried over

| Layer | Delivered |
|---|---|
| 3.3 | The lifecycle of a body (`BodyEnd`): one deleted by `opDeleteBodies`, or consumed as a tool of a `SUBTRACTION` / `SUBTRACT_COMPLEMENT` whose `keepTools` is off, is not found by a later `qCreatedBy` on a path that leads to the query (`invalid-operation-body-query`). A later tool of a `UNION` is not reported: each merged group keeps its earliest tool's identity, and which tools merge is geometry. |
| 3.2 | The helper summaries in one pass over `CallGraph::order` (a unit in a cycle has none); `Context` and `Id` parameters by type at any position, by name without one (`Roles`); a helper returning a `Query`, a body returned through a `const`, `for (var x in p)` over a parameter array; a helper read to do nothing is `inert`. |
| 4.3 | The station of a section table: the only numeric key, else the only one whose value differs between sections (`station_key`); a station may be a length (`Station`); `loft-section-tight-spacing` only where the stations are known in millimeters: lengths, or bare numbers the module multiplies by a length unit where it uses the key (`station_units`). |
| 5.1 | `reexports` and `source_modules` in `std_index.json` (`extract_std_index.py --reexports`, a gate step); `std_fallback_collides` over the transitive closure; a module of the source is not `unknown-std-module`. `--no-std` and `--std` agree on 19,158 of 19,158 comparisons where the source has the symbol (818 disagreed before). |

Evidence: 19 new guardians (16 that report a change, each red on the previous source, and 3
controls); 340 tests in debug and 340 in release, none ignored; the corpus at `v22` / `v22map`
(four `unknown-std-module` infos removed, nothing added; no third-party studio has a section
table the change moves); the ORCA snapshots and the examples byte-identical; the complete gate
passed (`runs/gate-20261214-124839`: the 77 recorded Onshape checks, the four mutation suites
identical, peak RSS 167,556 KiB).

Carried over from these first rounds:

* Spine Phases 3–5: `StaticVal` in `operations.rs` still folds on its own (ConstEval replaces
  only numbers and strings there, if at all); `geometry2d.rs` still has its own callee table
  (`Callees`, `ProfileFlow::resolve`) beside `CallGraph`; `bounds.rs` has its own view of a
  specification; `FunctionDimSummaries` is read by no other pass.
* Layer 4.3, its third point: `first_self_intersection` tests strict proper crossings only.
  Collinear overlaps of non-adjacent edges and a vertex on a non-adjacent edge are not detected.
  Decided on evidence in the fourth round below: two loops touching at a point are two valid
  regions, and neither is to be reported. The station key and the unit of the station are done
  (`station_key`, `station_units`); not done there: the key the loft helper reads, where a table
  has two numeric keys that both change.
* Layer 5.1's Onshape probe: local `var`/`enum`/`type` against imported `const`/`enum`/`type` (the
  `GKind::Const`-only heuristic). Done in the third round below.
* Not decided by evidence: an `INTERSECTION` keeps one tool's identity and is not reported
  (the reasoning for a `UNION`'s later tools). Done since, in the second round below: a
  `var`-carried query, and a helper's deletions and consumptions for its callers.

#### Phase 3, second round: the body a `var` carries, and what a helper ends for its caller (2026-12-14)

Layer 3.3 carried two steps further: two behaviour changes under `invalid-operation-body-query`.

| Delivered |
|---|
| A query read through a `var` is checked at each use when the `var` was written exactly once, before the use and on a path that leads to it (`VarWrite`, `carried_sites`): the value is read through a union, a filter and other `var`s written once, and reported on the line of the use. A `var` written again anywhere, or by a function of the body, is not read. |
| What a helper ends of the bodies it is given (`HelperSummary::body_end_params`): `qCreatedBy` of a parameter, or of an element of an array it loops over, as what `opDeleteBodies` deletes or as the tools of a consuming boolean, through `qUnion` only, ends the caller's bodies at the call (`BodyEnd`) where the helper does it for certain: at its own top level after no exit that depends on a condition, or once for every element of the array with nothing that cuts an iteration short; never for a parameter the helper assigns, or whose loop variable it assigns to. A helper that only calls such a helper hands the ending on to its own caller (`record_param_end`). |

Evidence: 5 new guardians (3 that report, each red on the previous source; 2 that keep silent,
and each of the 14 conditions they rest on was mutated to confirm its case fails); 2 fixture cases
in `operation_relations.fs`, red on the previous source; 345 tests in debug, none ignored; the
corpus identical to `v22` / `v22map`; the 7 recorded outputs identical; the complete gate passed
(`runs/gate-20261214-213515`: 345 tests in debug and 345 in release, none ignored; the recorded
Onshape checks; the four mutation suites identical; peak RSS 167,556 KiB).

Carried over from this round:

* A `var` given its value more than once (a union built with `append` in a loop) is not followed.
* What a helper ends is carried for two shapes only, in the helper itself or in a helper that
  only hands the bodies on. Not carried: an operation in a branch or a nested loop, a
  conditional exit ahead of it, an index loop over the array, a filter or an intersection over
  the query, the tools of an `INTERSECTION`.
* An ID with a part built at runtime (`id + ("one" ~ i)`) is outside the model: neither a body
  made under it nor its end is read.
* The corpus shows that this round reports nothing false, not that it reports something true: a
  scan of its 696 files finds no function that passes a parameter's bodies to a deletion or a
  consuming boolean, and none of its 280 `var`-held body queries names a body that stopped
  existing.
* Spine Phase 4 (retiring the 2D pass's own callee tables) is not behaviour-identical, so it is
  a behaviour change to make on purpose, with guardians. `Callees` treats a name as shadowing
  when it is declared anywhere in the top-level body, nested functions' parameters included, or
  is a module function or predicate (`local_overloads`, which leaves out const-held functions);
  the call graph's units leave nested functions' parameters out and count const-held functions
  and lambdas as named units. `ProfileFlow` has its own unit set (`top_level_bodies`) and its
  summaries keyed by it. The two differ on valid code: a Standard Library call in a function
  that also defines a nested function with a parameter of that name.

#### Phase 3, third round: a declaration beside an import of the same name (2026-12-21)

Layer 5.1's Onshape probe, made live: three behaviour changes on purpose, under
`duplicate-imported-top-level`, `unused-declaration` and `unknown-enum-member`.

| Delivered |
|---|
| A top-level declaration beside a symbol the imports make visible is a duplicate whatever its kind (`ModuleModel::imported_collision`, `duplicates_import`): an enum, a type, a constant or a feature definition beside any imported symbol, a function or a predicate beside an imported value; a function beside an imported predicate and a predicate beside an imported function do not share a name. A function beside a declared function and a predicate beside declared predicates overload them, and operators overload by design. |
| What the library declares under a name is read from its source: `callable_values` in `std_index.json` (143 names), the documented functions and predicates it exports as constants (`StdIndex::is_callable_value`). |
| The version of each import decides whether the library exported the name (`imports_seeing`, the name history): a file over an old library has no collision with a name that library lacked, whatever its header says. |
| A declaration that duplicates an import is unused to Onshape though referenced, and an enum's members are the import's. |

Evidence: 9 guardians in `duplicate_imported_top_level.rs`, each asserted equal in `--std` and
`--no-std` (8 report a change, each red on the previous source; the overload control passes on
both); 12 live checks, 54a-54l (89 recorded); 354 tests in debug and 354 in release, none
ignored; the corpus identical to `v22` / `v22map`; the 7 recorded outputs byte-identical to the
previous source's build.

Carried over from this round:

* Onshape-only, not reported: at the uses of a colliding name, "Multiple declarations for X."
  (red beside an imported enum; yellow beside a type and at the call of a local function named like
  an operation), with "Expected constant or enum: X", "Variable X not found." and "Multiple
  different type declarations for X." beside a type (checks 54i, 54j, 54l). A round of its own:
  the severity depends on the kinds on both sides and on the form of the use, and three cells are
  observed.
* The linter checks a member access of a type name nowhere (`Vector.X`, and `Color.BLUE` with
  `Color` the std type).
* Mixed std versions in one module are not observed: the editor did not settle on them.
* `top-level-var` prints one text; Onshape's expecting set of the second and later such line
  lacks `'import'` (check 54k), a detail of the parser's error recovery.

#### Phase 3, fourth round: run time without Monitor, and the pinched profile decided (2026-12-21)

No rule, severity or schema changed. Layer 4.3's third question is answered by the first
run-time record (check 55).

| Delivered |
|---|
| A channel to run time in the harness: the probe's bytes in a scratch Feature Studio, its features inserted in a scratch Part Studio of the verification document, the notices panel read after regeneration; `results.runtime_run`, `check.py runtime`. Both scratch tabs deleted by element id (`studios.mjs`: the Element API's delete, the permanent elements the document holds, the element list after the call as the only proof). |
| The answer: profiles that touch (a shared vertex, a vertex on another loop's edge, collinear edges overlapping, a crossed loop, tangent circles, a polyline returning to a vertex of its own) are two regions with their exact areas and none fails to regenerate; a region whose inner loop touches the outer one does not extrude alone. |
| Recorded: an Id joined with `~` is a string (the linter's warning is right; the editor is silent, the Part Studio's compile warns, the call fails at run time). |

Evidence: check 55, its static run and its run-time record of the same bytes (90 recorded
checks); 8 tests in `studios.test.mjs`; the document back to its 30 elements.

Carried over from this round:

* A hole pinched to the boundary (a region whose inner loop touches its outer loop) fails to
  extrude alone and is not reported: the linter's point tables model no region with an inner
  loop.
* Onshape-only, not implemented: a function named as a value ("Cannot reference function X as a
  variable."), and the regeneration-time parameter contracts (`VolumeAccuracy` must be `HIGH`).
* The three run-time questions of `tests/onshape/pending/` (case 12 with Monitor, the
  regeneration halves of checks 14 and 21b): the channel exists now; the probes are not written.

#### Phase 3, fifth round: the fact spine (2026-12-22)

Layer 1, spine Phases 3–5, as the steps of `PHASE3_PLAN.md` in the order its review gives:
1, 2, 3, 6, 9, then 4b, 5, 7a, 7b and 8; then, in the live session of 2026-12-22, the second
half of 7b (a pipe's bound spec) and 4a, each after the check that decided it. No rule,
severity or message changed, and no baseline moved.

| Delivered |
|---|
| `ConstEval` is the one constant folder. It folds enum members and `undefined` (step 1); a ternary, the six comparisons, `&&`, `||`, `??`, `%`, `^` and the element of a known array (step 7a); the operation pass folds its literals through it and `StaticVal` keeps the IDs, the queries and the flow state (step 2); the bounds pass reads the numbers of a range through it, and the interpreter clone it kept for that is gone (step 7b). A table of 43 expressions is read alike by the folder and by the interpreter, and both refuse the same 10. |
| `CallGraph` is the one resolution of a callee. The 2D pass's `ProfileFlow` runs on its units: named functions, functions a constant holds and lambdas; a predicate is not a unit it follows (step 5, behaviour identical). The inline chain checks read a body wherever it is declared, nested or held by a constant (step 4b), and resolve each callee where it stands through the call graph: shadowed by the declarations of a unit whose body holds the position, and of that unit's holders, so a nested function's parameters are in scope in that function alone (step 4a, check 57); the pass's own collector of a body's declarations is gone. A helper summary is read once per body by the call graph's test of uniqueness, and a function a constant holds is a helper (step 3). |
| `PreconditionFacts` is the one discovery of a feature's parameter specifications. Every site is recorded with its kind, the parameter, an element of it or a member of one, whether it surely runs, is negated, or stands in a predicate the precondition calls (step 6). `bounds.rs` validates the quantity sites from it, once per specification and where Onshape's analysis reads them: at a call and through a pipe, whose receiver is the parameter (step 7b; checks 56 and 56b), and the call check leaves a pipe's spec to it as it leaves a call's. `feature.rs` takes each parameter's kind from the shared classifier, `facts_ir::applied` with `module_predicate` and `is_predicate` (step 8): its quantity-predicate list and its own copies of those conditions are gone, and a control holds the two readings to one kind per specification. |
| `FunctionDimSummaries` has no reader outside the scope pass; `scope::check` returns nothing (step 9). |

Evidence: 48 tests added (402 in debug and 402 in release, none ignored; 354 at `44964d0`);
each step's conditions mutated one at a time against them (9 in 4b, 9 in 5, 29 in 1, 2, 3 and 6,
13 in 7a, 14 in 7b and 16 in its second half, 27 in 8, 9 in 4a: five survivors kept on
purpose, below, four conditions that rested on nothing removed, every other mutant caught);
after each step the corpus
identical to `v22` / `v22map` and the four mutation suites identical to theirs; the 7 recorded
outputs byte-identical to the head commit's build; of the 79 probe cases 72 lint as at the head
commit and 7 moved as the plan predicted (`a1d_const_number_delete`, `a1e_binop_number_delete`:
`invalid-operation-body-query`, step 2; `g14_inline_in_const_fn`, `g14b_const_fn_draw`:
`sketch-polygon-self-intersection`, step 4b; `g1_nested_param`, `g1c_nested_param_vector_only`
and `g15_lambda_param`: the same, step 4a), one fixture gained a feature for the first of
those readings, and the fixtures, the 187 check and case files and the 233 examples are pinned by
the gate's tests and, from step 5 on, were linted in both std modes after each step with no
difference from one step to the next; the 95 recorded checks verify.

Recorded choices. No answer had come when a step depended on one, so each took the option that
changes the least behaviour:

1. A predicate's body is not a unit of the 2D pass (decision 1): the review's recommendation,
   and no live check says a predicate draws. Measured on the final tree, with the kind filter
   removed from the pass, two probe cases move: `g10_predicate_helper` and `s5_predicate_loop`,
   each gaining the crossing beside its `predicate-declaration`. `g10b_predicate_helper.fs`, the
   case the live check was to run on, does not move: it draws through explicit indices
   (`pts[0]` … `pts[3]`), which the pass follows only through a loop over the ring, so the same
   body written as a function is 0 too. That case cannot tell a predicate from a function for
   this pass, and its body ends in `return true;`, which Onshape refuses at parse. The live
   session of 2026-12-22 ran another case, a predicate whose body is four `skLineSegment`
   statements and `true;` (check 58): the editor accepts it in silence. Whether regeneration
   draws what it wrote is not observed; that needs a feature inserted in a Part Studio, which
   is the owner's decision each time. Decision 1 stays the review's until then.
2. `ConstEval` learned ternaries, comparisons and boolean logic (decision 2): both authors
   recommended it. Beyond the plan's list it learned `%`, `^`, `??` and indexing (the numbers of
   a range may be written with any of them: `10 % 6`, `2 ^ 3`, `LIMITS[0]`).
3. A bad bound spec written as a pipe is validated (decision 3), as both authors
   recommended, after its live check: 56 and then 56b, in the session of 2026-12-22, found
   Onshape analysing a pipe's spec as a call's, marker for marker, and silent for a good spec
   without its tag. The bounds pass validates the pipe sites the facts record, and the call
   check leaves a pipe's spec to it as it leaves a call's. Until the session the pass took the
   option that changed the least.
4. The `FunctionDimSummaries` return is removed (decision 4).
5. The corpus did not move (decision 5): no baseline was advanced.
6. Commits: asked for on 2026-12-22, after the round was recorded. Each step is one commit on
   `master` in the order above, and each passed the quick gate on its own tree as the step
   ended (the gate logs are `runs/p3/gate-NN.log`); the patches they were split from are
   `runs/p3/step-NN.patch`, each step's own `runs/p3/step-NN.only.patch`. After the live
   session's evidence (`77a418a`) came the second half of 7b (`3a430a3`) and 4a (`8d0f21f`), each
   gated on its own tree as it was committed. Pushed at the close-out of 2026-12-23, on
   the owner's request.

Carried over from this round:

* The live session of 2026-12-22 (on the owner's written authorization for that session
  alone; parser 3149, build `1.225.1002124`; buffer runs only, the document's 30 elements
  intact) added checks 56, 56b, 57, 58 and 58b and decided decision 3 and step 4a. Open from
  it: whether a predicate's body draws at regeneration (decision 1, above), and `return` in a
  predicate (below).
* Two conditions of step 5 that no test tells from their opposite, kept as they were: a unit
  draws (`has_sketch`) by the name it declares, where reading it by what the name resolves to
  changes no test (step 4a left it as it was: it touched the chain checks alone); and a
  callee named through a namespace is followed,
  where leaving it unread changes no test (it needs a case).
* Two conditions of the operation pass that no finding rests on, kept as they are: `ANY_ID` is
  the wildcard only where the module sees it as the Standard Library's (a module that cannot
  see the name cannot see the operations either, in the pass's reading); and
  `helper_summaries` gives a name of several functions no summary, which each of its two readers
  (`local_helper`, the 2D pass's `local_function`) refuses by itself (step 4a's mutation run
  found the 2D copy's refusal alone invisible, as it was before the round). The one-helper
  rule is stated three times; one of the three could go.
* A callee in parentheses in a precondition: the facts record a site, the feature pass declares
  no parameter for it and the bounds pass validates nothing there. Not observed in Onshape
  (`02c` has no such case); when it is, one reading is chosen and the other follows. The facts'
  line is pinned as it is.
* A predicate whose body holds `return`: decided the next day on the evidence of check 58b
  (below, "The fifth round's two open decisions").
* The bounds pass no longer reads a quantity call inside a lambda of a precondition (the facts
  reader treats a lambda's body as another unit), nor one on `other.a` where `other` is neither
  the definition nor an alias of an element: no measured set holds either.
* The review asked `feature::check` to take the facts. It takes none: the pass and the facts
  share the classifier (`applied`), and the pass keeps its own statement walk, which its
  text- and annotation-specific diagnostics need. The agreement control is what holds the two
  readings together.
* `Evaluator::local` stays for the folder's differential test, its only reader.
* `runs/mutation-p2b/results.json` is not the recorded baseline (six differences older than
  this round): compare a fresh run against a fresh run.

#### The fifth round's two open decisions (2026-12-23)

The owner directed that the decisions the round left open be settled by experiment on Onshape,
following the recommendations. The browser was signed out when the work began. A sign-in is each
session's own to authorize, and no answer came to the request for this one, so the live part
waits; what the evidence already recorded settles is done.

| Delivered |
|---|
| `predicate-return` (Error): a `return` in a predicate's body, or in the precondition of a function, red at the start of the statement in Onshape's wording, "Return statements are not allowed within predicates or preconditions." (check 58b). The third of its family, after `predicate-declaration` and `predicate-side-effect`. A lambda or a function expression written inside a predicate keeps `return`, as any function's body; a feature precondition keeps the feature pass's notice. |

Evidence: one fixture, `tests/fixtures/fail/predicate_return.fs`, red before the rule and green
after; 5 mutations of the rule's conditions, all caught (the fixture and the recorded checks); of
the 79 probe cases 8 moved, each a `return` in a predicate, which Onshape refuses as it refuses
58b; check 58b's expectation now holds its notice; the corpus (`v22` / `v22map`) and the four
mutation suites identical; the other 186 check and case files, the other 71 fixtures and the 233
examples identical; 402 tests in debug and 402 in release, none ignored; 95 recorded checks
verify.

Carried over:

* Pending check 59 (`tests/onshape/pending/59-predicate-return-forms.fs`): the forms the rule
  reads from 58b's wording (bare, under an `if`, the precondition of an ordinary function) and the
  forms it leaves alone (inside a lambda written in a predicate, outside every function, a feature
  precondition, a precondition that calls a predicate holding `return`). Its record may narrow
  the rule. It holds one question of its own: the linter warns a spec map without its tag inside
  a predicate a precondition calls, where it accepts one in the precondition itself.
* Pending check 60 (`60-predicate-draws-runtime.fs`): whether regeneration executes the drawing
  statements of a predicate's body (decision 1). It is written as check 55 was and needs the
  scratch-tab route. Until it runs, decision 1 stays the review's. The two probe cases that
  following a predicate would move (`g10_predicate_helper`, `s5_predicate_loop`) hold `return
  true;` and are refused by Onshape at parse, as this rule now says: only a predicate that ends
  in a bare `true;` can draw (check 58), and no probe case holds that form.
* Check 58b's header predates the rule: its LINTER and DECISION lines are rewritten at its next
  live run.

#### Phase 4: not started

---------------

## Appendix

### Worklog

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fs-analysis/src)

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fs-analysis/src/scope)

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fs-lint/src)

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fs-interp/src)

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fscript/src)

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fs-analysis/src/units.rs)

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fs-analysis/src/geometry2d.rs#1-1), lines 1 to 400

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fs-analysis/src/lib.rs#150-150), lines 150 to 350

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fs-lint/src/lib.rs#1-1), lines 1 to 250

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fs-analysis/src/rules.rs#1-1), lines 1 to 220

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fs-analysis/src/geometry2d.rs#395-395), lines 395 to 750

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fs-analysis/src/scope/calls.rs#380-380), lines 380 to 600

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fs-analysis/src/scope/mod.rs#1-1), lines 1 to 100

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fs-analysis/src/rules.rs#315-315), lines 315 to 550

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fs-analysis/src/model.rs#720-720), lines 720 to 780

Ran terminal command:  git log -n 10 --stat --no-pager

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fs-analysis/src/scope/calls.rs#595-595), lines 595 to 750

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fs-analysis/src/scope/mod.rs#680-680), lines 680 to 1050

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fs-lint/src/lib.rs#250-250), lines 250 to 550

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fscript/src/main.rs#1-1), lines 1 to 250

Ran terminal command:  git --no-pager status -s && git --no-pager log -n 6 --oneline

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fs-analysis/src/operations.rs#1100-1100), lines 1100 to 1600

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fscript/src/main.rs#280-280), lines 280 to 480

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fs-analysis/src/bounds.rs#1-1), lines 1 to 140

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/tools/onshape/driver.mjs#432-432), lines 432 to 432

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/docs/superpowers/plans/2026-12-13-offline-false-clears-remediation.md)

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fs-analysis/src/operations.rs#590-590), lines 590 to 900

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fs-analysis/src/model.rs#390-390), lines 390 to 500

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fs-lint/src/lib.rs#520-520), lines 520 to 750

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fs-analysis/src/scope/mod.rs#960-960), lines 960 to 1150

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fs-analysis/src/scope/mod.rs#1150-1150), lines 1150 to 1290

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fs-analysis/src/operations.rs#150-150), lines 150 to 350

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fs-analysis/src/geometry2d.rs#680-680), lines 680 to 854

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fscript/tests/false_clears_regression.rs)

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/docs/ARCHITECTURE.md)

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fs-analysis/src/scope/calls.rs#175-175), lines 175 to 255

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fs-analysis/src/scope/mod.rs#540-540), lines 540 to 680

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fs-analysis/src/operations.rs#890-890), lines 890 to 1100

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fs-lint/src/lib.rs#680-680), lines 680 to 780

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fs-analysis/src/scope/mod.rs#300-300), lines 300 to 410

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fs-analysis/src/lib.rs#1-1), lines 1 to 120

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fs-analysis/src/operations.rs#460-460), lines 460 to 590

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fs-analysis/src/operations.rs#1-1), lines 1 to 100

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fs-analysis/src/model.rs#185-185), lines 185 to 260

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fs-analysis/src/operations.rs#1375-1375), lines 1375 to 1430

Read [](file:///home/dabajabaza/Documents/Workspace/feature-script-parser/crates/fs-analysis/src/operations.rs#1580-1580), lines 1580 to 1760


