# Grammar audit against the official FeatureScript documentation

Reference: the official Onshape FeatureScript documentation only, https://cad.onshape.com/FsDoc/.
Pages read (fetched December 2026): `intro`, `syntax`, `variables`, `modeling`, `uispec`,
`library`, `imports`, `annotations`, `computed-part-properties`,
`debugging-in-feature-studios`, `exceptions`, `feature-types`, `output`, `relational`,
`tables`, `tokens`, `top-level`, `type-tags`, `tutorials/create-a-slot-feature`. The pages
have no anchors, so this audit cites the page plus the section title.

**Onshape calibration (2026-12-06, Asia/Shanghai).** 45 probe Feature Studios were run in
Onshape FeatureScript 3132 (`tests/onshape/cases/`: `MANIFEST.md`, `ready/NN-*.fs`,
`results/batch*.md`, and one row per tagged line in `results.csv`). Onshape's behaviour is
the ground truth for what the compiler accepts; the documentation stays the grammar
reference. Where the two differ, both are cited and the item is listed as a discrepancy
(D13–D19 below). References such as "case 21 [M]" name a case and the tagged line in it.

Each item is marked:
* **fixed**: the parser now follows the docs.
* **diagnostic**: the parser accepts the construct so it can recover and keep a tree, but
  it emits a coded diagnostic.
* **matches**: the parser already followed the docs.
* **Onshape-confirmed**: Onshape 3132 behaves as the docs say (case cited).
* **Onshape contradicts the docs**: the linter follows Onshape and cites both.
* **unverified**: neither the docs nor the Onshape probes settle it.

## Lexical structure (tokens.html)

| Topic | Docs | Parser before | Now |
|---|---|---|---|
| Keyword list | annotation enum export function import operator precondition predicate returns type typecheck typeconvert as is new break const continue for in return var while false inf true undefined catch throw try | `inf` and `typeconvert` were plain identifiers | **fixed**: both are keywords. `inf` evaluates to infinity. |
| Reserved for future use | assert case default do switch | accepted as identifiers | **diagnostic** `reserved-word` (error, Onshape wording "mismatched input 'case' expecting ID"), also as a `.member` name. **Onshape-confirmed** (case 21 [A]–[F]; the `.member` form is red too, so it is no longer a warning). |
| `if` / `else` / `silent` / `FeatureScript` | not in the keyword list | treated as keywords (`silent` only after `try`) | Onshape 3132 rejects `silent` as a variable name ("mismatched input 'silent' expecting ID", case 21), so the linter reports `reserved-word` for it outside member position. **Onshape contradicts the docs** (D18). |
| `++` / `--` | "not supported" | lexed as two `+` / `-` tokens, giving a confusing error | Onshape 3132 refuses them: "Autoincrement operators (++ and --) are not allowed" (check 52). The lexer has `++`/`--` tokens; postfix use is desugared to `x += 1` so that the tree stays whole, and reported as `increment-operator` **error**. The earlier observation of silence (case 21 [M]) was in a file whose parse errors suppressed Onshape's semantic pass; the docs and Onshape agree (D14 resolved). |
| Non-ASCII characters | only in comments and string constants | the first one aborted lexing | **fixed**: error `non-ascii-outside-literal` with Onshape's text "Character 'é' (\u00e9) is not a valid token (only US-ASCII allowed outside comments and strings)"; lexing recovers. **Onshape-confirmed** (case 21 [J]). |
| String escapes | `\b \t \n \f \r`, `\u` plus 4 hex digits, the enclosing quote | `\b` and `\f` not handled | **fixed**: `\b` and `\f` added; all documented escapes behave as documented (**Onshape-confirmed**, case 16). `\\` is accepted (case 17: length 3, value `a\b`). `\'` and `\"` are accepted in either quote kind (case 16). Any other escape (`\q`, `\0`, `\/`) is a red lexer error in Onshape, `String '"a\qb"' (\u0022) is not a valid token` (case 18 [A]–[C]), so `undocumented-escape` is now an **error** with that wording (D17). |
| `@` identifiers | reserved for the runtime | accepted | **matches**. The lint `builtin-identifier` is **allow-by-default**: `@size`, `@resize`, `@floor` in user code run with no marker (check 13). `@name` not followed by `(` is a red parse error in Onshape ("mismatched input ';' expecting '('", case 42 [D]): new `builtin-without-call` (error). |
| `::` | punctuator | not lexed | **fixed**: `ColonColon` token, used for namespaced imports |
| `?[` | safe index (`x?[i]`, `b?[]`) | not supported | **fixed**. `c?[0]:1` without spaces lexes as a safe index in Onshape too (red "mismatched input ':'"), `c ? [0] : 1` is fine: **Onshape-confirmed** (case 23). |
| `✨` version placeholder | not documented | accepted (seen in third-party copies) | Onshape 3132 rejects it: header -> red "Character '✨' (\u2728) is not a valid token ..." + "missing NUMBER at ';'" (case 03); import version -> red "Invalid version in import: onshape/std/geometry.fs@✨" (case 02). `version-placeholder` is now an **error** with Onshape's wording; new rule `invalid-import-version` (error) also covers an empty version (case 25 [C]). Element imports carry microversion ids, so only alphanumeric is required there (unverified). Exempt in std modules (D2). |

## Declarations and top level (top-level.html, variables.html, type-tags.html, imports.html)

