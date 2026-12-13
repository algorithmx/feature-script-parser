# Offline FeatureScript Examiner Remediation Plan (False All-Clears B1–B2, A1–A5)

**Date:** 2026-12-13
**Status:** Completed and verified via `tools/gate.sh` (all quick, corpus, mutation, and RSS gates green)
**Anchor Evidence:**
- `examples/orca/false-clears/ONSHAPE_FALSE_CLEARS.md`
- `examples/orca/investigation-report-false-clears-root-causes.md`
- `examples/orca/FALSE_CLEARS_ROOT_CAUSE_REPORT.md`
- `docs/EXAMPLE_ROUND_DYNAMIC_SUPPRESSION_REVIEW.md`

---

## 1. Design Goal & Scope Decision

**Design Goal:** Provide an **offline, self-contained FeatureScript examiner** (`fscript` / `fs-analysis` / `fs-lint`) that closes every statically decidable and pure-2D-data false all-clear **without using a geometric B-rep kernel** and **without requiring live cloud access**.

### Explicit Scope Boundary

| Tier | Scope | In Scope? | Authority / Mechanism |
|---|---|---|---|
| **Tier 1 — Static Compiler Parity** | Lexer, parser, module/import namespaces, scopes, preconditions, std signatures, version policy | **Yes** | `fs-syntax`, `fs-analysis` (`model`, `scope`, `feature`, `bounds`, `eval`) |
| **Tier 2 — Offline Runtime-Contract & Pure-2D Data Examiner** | Physical unit & vector dimension algebra, interprocedural operation/body-identity provenance, kernel-free pure-2D literal profile/section sanity | **Yes** | `fs-analysis` (`units`, `scope/calls`, `operations`, `geometry2d`) — zero external geometry libraries, `StubKernel` stays geometry-free |
| **Tier 3 — Live Part Studio Regeneration & 3D B-rep Topology** | Executing features in Onshape cloud Part Studios, 3D B-rep surface intersections, Parasolid loft/boolean manifoldness & healing tolerances | **Out of Scope** | Explicitly excluded from the linter/syntax-checker. No live regeneration harness work, no embedded OCCT/Parasolid kernel, no heuristic manifoldness rules |

### Case-by-Case Coverage Matrix (Offline, Kernel-Free)

| Case | Root-Cause Level | Target Outcome After Plan | Rule(s) / Mechanism |
|---|---|---|---|
| **B1** (`LENGTH_BOUNDS` imported collision) | Local logic + `--no-std` omission | **Closed in both `--std` and `--no-std` modes** | `duplicate-imported-top-level` (`Error`, Tier 1) with `StdIndex` fallback when `--no-std` |
| **B2** (`qCreatedBy` on tools-only `UNION`) & **ORCA residual** (loft/union/subtract helpers) | Intraprocedural architectural flaw | **Closed across helper boundaries** | Interprocedural bottom-up summaries in `operations.rs` (`invalid-operation-body-query`, `boolean-union-tools`, `Warning`, Tier 2) |
| **A1** (`vector(0, y0, 0)` + `Length` crash) | Fragmented semantic representation (`bounds.rs` vs `calls.rs`) | **Closed statically** | Shared `units.rs` + `mixed-unit-vector` & `unit-dimension-mismatch` (`Warning`, Tier 2) |
| **A2** (self-intersecting 2D sections, winding flips) | Pure-2D data unchecked by analyzer | **Closed offline (kernel-free 2D math)** | `sketch-polygon-self-intersection` & `loft-section-winding-flip` (`Warning`, Tier 2) |
| **A4** (disconnected `z=9` cavity island) | Pure-2D station continuity unchecked | **Closed offline (kernel-free 2D math)** | `loft-section-disconnected` (`Warning`, Tier 2) |
| **A3** (CCW metacarpal pairwise-span `LOFT_INVALID` with `0.135 mm` spacing) | Mixed: pure-2D station spacing + closed-source Parasolid transition heuristic | **Advisory only (opt-in)** — clean `orca-fingers.fs` still uses pairwise lofts (`INDEX_loft`/`MIDDLE_loft`/`PINKY_loft`) and runtime-filtered `-2.135`/`-2.0` stations, so default-on warnings would false-positive | `loft-section-duplicate-station` (`Warning` on exact duplicates), `loft-section-tight-spacing` & `loft-pairwise-span-union` (`Info`, `allow_by_default`, Tier 2); kernel-specific transition rejection stays outside static guarantee |
| **A5** (`BOOLEAN_NON_MANIFOLD_RESULT`) | 3D B-rep topology (undecidable without kernel) | **Explicitly out of scope (never linted)** | Surfaced transparently via additive `fs-lint/1` `coverage.unverified_kernel_ops` metadata & docs; pinned by boundary regression test |

---

## 2. Global Constraints

