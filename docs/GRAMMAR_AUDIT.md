# Grammar audit against the official FeatureScript documentation

Reference: the official Onshape FeatureScript documentation only, https://cad.onshape.com/FsDoc/.
Pages read (fetched December 2026): `intro`, `syntax`, `variables`, `modeling`, `uispec`,
`library`, `imports`, `annotations`, `computed-part-properties`,
`debugging-in-feature-studios`, `exceptions`, `feature-types`, `output`, `relational`,
`tables`, `tokens`, `top-level`, `type-tags`, `tutorials/create-a-slot-feature`. The pages
have no anchors, so this audit cites the page plus the section title.

Each item is marked:
* **fixed**: the parser now follows the docs.
* **diagnostic**: the parser accepts the construct so it can recover and keep a tree, but
  it emits a coded diagnostic.
* **matches**: the parser already followed the docs.
* **unverified — needs Onshape confirmation**: the docs are silent.

## Lexical structure (tokens.html)

| Topic | Docs | Parser before | Now |
|---|---|---|---|
| Keyword list | annotation enum export function import operator precondition predicate returns type typecheck typeconvert as is new break const continue for in return var while false inf true undefined catch throw try | `inf` and `typeconvert` were plain identifiers | **fixed**: both are keywords. `inf` evaluates to infinity. |
| Reserved for future use | assert case default do switch | accepted as identifiers | **diagnostic** `reserved-word`: an error as an identifier, a warning as a `.member` name |
| `if` / `else` / `silent` / `FeatureScript` | not in the keyword list | treated as keywords (`silent` only after `try`) | **matches** the documented grammar. Not listing them as keywords is a gap in the docs, not a parser change. |
| `++` / `--` | "not supported" | lexed as two `+` / `-` tokens, giving a confusing error | **diagnostic** `increment-operator` (error) |
| Non-ASCII characters | only in comments and string constants | the first one aborted lexing | **fixed**: error `non-ascii-outside-literal`, and lexing recovers |
| String escapes | `\b \t \n \f \r`, `\u` plus 4 hex digits, the enclosing quote | `\b` and `\f` not handled | **fixed**: `\b` and `\f` added. Other escapes (`\0`, `\/`, the other quote kind, unknown escapes) give the warning `undocumented-escape`. **`\\` is accepted: unverified — needs Onshape confirmation** (the docs do not list it). |
| `@` identifiers | reserved for the runtime | accepted | **matches**. The lint `builtin-identifier` (warning) flags them. |
| `::` | punctuator | not lexed | **fixed**: `ColonColon` token, used for namespaced imports |
| `?[` | safe index (`x?[i]`, `b?[]`) | not supported | **fixed** |
| `✨` version placeholder | not documented | accepted (seen in third-party copies) | **diagnostic** `version-placeholder` (warning, unverified) |

## Declarations and top level (top-level.html, variables.html, type-tags.html, imports.html)

| Topic | Docs | Before | Now |
|---|---|---|---|
| Namespaced import `NS::import(path:..., version:...)`, `NS::name`, `NS::Type` | imports.html | parse error | **fixed**: `Import.namespace`, `ExprKind::Qualified`, qualified type refs. The interpreter reports namespaced imports as unsupported at runtime. |
| Top-level constructs | imports, functions, predicates, operators, constants, enums, types | top-level `var` accepted | lint `top-level-var` (error). The parser still accepts it so it can recover. |
| Top-level const may not contain a box | top-level.html (Constant declarations) | — | lint `top-level-box` (error) |
| `var x is T;` without initializer | variables.html (type constraints): must be initialized | accepted | **diagnostic** `typed-var-without-initializer` (error) |
| `const x;` | constants must be initialized | accepted | **diagnostic** `const-without-initializer` (error) |
| Enum trailing comma, `;` after an enum | not allowed (type-tags.html, Enumerations) | accepted silently | **diagnostic** `enum-trailing-comma` and `enum-trailing-semicolon` (error) |
| Overloadable operators | only `+ - * / % ^ <`; two arguments (one for unary `-`); at least one custom-type or enum constraint; `<` returns boolean | any operator accepted | **diagnostic** `operator-not-overloadable`; lints `operator-arity`, `operator-needs-custom-type` and `operator-lt-returns-boolean` |
| Predicates | no assignments; no `var` except for-in loop variables; may not share a name with a function | not checked | lints `predicate-declaration`, `predicate-side-effect` and `predicate-function-name-clash`. Predicate preconditions were not visited by `Visitor` (a bug, **fixed**). |
| `typecheck` names a predicate | top-level.html (Type declarations) | — | lint `typecheck-not-predicate` |
| `new box(v)` | the only documented `new` form | any `new X(...)` | **diagnostic** `new-non-box` (warning) |