| Topic | Docs | Before | Now |
|---|---|---|---|
| Namespaced import `NS::import(path:..., version:...)`, `NS::name`, `NS::Type` | imports.html | parse error | **fixed**: `Import.namespace`, `ExprKind::Qualified`, qualified type refs. The interpreter reports namespaced imports as unsupported at runtime. |
| Top-level constructs | imports, functions, predicates, operators, constants, enums, types | top-level `var` accepted | lint `top-level-var` (error) with Onshape's "extraneous input 'var' expecting {...}". **Onshape-confirmed** (case 25 [D]; the whole text at parser 3149, the same on five lines under one header, check 54k, whose expecting set of the second and later line lacks `'import'`). The parser still accepts it so it can recover. |
| Top-level const may not contain a box | top-level.html (Constant declarations) | — | lint `top-level-box`, now **info**: Onshape 3132 shows no marker (case 25 [E]). **Onshape contradicts the docs** at least statically (D16). |
| `var x is T;` without initializer | variables.html (type constraints): must be initialized | accepted | **diagnostic** `typed-var-without-initializer`, now **info**: Onshape 3132 accepts it silently (case 22 [A]); D16 |
| `const x;` | constants must be initialized | accepted | **diagnostic** `const-without-initializer`, now **info**: Onshape 3132 accepts it silently (case 22 [B]); D16 |
| Enum trailing comma, `;` after an enum | not allowed (type-tags.html, Enumerations) | accepted silently | **diagnostic** `enum-trailing-comma` and `enum-trailing-semicolon`, now **allow-by-default** (info if enabled): Onshape 3132 accepts both silently (case 22 [I] [J]); D16. Duplicate enum members are a red error in Onshape ("Duplicate enumeration A", case 27 [B]): `duplicate-enum-member` is now an error. |
| Overloadable operators | only `+ - * / % ^ <`; two arguments (one for unary `-`); at least one custom-type or enum constraint; `<` returns boolean | any operator accepted | **diagnostic** `operator-not-overloadable` (error; Onshape: "mismatched input '==' expecting {'+', '-', '*', '/', '%', '^', '<'}", **Onshape-confirmed**, case 29 [D]). `operator-arity`, `operator-needs-custom-type` and `operator-lt-returns-boolean` are warnings: Onshape shows no static marker (case 29 [A]–[C]). Fixture `pass/operators.fs` covers overloads of `- / % ^`. |
| Predicates | no assignments; no `var` except for-in loop variables; may not share a name with a function | not checked | lints `predicate-declaration`, `predicate-side-effect` and `predicate-return` are **errors** with Onshape's red wording ("Variable declarations are not allowed within predicates or preconditions.", "Assignment statements are not allowed ...", "Return statements are not allowed within predicates or preconditions.", **Onshape-confirmed**, case 04 [A] [B]; check 58b). A C-style `for` header in a predicate is accepted by Onshape (case 04 [C]) and is no longer reported. `predicate-function-name-clash` is a warning (no Onshape marker, case 29 [G]). Predicate preconditions were not visited by `Visitor` (a bug, **fixed**). |
| `typecheck` names a predicate | top-level.html (Type declarations) | — | lint `typecheck-not-predicate` (warning; no Onshape marker, case 29 [H]). `type X;` without `typecheck` is a red parse error in Onshape ("mismatched input ';' expecting {'[', 'typecheck'}", case 29 [I]): `type-without-typecheck` is now an error. |
| `new box(v)` | the only documented `new` form | any `new X(...)` | **diagnostic** `new-non-box`, now an **error**: Onshape: red "mismatched input 'map' expecting 'box'" (case 22 [E]). |
| Imports | `import(path : ..., version : ...)` | — | missing version: red "mismatched input ')' expecting {'import', ID}" (case 25 [A], `import-form` error); unknown std module: yellow "Module not found for import: (path : ..., version : ...)" (25 [B], warning). Namespaced std import and `export import` work (**Onshape-confirmed**, case 26). |
| Duplicate top-level constants, identical-signature functions | top-level.html (Overload resolution) | — | no Onshape marker (case 27 [A] [C]); `duplicate-top-level` and `ambiguous-overload` are now **info**. |

## Statements and expressions (syntax.html, variables.html, type-tags.html, exceptions.html)