- **Clippy & safety invariants** (`Cargo.toml` `[workspace.lints.clippy]`): no `.unwrap()`, no `.expect()`, no `panic!`, no silent `as` casts, no unchecked arithmetic (`saturating_*` / checked ops) or unchecked slice indexing (`.get(...)`) in library code.
- **Formatting:** `cargo fmt --check` (`rustfmt.toml`, max width 140).
- **Zero geometry dependencies:** `Cargo.toml` adds **no** external geometry/CAD crates; `fs-interp`'s `StubKernel` remains geometry-free.
- **Schema compatibility (`docs/JSON_SCHEMA.md`):** `fs-lint/1` is additive-only. Keep all existing diagnostic categories (`syntax`, `structure`, `scope`, `flow`, `types`, `feature`) and never rename or remove existing JSON fields.
- **Clean-artifact invariant:** The delivered Onshape-verified `examples/orca/orca-fingers.fs` (sha256 `ef4c1cdd9976d3c9ee0d56962fa243fcc14a059004397da91f184743ea3f992f`) and all fixed `examples/example-0*.fs` must remain **0 error(s), 0 warning(s), 0 info** under default `fscript lint --std onshape-std-library-mirror --max-warnings 0`.
- **Guardian-test discipline (`docs/GATES.md`):** Every new or hardened rule must have a guardian test that fails on the pre-change code and passes after the change, plus negative controls proving legal idioms stay clean.
- **Documentation sync:** Regenerate `docs/RULES.md` (`fscript rules --markdown`) and keep `docs/ARCHITECTURE.md`, `docs/JSON_SCHEMA.md`, and `.agents/skills/featurescript-cad/SKILL.md` synchronized.

---

## 3. Execution Plan (6 Tasks)

### Task 1: Codify Two-Tier Offline Boundary, Rule Tier Metadata & `fs-lint/1` Coverage Reporting

**Why first:** Establishes the architectural contract so every subsequent rule registers with explicit tier metadata and every blind spot (including `--no-std`, opaque helpers, and unverified 3D kernel operations like A5) is visible rather than hidden behind `exit 0`.

**Files:**
- Modify: `crates/fs-analysis/src/rules.rs`
- Modify: `crates/fs-analysis/src/lib.rs`
- Modify: `crates/fs-lint/src/lib.rs`
- Modify: `crates/fscript/src/main.rs` (if `rules --json` / `--markdown` prints tier)
- Modify: `docs/ARCHITECTURE.md`, `docs/JSON_SCHEMA.md`, `.agents/skills/featurescript-cad/SKILL.md`

**Concrete Changes:**
1. Add `pub enum RuleTier { StaticParity, RuntimeContract }` (serialized as `"static-parity"` / `"runtime-contract"`) to `RuleInfo` in `crates/fs-analysis/src/rules.rs` with builder `.runtime_contract()` (default `StaticParity`), marking existing Tier-2 rules (`boolean-union-tools`, `invalid-operation-body-query`, `pattern-instance-name-count`, `bound-spec-unit-dimension`, `bound-spec-kind`, `call-argument-type`, `return-type-mismatch`, etc.) and exposing `tier` in `fscript rules --json` and `markdown_table()`.
2. Define `AnalysisCoverage` in `crates/fs-analysis/src/lib.rs`:
   ```rust
   #[derive(Clone, Debug, Default, Serialize)]
   pub struct AnalysisCoverage {
       pub std_mode: StdMode, // "std-source" | "doc-index-fallback" | "none"
       pub unresolved_imports: usize,
       pub opaque_operation_helpers: usize,
       pub unverified_kernel_ops: usize,
   }
   ```
   Expose `pub fn analyze_with_coverage(module: &Module, opts: &Options) -> (Vec<Finding>, AnalysisCoverage)` while keeping `pub fn analyze(...) -> Vec<Finding>` intact for backwards compatibility.
3. Add an additive top-level `coverage` object to `fs_lint::Report` (`fs-lint/1` JSON) aggregating per-run coverage counts (`std_mode`, `unresolved_imports`, `opaque_operation_helpers`, `unverified_kernel_ops`) plus a compact summary note in `docs/JSON_SCHEMA.md`.
4. Update `docs/ARCHITECTURE.md` and `.agents/skills/featurescript-cad/SKILL.md` to state clearly:
   - The linter is an offline, self-contained, kernel-free examiner (Tier 1 + Tier 2).
   - Live Part Studio regeneration (Tier 3) and 3D B-rep topology (e.g. `BOOLEAN_NON_MANIFOLD_RESULT`, A5) are outside its boundary.
   - Local OCCT mirror passes are not equivalent to Onshape/Parasolid geometry validation.

**Verification:**
- Unit tests for `AnalysisCoverage` (`std-source` vs `doc-index-fallback`, `unverified_kernel_ops` counting `opBoolean`/`opLoft`/`opSweep` etc.).
- Existing JSON/SARIF schema tests pass unchanged.

---

### Task 2: Harden B1 (`duplicate-imported-top-level`) for Self-Contained `--no-std` Mode

**Why:** In `--no-std` (doc-index-only) mode, `model.std_scope` is `None`, so `duplicate-imported-top-level` currently goes completely silent on `const LENGTH_BOUNDS = ...` even though `StdIndex` knows `valueBounds.fs` exports `LENGTH_BOUNDS`. A self-contained offline examiner should catch this without requiring an external std mirror directory.

**Files:**
- Modify: `crates/fs-analysis/src/model.rs`
- Modify: `crates/fs-analysis/src/stdlib.rs` (if a helper like `has_non_callable_export` / `exported_const` is helpful)
- Modify: `crates/fs-analysis/src/rules.rs` (update rule summary/evidence note for `--no-std` fallback)
- Add/Modify tests: `crates/fscript/tests/example_round/batches_2_3.rs`, `tests/fixtures/std/fail/duplicate_imported_top_level.fs`

