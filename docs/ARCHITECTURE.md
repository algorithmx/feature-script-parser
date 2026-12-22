# Architecture

The official Onshape documentation (https://cad.onshape.com/FsDoc/) is the only grammar
reference. Onshape FeatureScript 3132 behaviour (tests/onshape) calibrates severities and
wording. The approved std mirror and the local std 3132 snapshot are runtime/index data
only: symbol visibility, signatures, typechecks. They are never grammar evidence.

## Verification Scope & Tiers

`fscript` is an **offline, self-contained, kernel-free** examiner split into two static tiers:

* **Tier 1 (`static-parity`)**: lexer, recovering parser, import/namespace resolution, scopes,
  std signatures, and precondition schema matching Onshape's static Feature Studio compiler.
* **Tier 2 (`runtime-contract`)**: statically decidable runtime contracts and pure-2D literal
  data checks ("beyond Onshape static") that catch guaranteed regeneration crashes offline
  (operation/body provenance, unit & vector dimensions, pure-2D profile/section checks,
  bound-spec dimensions/integers, argument/return type mismatches).
* **Out of scope**: live Part Studio regeneration and 3D B-rep topology (`BOOLEAN_NON_MANIFOLD_RESULT`,
  3D surface intersections, Parasolid healing tolerances). `StubKernel` stays geometry-free, and
  `fs-lint/1`'s `coverage` field reports unverified kernel operations and opaque helpers openly.

## Crates

| crate | responsibility |
|---|---|
| `fs-syntax` | Lexer (`lexer.rs`, `token.rs`), recovering parser (`parser.rs`) to the AST (`ast.rs`, with spans), syntax diagnostics (`error.rs`), the lifetime-generic `Visitor<'ast>` with `walk_*` functions (`visit.rs`), and a pretty-printer (`print.rs`). The parser refuses trees deeper than `MAX_TREE_DEPTH` (128 levels of `Expr` + `Stmt` + `Block` on the longest path) with a spanned error naming the limit; recovery keeps what follows (`H<T>` carries each node's height, `descend!` counts descent). |
| `fs-interp` | Tree-walking interpreter: values, maps/arrays, boxes, type tags, enums, overloads, preconditions, `try`/`throw`, imports. Geometry goes through `@builtin` calls to a `Kernel`. Recursion is bounded twice: `DEFAULT_MAX_CALL_DEPTH` (64 calls and forced top-level constants in progress) and a stack probe (`DEFAULT_STACK_BUDGET`, three quarters of the documented 2 MiB stack); every public entry point runs through `Interp::entered`, which leaves nothing in progress when the evaluation returns, fails or unwinds. `expr.rs` and `stmt.rs` dispatch through one call site per kind, so nested evaluation costs small frames. The linter uses it only to run std typechecks (`typecheck-failed`). `Interp::release_modules` (called from `Drop for Interp`) empties the loaded module environments and their overload cache: imports and overloads are resolved by reference, so a library with circular imports (the std library) would otherwise outlive the interpreter. An optional fuel budget bounds evaluation steps. |
| `fs-analysis` | Semantic rules. Input: a parsed `Module` plus optional std data. Output: `Vec<Finding>`. No I/O except reading a std copy or import-map files the caller points to. |
| `fs-lint` | Driver: configuration (`.fslint.json`, `--allow/--info/--warn/--deny`), std-copy detection, the std-module profile, the recovered-tree filter, conversion of findings to `Diagnostic` (line/column, doc citation, basis), and text/JSON/SARIF rendering. The `Report` retains configured std directories and input failures independently of readability; SARIF adds invocation notifications and run metadata. |
| `fscript` | CLI: `check` (syntax only), `lint`, `rules [--markdown]`. |

## fs-analysis modules

| module | contents |
|---|---|
| `rules.rs` | The rule registry: one `RuleInfo` per rule with default severity, category, basis, documentation URL, summary, Onshape evidence and behaviour flags (below). `markdown_table()` generates docs/RULES.md (a test keeps it in sync). |
| `stdlib.rs` | Documentation index (`data/std_index.json`, extracted from library.html): documented std symbols, signatures, recursive definition-map fields (nested `<ul>` name cells), enum members. Beside the documentation, what the library's source tells (`extract_std_index.py --reexports`, checked by the gate): every module of the source (`source_modules`), what each one re-exports (`reexports`), so that `--no-std` reads a symbol's visibility as `--std` does (`StdIndex::reexported`), and which documented functions and predicates the source in fact exports as constants (`callable_values`, `StdIndex::is_callable_value`: the operations, the feature definitions; a declaration form the signatures alone do not tell from a declared function). |
| `stdgraph.rs` | A local std copy as data: export graph per module, declared signatures of undocumented functions, field facts read from the source (`definition.x` reads, precondition checks, doc comments) for named functions and const/var function literals, the copy's FeatureScript version. |
| `facts.rs` | Observed Onshape and cited std-source behaviour as data (`data/onshape_facts.json`), each entry with its evidence, e.g. definition fields that are documented as required but not required in practice or are waived under a value-aware condition. |
| `imports.rs` | Import maps and resolution of other Feature Studios (`<eid>.fs` beside the file or `--import-map`), near-miss matching. |
| `model.rs` | `ModuleModel`: top-level declarations, visible std scope (from the graph, else the doc index), namespaces, resolved and unresolved imports, and the module's export closure (own `export` items plus transitive `export import`; `None` without a std copy or when an `export import` cannot be resolved — `enum-parameter-not-exported` stays silent then). `global` preserves source-order declaration analysis; `effective_global` supplies last-declaration runtime value/kind/enum semantics. Duplicate initializers are compared syntactically for info/warning policy. A top-level declaration beside a symbol the imports make visible is a duplicate as Onshape reads it (`imported_collision`, `duplicates_import`): any kind beside an imported value, a function or a predicate beside one of the other kind; beside a declared function or predicate of the same kind it overloads, and so does an operator. The version of each import decides whether the library exported the name then (`imports_seeing` records the versions per name; an import without a version is today's), not the file's header. A declaration that duplicates an import is unused and an enum's members are the import's. Every rule queries names and types through it. A namespace is one of four kinds: the standard library, an uploaded tab (`BLOB_DATA` only), a tab of the document that resolves (its exported names are known, so a member it does not export is reportable, check 46c) and one that does not resolve (opaque). |
| `ast_util.rs` | Shared AST queries: `as_sites`, `define_feature`, `features`, `feature_sig_spans`, `idents_in_block`, `strip_paren`. |
| `facts_ir.rs` | The fact spine: what a module's declarations and calls establish, read once per file before any body is walked, as data and never as a finding. `CallGraph` is the function bodies of the module (named functions, operators, predicates, function and lambda literals) and who calls whom, each callee resolved the way the module sees it: a local that shadows a function, the Standard Library however the module names it, a pipe (`Call::parts`). `PreconditionFacts` is what each feature's precondition establishes about its `definition.<p>` parameters: the type tag, the dimension, the dimension of an element. A specification establishes a fact only where it surely runs and its bounds are a real spec map; a parameter the feature's body assigns keeps none. |
| `const_eval.rs` | The one constant folder: the value of an expression built from literals, unit constants, arithmetic and constants (`ConstValue`: a number, a quantity as its dimension and its size in the canonical unit, a string, a boolean, a vector, an array). It evaluates nothing that can fail or loop: a call has a value only through `vector`, nesting is bounded, a reference cycle is cut, and a name of the enclosing scope is read through the caller's view of it (`LocalValue`). |
| `scope/mod.rs` | Scope resolution and the rules that need it: unknown names/types (relaxed under unresolved imports: near misses, and `likely-undeclared-variable` for lowercase non-callee names no resolved import supplies; bare assignment targets are always resolved), use before declaration, shadowing, unused locals and private symbols, predicate/precondition restrictions (`PredCtx`), statement and map-key rules, return types. Variables are flow-sensitive: a local carries the tag, the dimension and the function parameters whose value it holds, each read as what its last assignment gave it. A construct whose parts may not run (`if`, loops, `try`, the right side of `&&`/`||`) leaves the outer variables it assigns unknown (`branched`), a branch does not see what a sibling assigned (`sub_branch`), and a nested function uses an enclosing variable's dimension only where nothing ever assigns it. |
| `scope/calls.rs` | Calls against local overloads and std signatures: arity, argument types, recursive definition-map field validation, and the static type of an expression's value from one walk (`StaticType { tag, dim, sym, computed }`, `infer_at`, depth-bounded): the type an `is` test can tell and its physical dimension together, the tag following the dimension (`number`, `ValueWithUnits`, `Vector`). `plus`, `times` and `over` are the walk's dimension algebra; a sum with the value of a parameter of the function being read records what that parameter must be (`Rel::Same`, `require`). A call is checked against what its callee's body requires (`callee_requirements`), a vector literal and a binary sum against `units.rs`. Conditions resolve from the current map through ancestors; unknown conditions stay silent. |
| `scope/dims.rs` | `FunctionDimSummaries`: what each called function of the module requires of its arguments and what it returns, read once per function the way its callers see it (each parameter stands for whatever a caller passes) before the module is walked. Per parameter the dimensions its value is added to or subtracted from, and the pairs that must share one dimension, recorded only from code that surely runs (`SummaryCx::must`); the findings of such a read are dropped. A call cycle is read to a fixed point and dropped when it does not settle. A call is reported under `mixed-unit-vector` or `unit-dimension-mismatch` when every overload of that arity fails. Only this pass reads the summaries: no other pass has a rule that needs what a function requires of a parameter's dimension (the 2D pass reads literal points, the operation pass IDs and queries, `bounds.rs` the units of a spec map, `feature.rs` parameter kinds), so they are not exported and `scope::check` returns nothing. |
| `units.rs` | Shared physical-dimension model (`DimVec`, `UNITS`, `ScalarDim`, `VectorDim`, `ExprDim`) and conservative `+`/`-`/`*`/`/` dimension algebra used by both `bounds.rs` and `scope/`. A dimension is four exact base exponents (`length`, `angle`, `mass`, `time`), so `kilogram + second`, `newton + pascal` and a velocity plus a bare number are each told apart. Every `UNITS` entry carries its dimension and its factor to SI (`to_si`, the one place a length unit becomes millimetres); a product or quotient adds or subtracts the exponents, and one that does not fit is not a dimension rather than a wrapped one. `std_result_dim` holds the Standard Library's vector dimensions as data (`ResultDim`: how the dimension of a function's result follows from its arguments', each entry the function's own definition in `vector.fs` or `units.fs`). |
| `operations.rs` | Conservative per-feature and bounded interprocedural operation/query relations: literal pattern array cardinality, fully known UNION tools/targets, helper summaries read from the helper's body in one pass over the call graph's order (a tools-only UNION under its `Id` parameter, `HelperSummary::is_pure_union`; the ID of a body or UNION the helper made, the first body of an array it filled, or the `Query` of a body; the parameters whose bodies the caller must have made, read from `qCreatedBy`, an index or a `for (var x in p)` loop; `Context` and `Id` parameters by type at any position, `Roles`), and body queries on a non-producing UNION, on a body that stopped existing before the query (`BodyEnd`: deleted by `opDeleteBodies`, or a tool consumed by a boolean whose `keepTools` is off; never a later tool of a `UNION`, whose survival is geometry; read also through a `var` written exactly once before the use, `VarWrite` and `carried_sites`; and ended also at the call of a helper of the module where it deletes or consumes the bodies it is given for certain, `HelperSummary::body_end_params`) or on a confidently misspelled ID. Literal IDs and const/query aliases are cycle-checked; dynamic operations, declarations and producers are unknown. A helper that could not be read in full is an opaque prefix over its ID: it covers the ID and everything under it except what the same call records exactly, so a helper-returned UNION or body is concluded at the call site while its unknown descendants stay masked. A helper that performs no operation, hands its `Context` to nobody and defines no nested function is `inert`: its call records nothing and masks nothing. Also records `OperationCoverage` (`opaque_operation_helpers`, `unverified_kernel_ops`). |
| `geometry2d.rs` | Kernel-free pure-2D analysis of literal `vector(x, y)` rings and loft section tables: self-intersections, winding flips, disconnected islands, duplicate/reversed stations, and opt-in spacing/pairwise-loft advisories. A literal is a profile only where its values reach the pen: the pass follows them from an argument through local aliases, `append` and helpers that hand them on into a parameter whose points a closed `skLineSegment` loop draws, and compares sections only when those sketches are lofted. An unrelated table beside a sketch or a loft is left alone. The station of a section is the only numeric key of its map, or the only one whose value differs between sections; it may be a length, and a bare number is in the unit the module gives the key where it multiplies a read of it by a length unit (`station_units`), so `loft-section-tight-spacing` is read in millimeters only where they are known. Callees are resolved through `ModuleModel` (the Standard Library however the module names it: plain, through the namespace it was imported into, piped; never under a local or a local overload), and a union helper is one whose summary says so, never one whose name says so. A call's callee and arguments are split with `facts_ir::Call::parts`; its points and stations are values of the one constant folder (`const_eval::ConstEval`). |
| `scope/flow.rs` | Termination and effect helpers, and two queries the flow-sensitive types read: `may_exit` (may control leave a statement before its end) and `assigned_names` (the names assigned anywhere in the module). |
| `feature.rs` | Feature definitions: annotations, signature, precondition parameter forms (`add_param` applies Onshape's `definition.<param>: ` prefix to the findings a parameter spec emits, including `enum-parameter-not-exported`), visibility conditions, UI annotation values, defaults, `precondition-analysis-failed` summary. |
| `bounds.rs` | Bound specs (`LengthBoundSpec` etc.): shape, units, ranges, integer defaults, legacy `"min"`/`"max"` with an `Expected a range` companion finding at the quantity predicate that uses the spec as bounds (`BoundUses` records the use site; Onshape check 09: 34:9). Each spec is checked in its `SpecRole` (used as bounds for a parameter, or only a value). |
| `eval.rs` | Runs std typechecks for `as T` values through `fs-interp` (std mode only). Its `Evaluator` runs under the fuel budget (`EVAL_STEP_LIMIT`) and the interpreter's depth limits (a site that stops at either yields no finding) and builds `Evaluator::local` lazily; the interpreter releases its module environments on its own drop (`Interp::release_modules`): the std library loaded per file kept about 155 MB each before that. |

## Data flow

```
source ──fs-syntax──> Module (+ syntax diagnostics)
                         │
       std copy ──> StdGraph ──┐   data/std_index.json ──> StdIndex
       import map ──> Resolver ─┼──> ModuleModel::build_full
                                ▼
fs_analysis::analyze / analyze_with_coverage:
  structure checks (model)
  → fact spine: facts_ir::PreconditionFacts::build + CallGraph::build (read once)
  → scope (scope/, units.rs): FunctionDimSummaries::build from the call graph, then the walk of the module
  → operations.rs → geometry2d.rs → feature.rs → bounds.rs → eval (std only)
  (operations::helper_summaries is computed once: operations.rs applies it, geometry2d.rs asks which helpers only union)
  → drop_explained (registry `explained_by`)
  → apply_version_policy (registry `when_older`, Finding.version_sensitive)
  → summarize_precondition_failures (registry `hides_feature`)
  → unresolved-import infos → sort, dedup
                                ▼
fs-lint: recovered_filter (files with syntax errors; registry `whole_module`, Finding.subject)
  → Config::effective (allow-by-default, std-module exemptions, user overrides)
  → Diagnostic (line/column, doc URL, basis: registry basis or Finding.basis) → text / JSON / SARIF
```

`Finding` = rule, severity, span, message, `basis` (e.g. `std-source`), `version_sensitive`,
`subject` (the name an unknown-name finding is about).

## Registry flags (behaviour as metadata, not as rule-name checks)

* `.onshape("...")`: evidence text (RULES.md column).
* `.runtime_contract()`: marks a Tier 2 ("beyond Onshape static") rule in `RuleInfo::tier` (`fscript rules --json`).
* `.allow_by_default()`: off unless enabled (constructs the docs forbid but Onshape accepts).
* `.hides_feature()`: an error of this rule inside a feature precondition (or in a constant
  the precondition uses) makes Onshape hide the feature: adds `precondition-analysis-failed`.
* `.param_prefixed()`: Onshape prefixes the message with `definition.<param>: `.
* `.std_module_exempt()`: not applied to the std library's own modules.
* `.explained_by(&[...])`: dropped when a more specific finding lies in its span.
* `.when_older(severity, note)`: severity and note for version-sensitive findings in files
  whose header is older than the std copy (or 3132 without one).
* `.whole_module()`: a "never used" claim, dropped on files with syntax errors.

## Adding a rule

1. Add an `r!(id, Severity, category, Basis, doc URL, summary)` entry to `RULES` in
   `rules.rs` (keep the category grouping), with the builders that apply and an
   `.onshape(...)` line once there is Onshape evidence.
2. Emit it from the pass that owns the construct with `Finding::new(id, span, msg)` (plus
   `.about(name)`, `.version_sensitive()`, `.std_source()`, `.with_severity(..)` as needed).
   Use Onshape's wording when Onshape reports the same thing. Do not special-case names:
   put observed facts in `data/onshape_facts.json` and behaviour in registry flags.
3. Add a fixture under `tests/fixtures/{pass,fail}` (`// fixture:` provenance, `// source:`
   doc line, `// expect: rule @ line`); `tools/update_fixture_expectations.py` rewrites the
   expectation lines for review. Onshape-observed behaviour also goes into
   `crates/fs-lint/tests/onshape_golden.rs` when it comes from `tests/onshape/checks`.
4. Regenerate docs/RULES.md: `fscript rules --markdown` (the `docs` test checks it).
5. `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
   `cargo test`, and a corpus re-run (`tools/corpus`) for false positives.