| Topic | Docs | Before | Now |
|---|---|---|---|
| `throw;` | valid (rethrow form, exceptions.html) | parse error | Parsed (`StmtKind::Throw(None)`) so recovery keeps a tree, but reported by the new rule `throw-without-value` (**error**, "Expected expression after throw"): Onshape 3132 rejects it, caught or uncaught (cases 19, 20). **Onshape contradicts the docs** (D13). |
| Safe navigation `?.`, `?[i]`, `?[]` | type-tags.html / variables.html | only `?.` | **fixed** |
| `(x).y = z` | "Redundant parentheses are not allowed on the left hand side" | accepted | **diagnostic** `parenthesized-assignment-target` (error, "no viable alternative at input '(m).x ='"). **Onshape-confirmed** (case 22 [C]). |
| for-increment | must be a call or an assignment | anything accepted | lint `for-increment-form` (error, "no viable alternative at input 'i)'"). **Onshape-confirmed** (case 30 [C]). |
| `for (x in arr)` without `var` | top-level.html (Predicates) shows `for (element in y)`; syntax.html shows `for (var x in ...)` | accepted | Onshape 3132 flags the loop variable as unknown, yellow "Variable element not found or is not a variable." (case 45). New rule `for-in-undeclared-variable` (warning) when the name is not an existing local variable. **Onshape contradicts the top-level.html example** (D15); `pass/language.fs` now uses `var`. |
| `x->f(...)` | f must be an identifier | anything accepted | lint `pipe-callee-not-identifier` (error, "mismatched input '->' expecting SEMI"). **Onshape-confirmed** (case 22 [G]). |
| Assignment used as a condition | syntax.html: assignment is a statement | — | `assignment-in-expression` is now an **error** (Onshape: red "mismatched input '='", case 30 [F]). |
| No implicit boolean conversion | syntax.html | — | lint `non-boolean-condition` (warning, Onshape: yellow "Non-boolean operand", case 14) for literals and statically typed values. At runtime Onshape throws "Operand for logical operator was not a boolean." |
| Unquoted map key equal to a visible variable | the docs say this draws a complaint | red "Cannot use flip as map key because there is a variable or constant with that name.  Use (flip) or 'flip' to disambiguate." (check 11: the std function `flip`) | lint `map-key-shadows-variable`, **error** with Onshape's wording, for locals and module or std constants, variables, functions and predicates (enum and type names unverified). Case 30 [D] showed no marker, but that file had red parse errors (lines 11, 14) that masked the semantic checks (**D23**). |
| `switch (x) { k : v }` expression | `switch` is reserved for future use; no expression form is documented | accepted | Onshape 3132 accepts the expression and statement forms with no marker (case 01: `switch` with no match gives `undefined`). `switch-expression` is now **allow-by-default** (D1 resolved). |
| Missing `FeatureScript <n>;` header | every example starts with it | parse error | **diagnostic** `missing-version-header`, now an **error** "Missing FeatureScript version" (**Onshape-confirmed**, case 24). |
| Unreachable code, expression statements without effect | — | — | no Onshape marker (cases 28 [F], 30 [B]); `unreachable-code` and `expression-statement-no-effect` are info. |
| Scope | variables.html | — | Onshape wording mirrored: "Variable a already declared in this scope." (yellow), "Variable b not found." for use before declaration (yellow), "Cannot assign to constant c." (yellow, so `assign-to-constant` is a warning), "Variable unused set but not used" (Onshape **info**, so `unused-variable` is info), "Variable X not found." (yellow, `unknown-identifier` is a warning). All throw at runtime (case 28, 09). |
| Calls | top-level.html (Functions, Overload resolution) | — | wrong argument count: yellow "Function twoArgs with 1 argument(s) not found" (case 31 [A] [C]; `call-arity` warning). Argument type and return type mismatches have no static marker and fail at runtime ("Call typed(string) does not match typed(number)", "Return value should be number, was string"; cases 31 [D], 32): `call-argument-type` and `return-type-mismatch` are warnings. |
| Enums | type-tags.html (Enumerations) | — | yellow "Invalid enum access" and `Type error: value "PURPLE" cannot be enum C33Color` (case 33); `unknown-enum-member` and `invalid-enum-cast` are warnings with that wording. |

## Operator precedence: Onshape-confirmed (FS 3132)

The docs publish no precedence table. The earlier C-like table (with `is`/`as` tighter than
arithmetic and `~` below `+`/`-`) was inferred from library source and was wrong in three
places. Probe expressions evaluated in Onshape 3132 (cases 13–15, `P13.*`–`P15.*`) fix the
table, loosest first (`parser.rs` module docs):

| level | operators | evidence |
|---|---|---|
| 1 | `??` (only the ternary `?:` is looser) | P14.11: `1 ?? 2 \|\| true` is 1, i.e. `1 ?? (2 \|\| true)` (the other grouping would throw on the non-boolean `1`) -> `??` is **looser than `\|\|`** (was: same level) |
| 2 | `\|\|` | P14.* |
| 3 | `&&` | P14.* |
| 4 | `~` | P13.12: `"a" ~ "b" == "ab"` gives `"afalse"` -> **`==` binds tighter than `~`** (was: `~` just below `+`) |
| 5 | `==` `!=` | P13.13–.15 |
| 6 | `<` `<=` `>` `>=` | P13.* |
| 7 | `is` `as` | P14.05 `2 * 3 is number` and P14.06 `1 + 2 is number` are true -> **`is` is looser than `*` and `+`** (was: tighter than arithmetic) |
| 8 | `+` `-` | P13.* |
| 9 | `*` `/` `%` | P13.* |
| 10 | `^` (right-associative) | P13.04 = 512 (`2 ^ 3 ^ 2`) |
| unary | `-` `!` | P15.01–.03, .08: **unary minus binds tighter than `^`** (`-2 ^ 2` = 4) |

Also confirmed: `%` takes the sign of the second operand (P15.07 `-3 % 2` = 1; syntax.html says so,
the interpreter now computes `a - b*floor(a/b)`); a NaN result throws "Invalid number (NaN)"
at runtime (P15.04 `-4 ^ 0.5`). The printer's parenthesisation follows the same table and round-trips
(`printer_round_trips_onshape_precedence`); the doc examples in type-tags.html
(`E.A is E == true`, `2 * meter ~ ""`) still parse as documented. Tests:
`precedence_matches_onshape_3132` (fs-syntax), `onshape_3132_precedence_probes` (fs-interp).

## Error recovery (new)