**Concrete Changes:**
1. In `crates/fs-analysis/src/model.rs` (`check_structure`, around line 740):
   - Keep the exact `model.std_scope` check when a std copy is loaded (`--std`).
   - When `model.std_scope.is_none() && model.std_visible && model.std_fallback`: consult `StdIndex::get()` for whether `name` is a documented std export (specifically checking `StdIndex` entries so local `GKind::Const` excluding `feature_spans` collides with documented std symbols such as `LENGTH_BOUNDS`).
   - Keep the existing evidence-led exclusions unchanged: do **not** flag local `Function`, `Predicate`, `Operator`, `Enum`, `Type`, `Var`, `defineFeature` constants, or namespaced imports (`Std::LENGTH_BOUNDS`).
2. Verify against the corpus and std-module fixtures under `--no-std` to ensure zero false positives (e.g., if `StdIndex` includes symbols from non-`common.fs` modules that a file did not import, restrict `--no-std` fallback either to symbols from the explicitly imported std modules + `common.fs` re-export closure, or verify zero regressions on corpus/examples). Note: `StdIndex` records `s.module` for every symbol — we can check whether the file imports `onshape/std/geometry.fs` / `onshape/std/common.fs` (which re-export core modules like `valueBounds.fs`, `units.fs`, `vector.fs`) or the symbol's own module!

**Verification:**
- Guardian test: reconstructed `B1-example-07-drafted-enclosure.fs` reports `error[duplicate-imported-top-level]` under **both** `--std onshape-std-library-mirror` and `--no-std`.
- Negative controls: `ENCLOSURE_LENGTH_BOUNDS` (fixed example-07), namespaced `Std::import(...)`, local `enum Color`, local `defineFeature` `extendSurface` all stay clean in both modes.

---

### Task 3: Unified Physical-Dimension & Vector Algebra to Close A1

**Why:** Eliminates the architectural fragmentation between `bounds.rs` (`UNITS`/`Dim`) and `scope/calls.rs` (`infer_depth`), catching `vector(0, y0, 0)` and `number + ValueWithUnits` statically without evaluating feature bodies.

**Files:**
- Create: `crates/fs-analysis/src/units.rs`
- Modify: `crates/fs-analysis/src/lib.rs` (declare `mod units;`)
- Modify: `crates/fs-analysis/src/bounds.rs` (re-use `crate::units::{Dim, UNITS, unit_dim}`)
- Modify: `crates/fs-analysis/src/scope/mod.rs` (store optional `ExprDim` on `Local`, check binary `+`/`-`)
- Modify: `crates/fs-analysis/src/scope/calls.rs` (infer `ExprDim` across literals, unit constants, unary `-`, binary arithmetic, `vector(...)`, `[...] as Vector`, casts, and std unit-returning functions)
- Modify: `crates/fs-analysis/src/rules.rs` (register `mixed-unit-vector` and `unit-dimension-mismatch`)
- Add fixtures: `tests/fixtures/fail/mixed_unit_vector.fs`, `tests/fixtures/fail/unit_dimension_mismatch.fs`, `tests/fixtures/pass/vector_unit_scaling.fs`

**Concrete Changes:**
1. Create `crates/fs-analysis/src/units.rs` owning `Dim` (`Unitless`, `Length`, `Angle`, `Area`, `Volume`, `Other`) and `UNITS` (moved cleanly from `bounds.rs`), plus:
   ```rust
   #[derive(Clone, Copy, Debug, PartialEq, Eq)]
   pub enum ScalarDim {
       /// Bare FeatureScript `number` (literal or `is number`), NOT a `ValueWithUnits`.
       BareNumber,
       /// A `ValueWithUnits` with a known physical dimension.
       Quantity(Dim),
       /// A `ValueWithUnits` whose specific dimension is unknown (e.g. parameter `is ValueWithUnits`).
       AnyQuantity,
   }

   #[derive(Clone, Copy, Debug, PartialEq, Eq)]
   pub enum VectorDim {
       Uniform(ScalarDim),
       Mixed,
   }

   #[derive(Clone, Copy, Debug, PartialEq, Eq)]
   pub enum ExprDim {
       Scalar(ScalarDim),
       Vector(VectorDim),
   }
   ```