## Statements and expressions (syntax.html, variables.html, type-tags.html, exceptions.html)

| Topic | Docs | Before | Now |
|---|---|---|---|
| `throw;` | valid (rethrow form) | parse error | **fixed** (`StmtKind::Throw(None)`). Its runtime value is **unverified — needs Onshape confirmation** (the interpreter throws `undefined`). |
| Safe navigation `?.`, `?[i]`, `?[]` | type-tags.html / variables.html | only `?.` | **fixed** |
| `(x).y = z` | "Redundant parentheses are not allowed on the left hand side" | accepted | **diagnostic** `parenthesized-assignment-target` (error) |
| for-increment | must be a call or an assignment | anything accepted | lint `for-increment-form` (error) |
| `x->f(...)` | f must be an identifier | anything accepted | lint `pipe-callee-not-identifier` (error) |
| No implicit boolean conversion | syntax.html | — | lint `non-boolean-condition` for literals and statically typed values |
| Unquoted map key equal to a visible variable | the docs say this draws a complaint | — | lint `map-key-shadows-variable` (warning) |
| `switch (x) { k : v }` expression | `switch` is reserved for future use; no expression form is documented | accepted | **diagnostic** `switch-expression` (warning). **Discrepancy:** the earlier README states the Standard Library uses this form. The docs list `switch` as reserved, so it is flagged but not rejected. Unverified. |
| Missing `FeatureScript <n>;` header | every example starts with it | parse error | **diagnostic** `missing-version-header` (info, unverified) |

## Operator precedence: unverified

The docs publish no precedence table. The parser's table (`parser.rs` module docs) is C-like,
with `is`/`as` binding tighter than arithmetic and `~` just below `+`/`-`. The original
author inferred those two placements from Standard Library source, which is **not** an
allowed reference under the docs-only rule. They are therefore **unverified — needs Onshape
confirmation**. The doc examples that do constrain precedence are consistent with the
table:
* type-tags.html: `E.A is E == true`, `2 * meter ~ ""`.

Still unverified:
* unary minus vs `^` (`-2 ^ 2`);
* `??` sharing a level with `||`;
* right-associativity of `^`;
* `c?[a]:b` written without spaces lexes as a safe index.

## Error recovery (new)

`parse_module_recovering` reports every syntax error, up to 500 per file. After an error it
resynchronises at the next statement (`;` or `}`) or the next top-level item (`export`,
`function`, `const`, …). The lexer recovers from bad characters. `fscript check` and
`fscript lint` print `file:line:col`, the source line and a caret for every error. When a
file has hard syntax errors, the linter reports syntax diagnostics only for that file: the
partial tree would give spurious scope findings.

## The Standard Library copy (milestone 2)

The user approved https://github.com/javawizard/onshape-std-library-mirror as the
Standard Library copy. It is cloned beside this repository at
`../onshape-std-library-mirror`:
* branch `without-versions`
* commit `a2a7b13ea823f144b20d27198043aea35a64d928` ("[✨] Version 2960.0", 2026-05-15
  17:30 UTC)
* std version 2960.0
* 265 `.fs` modules

**Its role is limited to:**
1. a test corpus (parse plus round-trip; interpreter load);
2. runtime semantics for the interpreter-backed typechecks (`typecheck-failed`);
3. symbol *visibility*: which names a module sees through its imports, following
   `export import` re-exports.

Symbol existence, signatures, enum members and definition fields cited in diagnostics come
from the documentation. **No grammar was changed because of the library.** Where library code
disagrees with the docs, the disagreement is listed below as *needs Onshape confirmation*,
and the matching rule's severity was lowered rather than the grammar relaxed.

### Results

* Corpus round-trip: all 265 files parse with no hard syntax errors and round-trip.
* The only syntax diagnostics on the library are:
  * `version-placeholder` on all 265 files (the mirror's `✨` header, an artifact of the
    copy);
  * `switch-expression` at 29 sites.
* `fscript lint` over the whole library (std copy auto-detected), from 3,163 errors, 1,206
  warnings and 141 infos at the start of the milestone to:

| severity | rule | count | status |
|---|---|---|---|
| error | `call-argument-type` | 3 | Library issues on rarely taken paths (each verified by hand): `transpose(matrix)` with a `MatrixWithUnits` (matrixWithUnits.fs:164, only `transpose(Matrix)` exists); `regenError(ErrorStringEnum, "edges")` (sheetMetalFlange.fs:3536, no `(ErrorStringEnum, string)` overload); `connectedComponents(..., EntityType.VERTEX)` where `AdjacencyType` is required (topologyUtils.fs:190, a deprecated function) |
| warning | `unused-variable` | 32 | True positives (convention lint) |
| warning | `unreachable-code` | 4 | True positives (code after a `throw`, or after an if/else that returns on every path) |
| warning | `predicate-declaration` / `predicate-side-effect` | 4 / 2 | Doc vs library, see D3 |
| warning | `return-type-mismatch` | 2 | `return undefined;` in a `returns EdgeCurvatureResult` function (bridgingCurve.fs:1424); `return;` in a `returns map` function (ruledSurface.fs:994). By top-level.html (Functions) these raise an error if reached. |
| warning | `undeclared-definition-parameter` | 1 | `definition.heldBack_PRE_V1998` read behind a version check (helix.fs:375) |
| warning | `definition-field-type` | 1 | Doc vs library, see D10 |
| warning | `missing-conditional-definition-field` | 1 | Doc vs library, see D10 |
| warning | `feature-not-exported` | 1 | `const fTransform = defineFeature(...)` (transformCopy.fs:157); the rule is unverified |
| info | `missing-definition-field` | 97 | Doc vs library, see D9 |
| info | `unused-private-symbol` | 50 | True positives (mostly generated hole tables) |
| info | `annotation-local-variable` | 30 | Doc vs library, see D4 |
| info | `switch-expression` | 29 | Doc vs library, see D1 |
| info | `feature-missing-type-name` | 14 | FeatureScript-only feature functions (fCuboid, fCylinder, …), see D7 |
| info | `precondition-condition-form` | 9 | Doc vs library, see D5 |
| info | `undeclared-definition-parameter` | 6 | `defineFeature` defaults for FeatureScript-only parameters (allowed by library.html#defineFeature-function-map) |

### False positives fixed (linter bugs)

* **Visibility.** Previously every documented symbol was visible after any std import,
  and undocumented-but-exported library symbols (`ErrorStringEnum`,
  `FeatureScriptVersionNumber`, `TOLERANCE`, …) were reported as unknown. Visibility is now
  computed from the std copy's export graph, and undocumented modules that exist in the
  copy are no longer reported by `unknown-std-module`.
* **Undocumented overloads** that exist in the library (e.g. `regenError(ErrorStringEnum,
  array)`) are accepted. They are never used to report anything.
* **Declared vs. literal types.** A value declared `is map` (or returned as `returns map`)
  may still carry a type tag (type-tags.html), so it can satisfy `is Line`. Only untagged
  literals are rejected against custom types.
* **A name used in a later declaration's own initializer** refers to the outer binding
  (`const line = line(p, d);`). `use-before-declaration` now fires only when no outer
  binding exists.
* **Effectful expression statements.** `switch (x) { K : f(...) }` used as a statement is
  no longer `expression-statement-no-effect`: any call or assignment inside counts as an
  effect.
* **Feature functions without any annotation** are not dialog features (uispec.html:
  "A constant needs a Feature Type Name to be processed as a feature"). Their
  preconditions are no longer checked as dialog specifications.
* **More parameter forms** are recognised:
  * other predicates applied to a parameter (`is3dLengthVector(definition.corner1)`);
  * parameters with computed names (`profile[uOrV ~ X] is Query`,
    `definition[FILLET_WIDTH]`), which make the walk opaque;
  * `defineFeature` defaults count as declared for body reads.
* **Annotation values** that are computed strings (`"u" ~ PROFILE_ENTITIES`) are no longer
  reported as "must be a string"; only non-string literals are.
* **Feature callbacks** (`"Manipulator Change Function"`) may name an imported function.
* **"Filter"** may use any visible enum (e.g. `InContextObject`).
* **Return-type fall-off** is reported only when the function never returns a value
  (whether a final call always throws is not known statically).
* **Std-module rule profile.** When the linted file is itself a module of the std copy,
  these rules are not applied:
  * `builtin-identifier` (`@` names are reserved for the runtime, tokens.html);
  * `version-placeholder` (a mirror artifact);
  * the documentation-coverage rules `unknown-definition-field`,
    `unknown-parameter-annotation-key` and `unknown-feature-annotation-key`.

  All five still apply to user code.

### Doc-vs-library disagreements: needs Onshape confirmation

| # | Documentation | Library | Linter decision |
|---|---|---|---|
| D1 | tokens.html lists `switch` as reserved for future use; no switch form is documented | `switch (x) { K : v, ... }` expression at 29 sites | grammar unchanged (parsed as before); `switch-expression` lowered to info, basis unverified |
| D2 | the header is `FeatureScript <version>;` | the mirror writes `FeatureScript ✨;` and `version : "✨"` | `version-placeholder` (warning) for user code; exempt in std modules |
| D3 | top-level.html (Predicates): "No assignments … No variable declarations are allowed, except for the loop variable as in for (var ... in ...)" | C-style `for (var i = 0; …; i += 1)` in predicates (curveGeometry.fs:299, valueBounds.fs:690); `const`/`var` in a predicate or precondition (instantiator.fs:116, sectionpart.fs:384) | rules kept but lowered from error to warning |
| D4 | annotations.html: annotation values do not have access to function local variables | annotations using predicate parameters (tolerance.fs, 30 references to `parentParameterName`/`field`) | new rule `annotation-local-variable` (info) instead of `unknown-identifier` |
| D5 | uispec.html (Conditional visibility): conditions may compare prior boolean/enum parameters to fixed values with ==/!= and use && \|\| ! | conditions calling functions (`methodIsControlPoints(definition)`) and presence tests (`definition.x != undefined`) | `precondition-condition-form` lowered to info. `!= undefined` presence tests are not reported as referencing unspecified parameters. |
| D6 | uispec.html (UIHints) documents `UIHint.X` values or arrays of them | string hints, `["DISPLAY_SHORT", "FIRST_IN_ROW"]` (extrude.fs, extend.fs, …) | accepted when the string names a `UIHint` member, otherwise `uihint-form` |
| D7 | annotations.html: the Feature Type Name "is required on all features"; uispec.html: needed "to be processed as a feature" | 14 `defineFeature` constants without any annotation (primitives.fs, feature.fs, sectionpart.fs) | info when there is no annotation at all; warning when an annotation lacks the key |
| D8 | the docs do not say where a local's scope begins | `const line = line(...)` uses the outer `line` | `use-before-declaration` (unverified) only when no outer binding exists |
| D9 | library.html marks optional fields "Optional" and conditional ones "Required if …"; unmarked fields read as required | the library omits unmarked fields: `setAttribute` `name` (54 calls), `getAttributes` `name` (14), `updateSheetMetalGeometry` `associatedChanges`/`deletedAttributes` (20), `derive` `configuration`, `opFillSurface` `edgesG1/edgesG2/guideVertices`, `opDraft` `inferReferenceOptions`, `opModifyCompositePart` `toRemove`, `opMateConnector` `owner`, `setDimensionedEntities` `queries` | `missing-definition-field` marked unverified and lowered to info |
| D10 | `holeDefinition` `faceNames` documented as `string`; `opMoveCurveBoundary` `trimTo` "Required if `moveBoundaryType` is `TRIM`" | hole.fs:1335 passes an array; offsetCurveOnFace.fs:185 passes `trimToPoints` (undocumented) instead of `trimTo` | reported as found (1 warning each) |
| D11 | uispec.html lists the parameter annotation keys per kind and the feature annotation keys | `"Column Name"`, `"AdditionalBoxSelectFilter"`, `"MaxNumberOfPicks"` on arrays, feature key `"Deprecated"`; undocumented definition fields (e.g. `opBoolean` `allowSheets`, `eraseImprintedEdges`) | still reported for user code (info / warning); exempt inside std modules (std-module profile) |
| D12 | top-level.html (Type declarations): "The typecheck predicate currently only serves as documentation for the type" | — | `typecheck-failed` lowered from error to warning |

### Operator precedence

The library's code did not change the precedence table (it still parses identically and
round-trips). The table remains **unverified — needs Onshape confirmation**, as above.

## Not covered

* No construct has been confirmed against the Onshape compiler. The whole audit is
  doc-derived.
* The corpus and std-library tests need the std copy. With it present (as here) they all
  run. Without it, they skip with a note.