`parse_module_recovering` reports every syntax error, up to 500 per file. After an error it
resynchronises at the next statement (`;` or `}`) or the next top-level item (`export`,
`function`, `const`, …). The lexer recovers from bad characters. `fscript check` and
`fscript lint` print `file:line:col`, the source line and a caret for every error. When a
file has hard syntax errors, semantic rules still run on the recovered tree, but findings
near an error (and names the broken text would have declared) are filtered out, as Onshape
also keeps reporting through a file after a parse error (case 21).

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
  warnings and 141 infos at the start of milestone 2 to **0 errors, 9 warnings, 41 infos**
  after the Onshape 3132 calibration and the unified static types (the two dimension
  warnings came with the latter; the corpus moved to `v21` with them; the set is the same
  with the account's parser at 3149):

| severity | rule | count | status |
|---|---|---|---|
| warning | `call-argument-type` | 3 | Library issues on rarely taken paths (each verified by hand): `transpose(matrix)` with a `MatrixWithUnits` (matrixWithUnits.fs:164, only `transpose(Matrix)` exists); `regenError(ErrorStringEnum, "edges")` (sheetMetalFlange.fs:3536, no `(ErrorStringEnum, string)` overload); `connectedComponents(..., EntityType.VERTEX)` where `AdjacencyType` is required (topologyUtils.fs:190, a deprecated function). Warnings because Onshape reports argument type mismatches only at runtime (case 31 [D]). |
| warning | `return-type-mismatch` | 2 | `return undefined;` in a `returns EdgeCurvatureResult` function (bridgingCurve.fs:1424); `return;` in a `returns map` function (ruledSurface.fs:994). Onshape: runtime "Function with a return type returned undefined." (case 32). |
| warning | `definition-field-type` | 1 | Doc vs library, see D10 |
| warning | `missing-conditional-definition-field` | 1 | Doc vs library, see D10 |
| warning | `unit-dimension-mismatch` | 2 | Library issue, by the library's own declarations: `decalUtils.fs:234` and `:236` add `2 * PI`, no unit, to `theta`, the angle `atan2` returns (`units.fs:897`); `operator+` is declared for two `ValueWithUnits` only (`units.fs:558`). The cylindrical branch of `getDecalUvSpacePosition`, which the library itself never reaches (its one caller inside the library takes the planar branch). The editor marks nothing there (check 53); regeneration was not observed. |
| info | `missing-definition-field` | 29 | Doc vs library, see D9 (was 97; `setAttribute` `name`/`attribute` and `getAttributes` `name` are optional per case 10) |
| info | `undeclared-definition-parameter` | 8 | `defineFeature` defaults for FeatureScript-only parameters (allowed by library.html#defineFeature-function-map) |
| info | `unreachable-code` | 4 | True positives (code after a `throw`, or after an if/else that returns on every path); Onshape shows no marker (case 28 [F]) |

  No longer reported in the std copy: `unused-variable` (32) and `unused-private-symbol`
  (50). The first is now 0 because the rule covers local *variables* only, not
  constants (Onshape marks neither: check 28b [H]); the second was merged into
  `unused-declaration` in the v6 round, which is exempt in std modules (the findings
  were convention lints Onshape has no marker for: cases 25 [F], 36 [F]). Both were
  reported by the milestone-2 linter, whose rules read differently.

  No longer reported: `annotation-local-variable` (30) and `switch-expression` (29) are
  allow-by-default (D4, D1); `feature-missing-type-name` (14) is not reported without an
  annotation (D7); `predicate-declaration`/`predicate-side-effect` are exempt in std modules
  (D19); `feature-not-exported` fires only with a Feature Type Name (case 40);
  `unused-declaration` (Onshape's yellow "Unused declaration" for unused non-exported feature constants, cases 08, 40) and
  `invalid-import-version` (the mirror's `✨` versions) are in the std-module profile.
* `--no-std` (doc index only) on a user file importing `onshape/std/common.fs`: names that
  are exported by the real std but missing from library.html (`ErrorStringEnum`,
  `FeatureScriptVersionNumber`, `TOLERANCE`, …) gave 3,112 `unknown-identifier`/`unknown-type`
  errors in the corpus run (`../corpus/REPORT.md` 3.3). In doc-index-only mode they are now
  **info** with the note "not in the Standard Library documentation index; lint with the
  std-library source (--std) to resolve it". With the std copy the names resolve through its
  export graph (corpus/runtime use only).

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
    `unknown-parameter-annotation-key` and `unknown-feature-annotation-key`;
  * after the Onshape calibration: `invalid-import-version` (the mirror's `✨` versions),
    `unused-declaration` (non-exported feature constants), and `predicate-declaration` /
    `predicate-side-effect` (D19).

  All of them still apply to user code.

### Doc-vs-library disagreements, resolved with Onshape 3132 evidence

| # | Documentation | Library | Linter decision |
|---|---|---|---|
| D1 | tokens.html lists `switch` as reserved for future use; no switch form is documented | `switch (x) { K : v, ... }` expression at 29 sites | **Resolved by Onshape:** accepted silently (case 01). `switch-expression` is allow-by-default. |
| D2 | the header is `FeatureScript <version>;` | the mirror writes `FeatureScript ✨;` and `version : "✨"` | **Resolved:** Onshape rejects `✨` (cases 02, 03), so it is a mirror artifact. `version-placeholder` and `invalid-import-version` are errors for user code and exempt in std modules. |
| D3 | top-level.html (Predicates): "No assignments … No variable declarations are allowed, except for the loop variable as in for (var ... in ...)" | C-style `for (var i = 0; …; i += 1)` in predicates (curveGeometry.fs:299, valueBounds.fs:690) | **Resolved:** Onshape accepts a C-style `for` header in a predicate (case 04 [C]) and rejects other `var`/assignments with red errors (04 [A] [B]). The header is exempt; the rules are errors again. Std `var` in function preconditions: D19. |
| D4 | annotations.html: annotation values do not have access to function local variables | annotations using predicate parameters (tolerance.fs, 30 references to `parentParameterName`/`field`) | **Resolved by Onshape:** accepted, and both labels work (case 05). `annotation-local-variable` is allow-by-default. |
| D5 | uispec.html (Conditional visibility): conditions may compare prior boolean/enum parameters to fixed values with ==/!= and use && \|\| ! | conditions calling functions (`methodIsControlPoints(definition)`) and presence tests (`definition.x != undefined`) | **Partly resolved:** `!= undefined` has no Onshape marker (case 06 [C]) and is not reported; a call to a non-predicate gives yellow "No matching predicate declaration for flagIsOn" (06 [B]), now `precondition-no-matching-predicate` (error, hides the feature). Calls to predicates are accepted. Other forms stay `precondition-condition-form` info (unverified). |
| D6 | uispec.html (UIHints) documents `UIHint.X` values or arrays of them | string hints, `["DISPLAY_SHORT", "FIRST_IN_ROW"]` (extrude.fs, extend.fs, …) | **Resolved by Onshape:** string and array-of-strings hints are accepted; a misspelt member gives "definition.flip4: Can not convert OPPOSITE_DIRECTON to UIHint" (case 07), mirrored by `uihint-form` (error, hides the feature). |
| D7 | annotations.html: the Feature Type Name "is required on all features"; uispec.html: needed "to be processed as a feature" | 14 `defineFeature` constants without any annotation (primitives.fs, feature.fs, sectionpart.fs) | **Resolved by Onshape:** no marker for a missing Feature Type Name (cases 08, 38 [F]). Nothing is reported without an annotation; an annotation without the key is info. |
| D8 | the docs do not say where a local's scope begins | `const line = line(...)` uses the outer `line` | **Resolved by Onshape:** a shadowing initializer sees the outer binding (case 09 viaShadow = 7); self-reference with no outer binding is "Variable w not found." (09 [C]). Matches the linter. |
| D9 | library.html marks optional fields "Optional" and conditional ones "Required if …"; unmarked fields read as required | the library omits unmarked fields: `setAttribute` `name` (54 calls), `getAttributes` `name` (14), `updateSheetMetalGeometry` `associatedChanges`/`deletedAttributes` (20), `derive` `configuration`, `opFillSurface` `edgesG1/edgesG2/guideVertices`, `opDraft` `inferReferenceOptions`, `opModifyCompositePart` `toRemove`, `opMateConnector` `owner`, `setDimensionedEntities` `queries` | **Partly resolved:** Onshape has no static markers (case 10). `getAttributes` without `name` works; `setAttribute`'s runtime precondition is `definition.name is string \|\| definition.attribute != undefined`, so either satisfies the other. Those are no longer reported. **opDraft resolved 2026-12-11:** the index preserves nested fields, unmarked map groups are optional, and conditions evaluate through ancestor maps. At V3013+ `draft.fs` sets `inferReferences = true` and calls `addInferReferenceOptions`; only the pre-V3013 branch computes `referenceEntityDraftOptions`. Other unmarked fields stay `missing-definition-field` info (unverified). |
| D10 | `holeDefinition` `faceNames` documented as `string`; `opMoveCurveBoundary` `trimTo` "Required if `moveBoundaryType` is `TRIM`" | hole.fs:1335 passes an array; offsetCurveOnFace.fs:185 passes `trimToPoints` (undocumented) instead of `trimTo` | reported as found (1 warning each); **still not testable in Onshape** (v6): there is no static marker for a call of a std op whatever its definition map (check 43), and the op checks its definition only when it runs, which needs a Part Studio with geometry |
| D11 | uispec.html lists the parameter annotation keys per kind and the feature annotation keys | `"Column Name"`, `"AdditionalBoxSelectFilter"`, `"MaxNumberOfPicks"` on arrays, feature key `"Deprecated"`; undocumented definition fields (e.g. `opBoolean` `allowSheets`, `eraseImprintedEdges`) | **Resolved by Onshape:** no unknown annotation key is flagged (case 11 [A]–[F], 38). `unknown-*-annotation-key` are allow-by-default. Array parameters get Onshape's own checks instead: "Array parameter requires annotation field \"Item name\"", "Array parameter with MaxNumberOfPicks must have a driven query", "Array parameter not defined before loop" (case 11; `array-parameter-annotation`, `array-parameter-loop`). Undocumented definition fields stay `unknown-definition-field` (unverified; exempt in std modules). |
| D12 | top-level.html (Type declarations): "The typecheck predicate currently only serves as documentation for the type" | — | **Consistent with Onshape:** `{n : 3} as C12Even` is not rejected (case 12, otherwise inconclusive). `typecheck-failed` stays a warning; a second run with Monitor on was not made in the v6 round either (it needs a feature inserted in a Part Studio, which the harness does not do). |

### Doc-vs-Onshape discrepancies (FS 3132)

| # | Documentation | Onshape 3132 | Linter decision |
|---|---|---|---|
| D13 | exceptions.html shows a bare `throw;` (rethrow) | red "Expected expression after throw", caught or uncaught (cases 19, 20) | `throw-without-value` (error) citing both; the parser still builds `Throw(None)` for recovery |
| D14 | tokens.html: `++` and `--` "are not supported" | refused: "Autoincrement operators (++ and --) are not allowed" (check 52); `'++'`/`'--'` are grammar tokens (case 23) | **resolved 2026-12-08**: the docs and Onshape agree. Tokens added; postfix `x++`/`x--` desugared to `x += 1`/`x -= 1`, `increment-operator` **error**. The earlier "accepted silently" (case 21 [M]) was in a file whose parse errors suppressed Onshape's semantic pass. |
| D15 | top-level.html (Predicates) example: `for (element in y)` without `var` | yellow "Variable element not found or is not a variable." (case 45) | `for-in-undeclared-variable` (warning); fixture `pass/language.fs` uses `var`, the original form is in `fail/onshape_3132_contradictions.fs` |
| D16 | type-tags.html: no enum trailing comma or `;`; variables.html: typed `var` and `const` must be initialized; top-level.html: no box in a top-level constant | all accepted with no marker (cases 22 [A] [B] [I] [J], 25 [E]) | enum forms allow-by-default; the others info |
| D17 | tokens.html lists the escapes; it does not say what other escapes do | any other escape is a red lexer error, `String '"a\qb"' (\u0022) is not a valid token` (case 18) | `undocumented-escape` error with that wording |
| D18 | tokens.html keyword list omits `silent` | `silent` as a name: red "mismatched input 'silent' expecting ID" (case 21) | reported as `reserved-word` outside member position |
| D22 | type-tags.html (Enumerations): "trailing comma and semicolon are not allowed" | a trailing comma is accepted with no marker and the members work (`Plain10.TWO => TWO`, also in an annotated and a control enum; check 10; also case 22 [I]) | `enum-trailing-comma` allow-by-default, Onshape-confirmed; doc-vs-implementation discrepancy |
| D23 | type-tags.html / variables.html (Maps): an unquoted key that names a variable needs `(x)` or `"x"` | red "Cannot use flip as map key because there is a variable or constant with that name.  Use (flip) or 'flip' to disambiguate." for the std function `flip` (check 11); case 30 [D] (a local) was masked by parse errors | `map-key-shadows-variable` error, Onshape wording; std functions count as constants |
| D19 | top-level.html (Predicates) applies to preconditions too | the std copy declares `var` in function preconditions (instantiator.fs:116, sectionpart.fs:384); in user code Onshape rejects it (case 04) | exempt in std modules only (std-module profile) |

Checks that go further than Onshape's static analysis (not discrepancies; the docs define
the rule and Onshape enforces it at runtime): wrong-dimension bound specs and non-integer
`IntegerBoundSpec` defaults (case 35, runtime "Precondition failed (...)"), bound-spec kind
mismatches (case 37, runtime "Call isLength(..., AngleBoundSpec (map)) does not match ...").
They stay errors at parameter sites, marked "beyond Onshape static"; bound-spec constants
used only as values are warnings (Onshape accepts them, case 36 [B] [D]).

## v4: std-source facts, version awareness, imports (corpus round)

Grounding stays the documentation; nothing below changes the grammar.

* **std-source basis.** With a std copy loaded, the linter reads facts from its source as
  runtime/index data: exported names, declared signatures of undocumented functions,
  `@field` doc comments, `param.x` reads in exported functions, top-level precondition
  checks, and literal map keys of std-internal calls. Findings that rest on them carry
  `basis: "std-source"` and name the module. The documentation index stays the citation.
  Example: library.html's `skConstraint` table has no `localFirst` / `localSecond`; the std
  source passes both, so they are accepted (doc-vs-library gap, **D20**).
* **Documented "required" fields.** library.html marks many definition fields required
  that the std precondition treats as optional (corpus: 27 model hits). A missing
  documented-required field is now info unless the std precondition checks it
  unconditionally (then a warning, std-source) (**D21**, unverified in Onshape).
* **Version awareness.** (Updated in v4.1 below.) A std copy has a version (highest numeric header, else the highest
  `FeatureScriptVersionNumber` member: mirror 2960, snapshot 3132); without one the
  reference is 3132. For files with an older header, std-API existence findings are info,
  with a note (Onshape check 11b: `BoundingType.SYMMETRIC` and `SecondDirectionBoundingType`,
  removed by 3132, are valid at header 1420), while `call-arity` keeps its warning (11b: the
  4-argument `setProperty` still warns at 1420 and throws). The original v4 basis was the
  corpus (27/61 old models had std-API errors, 0/15 models at >= 2000).
* **Pipe form in preconditions.** syntax.html: "x->f(y, z) is equivalent to f(x, y, z)",
  so `definition.x->isLength(B);` is treated as the parameter spec `isLength(definition.x, B);`
  (also in visibility conditions). Confirmed by Onshape check 12, which also accepts a
  predicate call and a computed key (`definition["mo" ~ "de"] == E.B`) as conditions.
## v4.1: Onshape checks 01–15 (FS 3132)

| Check | Onshape 3132 | Linter now |
|---|---|---|
| 01 setAttribute / getAttributes without `name` | no marker; works for plain and typed attributes | not flagged (`data/onshape_facts.json`) |
| 02 `var` / assignment in a feature precondition | yellow "Unexpected statement type (variable declaration)" / "(assignment)" + "precondition analysis failed"; feature not offered | new `precondition-unexpected-statement` **error** (feature-hiding policy) with that text, plus `precondition-analysis-failed`; `predicate-declaration` / `predicate-side-effect` no longer fire in feature preconditions |
| 03 `const` and C-style `for` in a function precondition | no marker; works, the precondition is enforced at runtime | not flagged (`const` exempt in function preconditions; `var` there stays an error, unverified; predicate bodies unchanged, case 04) |
| 04 `return undefined;` / `return;` with a return type | no marker; runtime "Function with a return type returned undefined." and the call throws | `return-type-mismatch` warning with that text |
| 05 std overload mismatches | no marker; runtime "No matching function for regenError(...)", "Call transpose(map) does not match transpose(Matrix)"; calls throw | `call-argument-type` warning; wording follows Onshape ("No matching function for" with several overloads) |
| 06 version-gated read of an undeclared parameter | no marker; reads undefined | `undeclared-definition-parameter` now info |
| 07 private unannotated helper feature; dead code | no marker; works | not flagged / `unreachable-code` info |
| 08 ErrorStringEnum, FeatureScriptVersionNumber, TOLERANCE, makeQuery; `getCurrentVersion(context, 2)` | names resolve; yellow "Function getCurrentVersion with 2 argument(s) not found" (undocumented function) and it throws | no error ever (info in doc-index-only mode); `call-arity` warning from the std-source signature |
| 09 legacy `"min"`/`"max"` at header 3132 | yellow "definition.count: min and max no longer allowed (see valueBounds.fs documentation)" at the constant used as bounds, "definition.count: Expected a range", "precondition analysis failed"; feature not offered; an unused legacy constant is silent | `bound-spec-legacy-minmax` **error** with that text where the spec is used as bounds (inline or through a constant), info where it is only a value; a second finding of the same rule carries "Expected a range" at the quantity-predicate call, as Onshape's 34:9 companion marker does (for inline specs that position is not Onshape-observed). Older headers: info (09b). Cutoff: the std mirror's valueBounds.fs drops the min/max handling at version 442.0 (commit a52c793c, `@size(value) == 1` required); Onshape checks this in its precondition analysis of that source (anchors: 347 accepts, 3132 rejects) |
| 09b legacy `"min"`/`"max"` at header 347 | silent; feature offered | `bound-spec-legacy-minmax` info for older headers (`when_older`) |
| 10 enum trailing comma | silent; values work | `enum-trailing-comma` allow-by-default, Onshape-confirmed (D22) |
| 11 removed std API at 3132 | yellow "Invalid enum access: BoundingType.SYMMETRIC", "Variable SecondDirectionBoundingType not found.", "Function setProperty with 4 argument(s) not found"; red flip map key | warnings with that wording (the enum finding now spans `BoundingType.SYMMETRIC`, as Onshape's 29:36); `map-key-shadows-variable` error |
| 11b same at header 1420 | names valid; arity mismatches still warn and throw | existence findings info; `call-arity` warning, not version-sensitive |
| 12 condition forms | pipe form, predicate call, computed key all work | nothing fires (computed keys accepted) |
| 13 `@size`, `@resize`, `@floor` in user code | no marker; runs | `builtin-identifier` allow-by-default |
| 14 skConstraint `localFirst` / `localSecond` | no marker | not flagged (std-source fields, D20) |
| 15 `var v is vector` | yellow "Expected type declaration vector."; runs | new `expected-type-declaration` warning with that text (was an `unknown-type` error) |
| 15 `plane(plane(cs))` | no marker; runtime "Call plane(Plane (map)) does not match plane(CoordSystem)" | `call-argument-type` stays a warning |

Modelled since v5 (check 11): yellow "definition.endBound: Enum used as parameter type must be
exported" at 28:32 is `enum-parameter-not-exported`, extended beyond same-module enums: an enum
supplied by the std library or a resolved import must be in the module's export closure (own
`export` items plus transitive `export import` — geometry.fs -> extrude.fs -> extrudeCommon.fs ->
boundingtype.gen.fs for `BoundingType`); silent without a std copy or when an `export import`
cannot be resolved. The finding sits on the parameter type inside `add_param`, so it carries
Onshape's `definition.<param>: ` prefix (missing until v5), and hides the feature (the 24:14
"precondition analysis failed" companion). A transitive `export import` chain of user modules
satisfies Onshape: silent (checks 17, 17c, v6). An enum supplied by a plain import of another tab
of the document gets the same pair (check 46), silent under `export import` of that tab (check
46d); through a namespaced import the pair is Onshape-only, the linter being blind to the
qualified type `is NS::Enum` (check 46e). **Closed 2026-12-08:** a namespaced import that
resolves is read like a plain one, so the qualified type gets the pair (check 46e, 25:30 with
the 22:14 companion), and a member the tab does not export is an unknown name (check 46c).

## The grammar questions of 2026-12-08 (checks 47-52)

Six questions about constructs the parser did not know, asked in a live session on Onshape
FeatureScript 3132 (the same account and document as the earlier rounds; the records are in
`tests/onshape/checks/`):

| # | question | Onshape 3132 | the linter now |
|---|---|---|---|
| 47 | `type X [...]`, the bracketed form of a type declaration | accepted with a number in the brackets (`[1]`, `[2]`, `[0]`, `[3132]`, `[9999]`); empty brackets red "missing NUMBER at ']'", a name red "mismatched input 'x' expecting NUMBER". The number is not a version (a version beyond the parser is refused) | the bracketed form is accepted; the number is read and ignored, for its meaning was not observed |
| 48 | `export annotation { ... }` | refused, as the parser refuses it: "mismatched input 'annotation' expecting {'enum', 'type', 'function', 'predicate', 'operator', 'typeconvert', 'const', TOP_SEMI}" | the two agree |
| 49 | the statement form of `switch` (arms separated by `;`) | refused: "mismatched input ';' expecting {',', '}'}" | the two agree |
| 50 | the `typeconvert` keyword | refused as a name ("extraneous input 'typeconvert' expecting TOP_SEMI"), but a top-level declaration form: the expected tokens of check 48 name it beside `enum`, `type`, `function`, `predicate`, `operator` and `const`. What it declares was not observed | the two agree on the name; the linter knows no form of the declaration |
| 51 | a `\u` escape that is half of a surrogate pair | accepted (no marker) | the lexer now combines the pair into one character, as tokens.html requires ("the same as in Java or JavaScript"); it decoded two replacement characters before |
| 52 | the postfix `++` / `--` | refused: "Autoincrement operators (++ and --) are not allowed", for an assignable operand and for one that is not | `increment-operator` is an **error** now, with Onshape's wording; the tree keeps the desugared `x += 1` |

## Not covered / unresolved

The v6 round (2026-12-07, `docs/retired/v6-plan.md`) gave the standing list a verdict each; the
evidence is in the rule registry (`docs/RULES.md`), the files in `tests/onshape/checks/`.

* **Confirmed:** case 42 [A]–[C] (`unknown-type`, `unknown-namespace`, `unknown-std-symbol`),
  re-run without the parse error that masked them (check 42b); `precondition-unrecognized-statement`
  (check 02b: try, loop, throw, a string literal and a box reference in a precondition); the
  documented lookup-table form (check 44, silent); a transitive `export import` chain (checks 17, 17c).
* **Runtime-only:** case 31 [B] (`opExtrude` with 2 arguments). Onshape has no static arity marker
  for a call of a std symbol that is a `const` function literal, whatever the arguments and the
  context; `export function` declarations and functions of the module are marked (check 43). The
  call throws ("Cannot call a function that takes 3 arguments with 2"), so the linter's
  `call-arity` there is beyond Onshape static.
* **Silent, by a version search:** an unused declaration is marked by Onshape from FeatureScript
  1948 on (check 26's text at ten headers); an older file gets `unused-declaration` as an info.
  A name no import the linter can read supplies is `likely-undeclared-variable`, an info since the
  corpus triage (3 sites, none marked by Onshape). An import of an uploaded tab (a BLOB element,
  `icon::BLOB_DATA`) is not an unresolved module: silent on both sides (differential 2a).
* **Still not testable:** D10 and the std op definition maps — no static marker for a call of a std
  op whatever its definition map (check 43), and the op checks its definition only when it runs.
* **Confirmed in a second session, through a committed scratch tab** (created for the checks
  and deleted; checks 46–46e): a plain import of another tab resolves its exported names and
  gives the linter's markers (46, 46b); a namespaced import of it is silent and its names
  resolve, a member the tab does not export is a red error ("Variable T46::scratchHidden not
  found.", 46c), and a version that does not exist is accepted without a notice (46c).
  **Closed 2026-12-08:** the linter reads a namespaced import that resolves (`--import-map`, or
  `<element id>.fs` beside the file) like a plain one — the exported names are known, so a
  member the tab does not export is an `unknown-identifier` with Onshape's wording, a call with
  the wrong arity is a `call-arity`, a member the tab's enum does not have is an
  `unknown-enum-member`, and the tab's enum as a parameter type is an
  `enum-parameter-not-exported` (46c, 46e). A namespace that does not resolve, an uploaded tab
  (`icon::BLOB_DATA`) and a member of the standard library are as before. **Re-recorded
  2026-12-08:** the scratch tab was recreated in the verification document, the five checks that
  import it (46, 46b, 46c, 46d, 46e) were run against it, and their records replaced; the two
  namespaced checks now show the linter's findings against Onshape's own markers.
* **Not observed:** case 12 with Monitor on (inconclusive: the first run showed nothing) and the
  regeneration halves of check 14 (a solved sketch with `skConstraint`'s undocumented fields)
  and 21b: both need a feature inserted in a Part Studio, which the harness does not do
  (`tests/onshape/pending/README.md`); right-associativity of `^` beyond P13.04. The runtime
  semantics of `++` are moot: Onshape refuses the operator (check 52). The session of
  2026-12-09 tried again and stopped at the same place: the v4 round's "alt+C search" is the
  *tool* search, and nothing was found that inserts a feature into the Part Studio. Check 14
  was re-recorded (settled, no notices, as the check expects) and its header no longer says
  that its file had a defect.
* An element (Part Studio) import is "Module not found for import" in Onshape (check 45); the
  linter cannot tell a Part Studio from a Feature Studio it cannot read and reports
  `unresolved-import` (info).
* The corpus and std-library tests need the std copy. With it present (as here) they all
  run. Without it, they skip with a note.