2. Inference rules (strictly conservative — anything uncertain returns `None`):
   - Numeric literal (`0`, `1.5`) or `is number` param/var → `Scalar(BareNumber)`.
   - Std unit constant (`millimeter`, `meter`, `inch`, `degree`, `radian`, `unitless`, ...) → `Scalar(Quantity(dim))`. Note: `unitless` in `units.fs` is a `ValueWithUnits` (`{ "value": 1, "unit": {} } as ValueWithUnits`), NOT a bare `number`, so `Scalar(Quantity(Dim::Unitless))` correctly distinguishes it from `BareNumber`!
   - Param/const typed `is ValueWithUnits` (like `y0 is ValueWithUnits` in A1) → `Scalar(AnyQuantity)`.
   - Unary `-x` / `+x` → preserves `x`'s `ExprDim`.
   - Multiplication / Division:
     - `BareNumber * Quantity(d)` / `Quantity(d) * BareNumber` / `Quantity(d) / BareNumber` → `Scalar(Quantity(d))` (`0 * millimeter` → `Quantity(Length)`).
     - `BareNumber * AnyQuantity` / `AnyQuantity * BareNumber` / `AnyQuantity / BareNumber` → `Scalar(AnyQuantity)`.
     - `Vector(Uniform(BareNumber)) * Quantity(d)` or `Quantity(d) * Vector(Uniform(BareNumber))` → `Vector(Uniform(Quantity(d)))` (**critical**: makes `vector(0, -8.5) * millimeter` clean and properly typed as a Length vector!).
     - `Vector(Uniform(BareNumber)) * AnyQuantity` → `Vector(Uniform(AnyQuantity))`.
     - `Quantity(d) / Quantity(d)` → `Scalar(BareNumber)` (wait: in `units.fs`, `Length / Length` returns a bare `number`! Verify against `onshape-std-library-mirror/units.fs` before implementing; if uncertain, return `None` to stay conservative).
     - `BareNumber * BareNumber` / `BareNumber / BareNumber` → `Scalar(BareNumber)`.
   - Addition / Subtraction (`+`, `-`, `+=`, `-=`):
     - Same `ScalarDim` (or `Quantity(d)` + `AnyQuantity`) → preserves dimension (`Quantity(d)`).
     - `BareNumber` combined with `Quantity(_)` or `AnyQuantity` → emit **`unit-dimension-mismatch`** (`Warning`, category `"types"`, Tier 2).
     - `Quantity(d1)` combined with `Quantity(d2)` where `d1 != d2` → emit **`unit-dimension-mismatch`**.
     - `Vector(Uniform(s1))` combined with `Vector(Uniform(s2))` → apply the exact same compatibility check element-wise (`Vector(Uniform(BareNumber)) + Vector(Uniform(Quantity(_)))` emits **`unit-dimension-mismatch`**).
   - `vector(e1, e2 [, e3])` and `[e1, e2 [, e3]] as Vector`:
     - Infer `ScalarDim` of each element.
     - If one element is `BareNumber` and another is `Quantity(_)` or `AnyQuantity` → emit **`mixed-unit-vector`** (`Warning`, category `"types"`, Tier 2) at the offending argument (or call), and infer `Vector(Mixed)`.
     - If two elements are `Quantity(d1)` and `Quantity(d2)` with `d1 != d2` → emit **`mixed-unit-vector`**.
     - If all elements agree on `s` → infer `Vector(Uniform(s))`.
   - Known std vector constants (`X_DIRECTION`, `Y_DIRECTION`, `Z_DIRECTION`) → `Vector(Uniform(BareNumber))`; `ZERO_VECTOR` → `Vector(Uniform(BareNumber))` (verify in `vector.fs` before coding!).
   - Local `const`/`var` declarations record inferred `ExprDim` in `Local` (invalidated to `None` on reassignment to a different/unknown dim for `var`).
   - Simple parameter-summary propagation (optional, 1-hop): when a local helper takes untyped/Vector param and performs `param + offset` with a known-dimensioned vector, or caller passes `Vector(Uniform(BareNumber))` alongside `Vector(Uniform(Quantity(_)))` — wait: A1's `vector(0, y0, 0)` is *already* caught directly by `mixed-unit-vector` at line 330 and 337 without needing cross-function vector inference! Still, propagating `ExprDim` on `const` globals (like `const OFFSET = vector(0, 0, 10) * millimeter;`) gives immediate value across features.

**Verification:**
- Guardian test: pre-fix A1 snapshot (`examples/orca/linter-logs/123-all-fingers-completion/input-orca-fingers.fs`) reports `warning[mixed-unit-vector]` at lines 330, 337 (and middle/pinky equivalents).
- Negative controls: delivered `examples/orca/orca-fingers.fs` (`0 * millimeter`), `vector(0, -8.5) * millimeter`, `vector(0, 0, 1)`, `millimeter + meter` (both `Length`), `1 + 2` all produce **0 findings**.
- Corpus check: run against `onshape-std-library-mirror` and third-party corpus to verify zero false positives on std math helpers (`vector.fs`, `units.fs`, `matrix.fs`).

---

### Task 4: Interprocedural Operation/Body Provenance Summaries in `operations.rs` (B2 Residuals)

**Why:** Eliminates helper blindness in `operations.rs`. Currently, factoring `THUMB_unionBodies`, `INDEX_loft`, or `THUMB_subtractBodies` turns their IDs into `StaticVal::Unknown` + `OpaquePrefix` and disables `check_query` inside helpers. This directly resolves the ORCA `verification_gaps` entry ("tools-only UNION attribution for loft helpers") offline.

**Files:**
- Modify: `crates/fs-analysis/src/operations.rs`
- Modify: `crates/fs-analysis/src/lib.rs` (thread `opaque_operation_helpers` & `unverified_kernel_ops` into `AnalysisCoverage`)
- Add/Modify tests: `crates/fscript/tests/example_round/batches_2_3.rs`

**Concrete Changes:**
1. Add a bounded, cycle-safe **bottom-up summary phase** (`summarize_helpers`) over top-level local functions before analyzing feature roots:
   ```rust
   struct HelperSummary {
       /// How the helper treats its `Id` parameter(s):
       /// e.g. performs only a destructive UNION under `id_param` (no body created under `id_param`).
       id_effects: HashMap<usize, ProducerKind>,
       /// If the helper returns a deterministic ID derived from an argument or internal sub-ID:
       /// e.g. `return spanIds[0]` (where `spanIds` holds Body producers) -> `ReturnId::SurvivingBody`
       /// or `return idParam + "loft"` -> `ReturnId::SubId(param_idx, vec!["loft"])`
       /// or `return unionId` -> `ReturnId::UnionOnly(param_idx)`.
       return_id: ReturnIdEffect,
       /// Parameter indices passed directly to `qCreatedBy(param, EntityType.BODY)` inside the helper
       /// (e.g. `targetId` in `THUMB_subtractBodies(context, cutId, targetId, toolIds)`).
       body_query_params: Vec<usize>,
       /// Parameter index holding an array of `Id`s whose elements are passed to `qCreatedBy(arr[i], EntityType.BODY)`.
       body_query_array_params: Vec<usize>,
   }
   ```
   Compute summaries in up to 2 fixed-point passes (bounded, no recursion hang) using the existing AST collector primitives.
2. **Integrate summaries into `Collector` (`operations.rs`):**
   - When calling a summarized local helper `f(context, opId, ...)`:
     - Instead of blindly recording `ProducerKind::Opaque` + `OpaquePrefix`, apply `summary.id_effects`:
       - For `INDEX_unionBodies(context, id + "spanUnion", spanIds)` → record `id + "spanUnion"` as `ProducerKind::Union` (no `OpaquePrefix`!).
       - For `INDEX_loft(context, id + "body", ...)` → record `id + "body"` as `ProducerKind::Body` (via its internal `opLoft` sub-IDs) and resolve `const bodyId = INDEX_loft(...)` to a `Body`-backed symbolic ID rather than `StaticVal::Unknown`.
     - For every `param_idx` in `summary.body_query_params`: emit a `Consumer::QueryUse` at the call site checking `qCreatedBy(arg[param_idx], EntityType.BODY)` against the caller's producer table! (So `THUMB_subtractBodies(context, id + "cut", unionId, [toolId])` is caught at the call site!)
     - For every `param_idx` in `summary.body_query_array_params`: if the argument is a literal array `[id1, id2]` or tracked `var arr = []` with `append(arr, id)`, check each element as a `CreatedSite`.
     - Only increment `coverage.opaque_operation_helpers` when a non-std `(context, id, ...)` call has **no** deterministic summary (e.g. unresolved import, lambda variable, dynamic recursion).
3. **Preserve all soundness & dynamic-suppression invariants (`docs/EXAMPLE_ROUND_DYNAMIC_SUPPRESSION_REVIEW.md`):**
   - `ProducerKind::Union.join(ProducerKind::Union)` remains `Union` (conditional UNIONs are still diagnosed).
   - Truly dynamic IDs, unknown control-flow producers mixing `Body` and `Union`, and unknown helper bodies remain silent (never speculate).
   - Track `unverified_kernel_ops` counter for 3D kernel ops (`opBoolean`, `opLoft`, `opSweep`, `opFillet`, `opChamfer`, `opShell`, `opDraft`, `opSplitPart`, `opThicken`, `opOffsetSurface`) into `AnalysisCoverage`.

**Verification:**
- Guardian tests:
  - Calling `qCreatedBy(id + "spanUnion", EntityType.BODY)` after `THUMB_unionBodies(context, id + "spanUnion", [a, b])` triggers `warning[invalid-operation-body-query]`.
  - Passing a union ID into `THUMB_subtractBodies(context, id + "cut", unionId, [cavityId])` triggers `warning[invalid-operation-body-query]`.
  - Passing the returned `const bodyId = INDEX_loft(...)` (which returns `spanIds[0]`) into `INDEX_subtractBodies(context, id + "cut", bodyId, [toolId])` passes clean (resolves ORCA `verification_gaps`!).
  - All 4 reconstructed B2 examples (`06`, `08`, `09`, `10`) and all dynamic-suppression tests in `batches_2_3.rs` continue to pass.

---

### Task 5: Kernel-Free Pure-2D Literal Profile & Section-Table Analysis (A2, A4, & A3 Advisory)

**Why:** A2's bowtie self-intersections, A2's winding flips, and A4's disconnected `z=9` cavity island are pure 2D mathematical defects in literal coordinate tables. They require **zero** 3D B-rep kernel — only deterministic $O(n^2)$ 2D segment math on literal `vector(x, y)` rings proven to feed sketch/loft consumers. Meanwhile, A3's pairwise-span/spacing pattern is handled honestly as opt-in advisory so clean Onshape-passing code (`INDEX_loft`, `THUMB_spacingFilter`) never suffers false positives.

**Files:**
- Create: `crates/fs-analysis/src/geometry2d.rs`
- Modify: `crates/fs-analysis/src/lib.rs` (wire pass `geometry2d::check` after `operations::check`, respecting `budget`)
- Modify: `crates/fs-analysis/src/rules.rs` (register rules)
- Add fixtures: `tests/fixtures/fail/sketch_polygon_self_intersection.fs`, `tests/fixtures/fail/loft_section_winding_flip.fs`, `tests/fixtures/fail/loft_section_disconnected.fs`, `tests/fixtures/pass/loft_sections_clean.fs`

**Concrete Changes:**
1. **Strict consumer-grounded discovery (prevents false positives on arbitrary vector tables):**
   - Step A — **Direct closed `skLineSegment` rings:** Detect sequential literal `skLineSegment` calls on the same sketch forming a closed chain `(p0→p1, p1→p2, ..., p_{n-1}→p0)`, AND `for`-loop patterns closing a point array via `skLineSegment(..., { "start": pts[i] ..., "end": pts[(i+1)%n] ... })` (handling both `(i + 1 == count) ? 0 : i + 1` and `(i + 1) % count`).
   - Step B — **Literal 2D point-array tracing:** Trace which top-level `const` arrays of literal 2D `vector(x, y)` points (either direct `const RING = [vector(...), ...]` or section-table maps `const SECTIONS = [ { "<pos>": num, "<pts>": [vector(...), ...] }, ... ]`) flow into those closed `skLineSegment` helpers (and whether the consumer also invokes `opLoft`). Do **not** hardcode field names `"position"` / `"points"`: infer the numeric station key and 2D point-array key structurally from the map literals (a map array whose elements consistently share a numeric scalar key + a 2D `vector(x, y)` array key that flows into a `skLineSegment` + `opLoft` helper).
   - Step C — **Budget & size bounds:** Cap vertex count per polygon (e.g. `MAX_POLYGON_VERTICES = 512`) and check `budget.exhausted()` between tables so hostile inputs cannot cause quadratic slowdowns. All arithmetic uses safe `f64` math (`is_finite()` guard) with zero panics or unchecked indexing.
2. **Pure-2D checks (all Tier 2, category `"flow"` to preserve `fs-lint/1` category set):**
   - `sketch-polygon-self-intersection` (`Warning`): proper segment-segment intersection between any two non-adjacent edges of a closed literal 2D polygon ring (orientation cross-product test with epsilon tolerance `1e-9` so shared vertices at adjacent edges never trigger, while genuine bowties like `THUMB_TRAPEZIAL_CAVITY` z=9 crossing at `(8.125, -9.955)` and `THUMB_DISTAL_SKIN_CAVITY` z=27.5 always fire).
   - `loft-section-winding-flip` (`Warning`): within a literal section table flowing to `opLoft`, compute shoelace signed area $A_k = \frac{1}{2}\sum (x_i y_{i+1} - x_{i+1} y_i)$ for every simple section (`|A_k| > 1e-9`); report when adjacent sections change sign (`A_k * A_{k+1} < 0`).
   - `loft-section-disconnected` (`Warning`): within a literal section table flowing to `opLoft`, compute each section's 2D axis-aligned bounding box $[x_{\min}, x_{\max}] \times [y_{\min}, y_{\max}]$; report when two consecutive sections have **strictly disjoint** bounding boxes (`xmax_k < xmin_{k+1}` or `xmax_{k+1} < xmin_k` or `ymax_k < ymin_{k+1}` or `ymax_{k+1} < ymin_k`). Catches A4 (`z=8` x ∈ `[-3.04, 6.96]` vs `z=9` x ∈ `[7.31, 8.94]`).
   - `loft-section-duplicate-station` (`Warning`): two consecutive sections in a literal loft section table have identical or reversed station positions (`pos_{k+1} <= pos_k` when table is otherwise monotonic).
   - `loft-section-tight-spacing` (`Info`, `.allow_by_default()`): consecutive literal stations closer than `0.1` units (opt-in because valid tables may be filtered at runtime, e.g. `THUMB_spacingFilter` on `THUMB_METACARPAL_SECTIONS`).
   - `loft-pairwise-span-union` (`Info`, `.allow_by_default()`): structural AST advisory when a loop calls a 2-profile `opLoft` per iteration, appends the resulting IDs, and unions them with `opBoolean(UNION)` (opt-in because `INDEX_loft`/`MIDDLE_loft`/`PINKY_loft` succeed in Onshape while `THUMB_loft` failed in A3).
3. **Explicitly do NOT add any rule for A5** (`BOOLEAN_NON_MANIFOLD_RESULT`).

**Verification:**
- Guardian tests against exact persisted snapshots:
  - A2 (`131-all-fingers-runtimefix-lint/input-orca-fingers.fs`): fires `sketch-polygon-self-intersection` (on `THUMB_TRAPEZIAL_CAVITY` z=9 and `THUMB_DISTAL_SKIN_CAVITY` z=27.5) and `loft-section-winding-flip` (on `THUMB_DISTAL_BODY_SECTIONS` / `THUMB_DISTAL_SKIN_SECTIONS`).
  - A4 (`143-all-fingers-spacing-lint/input-orca-fingers.fs`): fires `loft-section-disconnected` (on `THUMB_TRAPEZIAL_CAVITY` z=8 → z=9).
  - A3 (`135-all-fingers-thumbfix-lint/input-orca-fingers.fs`): when opt-in advisories are enabled (`--info loft-pairwise-span-union --info loft-section-tight-spacing`), flags `THUMB_loft` and sliver stations; under default config stays quiet on normalized valid polygons (honestly reflecting the kernel-heuristic boundary).
  - Delivered `examples/orca/orca-fingers.fs` (`ef4c1cdd...`): **0 errors, 0 warnings, 0 info** under default config!

---

### Task 6: Offline Regression Suite, Docs Regeneration & Full Gate Calibration

**Files:**
- Create: `crates/fscript/tests/false_clears_regression.rs`
- Regenerate: `docs/RULES.md` (via `./target/release/fscript rules --markdown > docs/RULES.md` or `tools/update_rules_md.py`)
- Update (if corpus baselines change legitimately): `docs/baselines.json`, `docs/BASELINES.md`

**Concrete Changes:**
1. Create `crates/fscript/tests/false_clears_regression.rs` testing all 7 recorded cases completely offline (using the committed/local snapshots and self-contained inline fixtures so CI never depends on git-ignored working-copy files):
   - **B1** (`--std` and `--no-std` both detect `duplicate-imported-top-level`; fixed example-07 clean).
   - **B2** (all 4 literal reconstructions + helper-mediated `*_unionBodies` / `*_subtractBodies` detect `invalid-operation-body-query`; fixed examples 06/08/09/10 and `INDEX_loft` returning `spanIds[0]` clean).
   - **A1** (pre-fix `vector(0, y0, 0)` pattern + snapshot when present detects `mixed-unit-vector`; `0 * millimeter` and `vector(0, -8.5) * millimeter` clean).
   - **A2** (self-intersecting 2D ring & winding-flip section table detect `sketch-polygon-self-intersection` & `loft-section-winding-flip`).
   - **A3** (opt-in `loft-pairwise-span-union` / `loft-section-tight-spacing` work when enabled; clean `INDEX_loft` stays quiet under defaults).
   - **A4** (disconnected z=9 section island detects `loft-section-disconnected`).
   - **A5 boundary test** (3D non-manifold cavity subtraction is **not** flagged by any lint rule, exits 0, and `fs-lint/1` JSON `coverage.unverified_kernel_ops > 0` documents the offline boundary).
   - **Delivered clean control:** `examples/orca/orca-fingers.fs` exits 0 with 0 errors, 0 warnings, 0 info under default `--max-warnings 0`.
2. Regenerate `docs/RULES.md` and run the full verification sequence:
   ```bash
   cargo fmt --check
   cargo clippy --workspace --all-targets --locked -- -D warnings
   cargo build --release --locked
   cargo test --workspace --locked
   cargo test --workspace --release --locked
   tools/gate.sh --quick
   ```
3. Run the local corpus half (`tools/gate.sh` / `tools/corpus/measure.py` unmapped + mapped + mutation suites + peak RSS):
   - Inspect every new finding on the third-party corpus and `onshape-std-library-mirror`.
   - Fix any false positives discovered before updating `docs/baselines.json` / `docs/BASELINES.md`.
   - Verify peak RSS stays within the memory audit budget (`docs/MEMORY_AUDIT.md`).

---

## 4. Explicit Non-Goals & Deferred Decisions

1. **No Tier-3 live regeneration harness** in `tools/onshape/` — live cloud Part Studio execution is out of scope for the offline FeatureScript examiner.
2. **No 3D geometric kernel** (no OCCT, Parasolid, or mesh tessellation) linked into Rust crates or `fs-interp`.
3. **No speculative B1 widening** (functions/enums/types/vars colliding with imported symbols) without Onshape 3132 evidence; B1 hardening stays strictly scoped to non-feature top-level `const` declarations.
4. **No severity promotion of Tier-2 warnings to `Error` in this pass** — keep Tier-2 rules at `Warning` (failing `--max-warnings 0` strict gates) so Tier-1 static-parity error calibration remains untouched; revisit only if a dedicated `--strict-contracts` profile is requested later.

---

## 5. Closeout & Completion Record (2026-12-13)

### Task Completion Checklist

- [x] **Task 1 — Two-tier offline boundary, rule tier metadata & `fs-lint/1` coverage reporting**
  - Added `RuleTier` (`StaticParity` / `RuntimeContract`) and `.runtime_contract()` in `crates/fs-analysis/src/rules.rs`, serialized as `"tier"` in `fscript rules --json`.
  - Added `StdMode`, `AnalysisCoverage`, and `analyze_with_coverage` in `crates/fs-analysis/src/lib.rs`, plus `OperationCoverage` in `crates/fs-analysis/src/operations.rs`.
  - Added additive `coverage` to `fs_lint::Report` (`fs-lint/1`) and SARIF `properties.fscript.coverage` in `crates/fs-lint/src/lib.rs`.
  - Updated `docs/ARCHITECTURE.md`, `docs/JSON_SCHEMA.md`, and `.agents/skills/featurescript-cad/SKILL.md`.
  - Verified via `report_exposes_offline_coverage_and_rule_tiers` in `crates/fs-lint/tests/api.rs`.
- [x] **Task 2 — Harden B1 (`duplicate-imported-top-level`) for `--no-std` mode**
  - Added `std_imports` tracking and `ModuleModel::std_fallback_collides` in `crates/fs-analysis/src/model.rs` using `StdIndex` (umbrella `common.fs`/`geometry.fs` imports check documented exports; narrower imports like `units.fs` stay scoped to their own module).
  - Verified via `std_collision_is_reported_at_the_enclosure_declaration` in `crates/fscript/tests/example_round/batches_2_3.rs` and `b1_imported_collision_caught_with_and_without_std` in `crates/fscript/tests/false_clears_regression.rs`.
- [x] **Task 3 — Unified physical-dimension & vector algebra (A1)**
  - Extracted shared `Dim`, `UNITS`, and `unit_dim` from `crates/fs-analysis/src/bounds.rs` into `crates/fs-analysis/src/units.rs` with `ScalarDim`, `VectorDim`, `ExprDim`, and conservative `+`/`-`/`*`/`/` algebra.
  - Note: Verified against `onshape-std-library-mirror/units.fs` that `export const unitless = 1;` is a bare `number`, so `scalar_const_dim("unitless")` maps to `ScalarDim::BareNumber` while physical units (`millimeter`, `degree`, etc.) map to `ScalarDim::Quantity(Dim)`.
  - Wired inference and checks into `crates/fs-analysis/src/scope/calls.rs` and `crates/fs-analysis/src/scope/mod.rs`, registering `mixed-unit-vector` and `unit-dimension-mismatch` in `crates/fs-analysis/src/rules.rs`.
  - Added fixtures `tests/fixtures/fail/mixed_unit_vector.fs`, `tests/fixtures/fail/unit_dimension_mismatch.fs`, and `tests/fixtures/pass/vector_unit_scaling.fs`.
- [x] **Task 4 — Interprocedural operation/body provenance summaries (B2 residuals)**
  - Added bounded two-pass `summarize_helpers` (`HelperSummary`, `ReturnIdEffect`) in `crates/fs-analysis/src/operations.rs` for pure tools-only `UNION` helpers, loft helpers returning surviving body IDs (`spanIds[0]`, `loftId + "loft"`), and helper-consumed `qCreatedBy` parameters/arrays.
  - Verified via `helper_mediated_union_and_loft_provenance` in `crates/fscript/tests/example_round/batches_2_3.rs`.
- [x] **Task 5 — Kernel-free pure-2D literal profile & section-table analysis (A2, A4, A3 advisory)**
  - Created `crates/fs-analysis/src/geometry2d.rs` and wired it into `crates/fs-analysis/src/lib.rs` (zero external geometry crates; `StubKernel` stays geometry-free).
  - Registered 6 rules in `crates/fs-analysis/src/rules.rs`: `sketch-polygon-self-intersection`, `loft-section-winding-flip`, `loft-section-disconnected`, `loft-section-duplicate-station` (`Warning`), plus opt-in `loft-section-tight-spacing` and `loft-pairwise-span-union` (`Info`, `allow_by_default`).
  - Added fixtures `tests/fixtures/fail/geometry2d_profiles.fs` (consolidated fail fixture) and `tests/fixtures/pass/loft_sections_clean.fs`.
- [x] **Task 6 — Offline regression suite, docs sync & full gate verification**
  - Added `crates/fscript/tests/false_clears_regression.rs` covering B1, A1–A5, and the clean delivered `examples/orca/orca-fingers.fs`.
  - Regenerated `docs/RULES.md` via `tools/update_rules_md.py` (115 → 123 rules).

### Final Gate & Snapshot Evidence

- **Full local gate (`tools/gate.sh`, run `runs/gate-20261213-102446`):**
  - `cargo fmt --check`: pass
  - `cargo clippy --workspace --all-targets --locked -- -D warnings`: pass
  - `cargo test --workspace --locked` (debug & release) + fuzz gates: pass
  - `tools/onshape/check.py verify` (76 checks) & `RESULTS.md`: pass
  - `std_name_history.json` & `docs/BASELINES.md`: up to date
  - Corpus `unmapped` (`v20`) & `mapped` (`v20map`): **IDENTICAL** (0 regressions / 0 false positives on `onshape-std-library-mirror`, `std-3132-snapshot`, and third-party corpus models; no baseline churn required)
  - Mutation suites (`mutation-v6p4`, `mutation-v6p4map`, `mutation-p2b`, `mutation-ops`): **IDENTICAL** to baselines
  - Peak RSS: `167268 KiB`
- **False all-clear snapshot verdicts (`fscript lint --std onshape-std-library-mirror --max-warnings 0`):**
  - **B1** (reconstructed example-07): `error[duplicate-imported-top-level]`, exit 1 (both `--std` and `--no-std`)
  - **B2** (all 4 examples + helper-mediated `*_unionBodies`/`*_subtractBodies`): `warning[invalid-operation-body-query]`, exit 1
  - **A1** (`123-all-fingers-completion/input-orca-fingers.fs`): 5× `warning[mixed-unit-vector]`, exit 1
  - **A2** (`131-all-fingers-runtimefix-lint/input-orca-fingers.fs`): 10 warnings (`sketch-polygon-self-intersection`, `loft-section-winding-flip`, `loft-section-disconnected`), exit 1
  - **A3** (`135-all-fingers-thumbfix-lint/input-orca-fingers.fs`): opt-in `--info loft-pairwise-span-union --info loft-section-tight-spacing` fires both advisories; default config flags only the remaining `z=9` island
  - **A4** (`143-all-fingers-spacing-lint/input-orca-fingers.fs`): 1× `warning[loft-section-disconnected]`, exit 1
  - **A5** (`153-all-fingers-cavity-lint/input-orca-fingers.fs`): 0/0/0 exit 0, `coverage.unverified_kernel_ops > 0` (3D B-rep topology explicitly out of scope)
  - **Delivered `examples/orca/orca-fingers.fs`:** 0 errors, 0 warnings, 0 info, exit 0.
