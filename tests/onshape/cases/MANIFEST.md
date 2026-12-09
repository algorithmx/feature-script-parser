# Onshape Feature Studio verification cases

Purpose: confirm or refute the FeatureScript linter's doc-derived / unverified rules against the real Onshape compiler. 45 cases. Live Onshape FeatureScript version: **3132** (the linter's doc index and std mirror are v2960).

Files: `NN-slug.fs` (placeholder `VERSION`), `ready/NN-slug.fs` (VERSION=3132, paste these), `apply_version.sh N`, `results-template.csv`, `tools/` (generator; not needed to run the cases).

## How to run (read once)

Setup (once): in a scratch document create one **Feature Studio** (call it `FS`) and one **Part Studio** (call it `PS`). Nothing else.

**Step 1: static check (every case).** In `FS` select all, delete, paste the whole content of `ready/NN-slug.fs`. Wait ~3 s for analysis. Onshape analysis (docs: debugging-in-feature-studios) shows parse errors and semantic/precondition warnings inline, and needs no commit. Hover every marker. Record for EVERY marker: line number, colour/severity (red error / yellow warning / other), and the exact message text. Record "none" if there are no markers. Lines carry `// [A]`-style tags; the detail section of each case maps tag -> line number -> what the linter predicts. Record untagged markers too.

**Step 2: run (only cases whose mode is R or M).** Commit the Feature Studio (execution only happens on committed code). Switch to `PS`, delete features left from the previous case, and add each feature listed under "Part Studio features" (they are all named `ZZ<case number>...`; look for them in the custom-feature list). If a feature is missing from the list, record that. Open the notices pane and copy every line starting with `PROBE` verbatim, plus any error/warning/info notice text and each feature's status colour. If the feature dialog is visible, note the parameter labels/defaults when the case asks. If a new feature does not appear or shows stale behaviour, update the Part Studio to the latest committed version of `FS`.

**Mode M** = additionally click "Monitor <Part Studio>" in the Feature Studio toolbar (or in the notices pane) after step 2 and record any typecheck warnings (docs: typechecks only run in monitored Part Studios).

**Mode S** = static only (no Step 2). **Header variants** (cases whose file does not start with the normal header) must replace the whole text, as stated in the file.

**If the editor blocks commit or Part Studio features cannot run because of an error in the file:** record that as `BLOCKED` in the verdict and continue; do not edit the case.

**Verdict values** (column `verdict` in `results-template.csv`): `CONFIRMS` (Onshape agrees with the linter prediction for the tagged lines/probes), `CONTRADICTS` (Onshape disagrees: say which tag/probe in `observed_messages`), `MIXED` (some tags agree, some do not: list them), `INCONCLUSIVE`, `BLOCKED`. Fill `observed_compile_errors` as `L12 error "text"; L15 warning "text"` (or `none`), `observed_messages` with notice texts and feature-list/dialog observations, `observed_console` with the verbatim PROBE lines.

If a parse error appears to hide markers on later lines (several cases contain deliberately invalid syntax, e.g. 21, 22, 23), say so in `observed_messages`; do not edit the file.

Do NOT correct the case files, even if they look wrong to you; report instead.

Case counts: 45 total; mode S (static only) 13, R (static + run) 27, M (static + run + Monitor) 5.

## Summary table

| case file | mode | question | what to observe | linter's current prediction (run on ready/ file) | doc citation | version gap 2960 -> 3132 |
|---|---|---|---|---|---|---|
| `01-switch-expression.fs` | R | D1: Is `switch (x) { K : v, ... }` accepted (expression and statement form) although tokens.html lists `switch` as reserved? What does it evaluate to? | Static: marker on [A]/[B]? Part B: console lines for PROBE 01.x. | no diagnostics \| probe values: see detail | tokens.html (Reserved for future use); no switch form documented | Language feature; low risk of version difference. |
| `02-placeholder-import-version.fs` | S | D2a: Is the import version string `"✨"` (mirror placeholder) accepted/flagged by Onshape? | Marker on [A]? Message text. (A normal valid import is already on line 2.) | [A] invalid-import-version(E) | top-level.html (Imports); `✨` undocumented | none |
| `03-placeholder-header.fs` | S | D2b: Is the header `FeatureScript ✨;` accepted by Onshape? HEADER VARIANT: replace the whole Feature Studio text with this file (line 1 is NOT the normal header). | Marker on line 1 [A]? Message text; does the rest of the file get analyzed? | [A] version-placeholder(E) | top-level.html / tutorials header form `FeatureScript <version>;` | none |
| `04-predicate-var-assign-for.fs` | R | D3: Does Onshape enforce 'no assignments / no var declarations / no C-style for in predicates'? (docs say forbidden; std library does it.) | Static markers on [A]-[D]; Part B console: whether calling each predicate works. | [A] predicate-declaration(E); [B] predicate-side-effect(E) \| probe values: see detail | top-level.html (Predicates) | std 3132 library may differ from the v2960 mirror but this tests the language, not the library. |
| `05-annotation-local-variable.fs` | R | D4: Can an annotation value use a predicate parameter / function local (docs: no access), or a top-level constant? | Static markers on [A]/[B]; Part B: the label of the parameters shown in the feature dialog (what is their Name?), and any notices. | no diagnostics \| probe values: see detail | annotations.html (annotation values do not have access to function local variables) | none |
| `06-precondition-condition-forms.fs` | S | D5: Which `if (...)` condition forms does precondition analysis accept: ==/!= on prior params, a function call, `!= undefined`? | Markers on [A]-[C] (precondition analysis warnings). | [B] precondition-no-matching-predicate(E); L15 precondition-analysis-failed(E) | uispec.html (Conditional visibility) | none |
| `07-uihint-forms.fs` | S | D6: Is `"UIHint"` accepted as a string / array of strings, or only `UIHint.X` / arrays of them? | Markers on [A]-[D]. | L10 precondition-analysis-failed(E); L23 uihint-form(E) | uispec.html (UIHints) | UIHint enum members may have been added after 2960 (names used here exist in std for years). |
| `08-feature-type-name.fs` | R | D7: Is a defineFeature constant without an annotation / without "Feature Type Name" / without export flagged, and does it appear as a feature? | Static markers [A]-[D]. Part B: in the Part Studio feature list (search 'ZZ08'), which of the named features are offered (ZZ08 control, ZZ08 notexported)? | [A] unused-declaration(W); [B] feature-missing-type-name(I); [D] feature-not-exported(E), unused-declaration(W) \| probe values: see detail | annotations.html / uispec.html (Feature annotations; Defining a feature dialog) | none |
| `09-local-shadows-outer.fs` | R | D8: Does a local `const f = f();` see the outer `f` in its own initializer? Nested-scope redeclaration? Self-reference with no outer binding? | Static markers [A]-[C]; console PROBE 09.x. | [C] use-before-declaration(W) \| probe values: see detail | variables.html (Statement blocks) - scope start not specified | none |
| `10-optional-definition-fields.fs` | R | D9: Are definition-map fields that library.html does not mark 'Optional' really optional (std calls omit them)? Negative control: a truly required field missing. | Console PROBE 10.x (no throw vs THROWS and the message). | L31 missing-definition-field(W); L33 missing-definition-field(I); L33 missing-definition-field(I) \| probe values: see detail | library.html (getAttributes / setAttribute definition fields) | VERSION-SENSITIVE: std precondition of getAttributes/setAttribute may differ between 2960 and 3132. |
| `11-undocumented-annotation-keys.fs` | R | D11: Does Onshape flag annotation keys that uispec.html does not list (std uses some)? Control: a clearly bogus key. | Markers on [A]-[F]; Part B: does the feature insert, and does the dialog show 6 parameters? | [C] array-parameter-annotation(E); L10 precondition-analysis-failed(E); L20 array-parameter-annotation(E); L21 array-parameter-loop(E) \| probe values: see detail | uispec.html (Feature annotations; per-parameter annotation keys) | Documented key set may have grown by 3132. |
| `12-typecheck-monitor.fs` | M | D12: Is a custom type's `typecheck` run when a value is tagged `as T`? (docs: not executed; Onshape debugging page: only in Monitor mode, as a warning). | Run the feature twice: (1) plain Part Studio, (2) after clicking 'Monitor' on the Part Studio from the Feature Studio toolbar. Record console and any typecheck warning. | no diagnostics \| probe values: see detail | top-level.html (Type declarations); debugging-in-feature-studios.html (Type checking) | none |
| `13-precedence-arith-concat.fs` | R | Operator precedence/associativity: + - * / % ^ ~ == < (docs publish no table). | Console lines 'PROBE P13.xx => value'. Record all verbatim. P13.00 must be 2 or the harness itself is broken (then also report the compile/runtime error). | no diagnostics \| probe values: see detail | syntax.html (Expression types: binary operators) - no precedence table; type-tags.html examples | none |
| `14-precedence-logic-is-as.fs` | R | Operator precedence: && \|\| ! ?: ?? and `is` vs arithmetic/unary. | Console lines 'PROBE P14.xx => ...'. THROWS lines are meaningful (they select between interpretations); record the printed exception too. | L41 non-boolean-condition(W); L42 non-boolean-condition(W) \| probe values: see detail | syntax.html; tokens.html (?? operator); type-tags.html (`E.A is E == true`) | none |
| `15-precedence-unary-minus-pow.fs` | R | Unary minus vs `^` (`-2 ^ 2`), unary minus vs `%`, unary minus vs postfix `->`. | Console lines 'PROBE P15.xx => ...'. | no diagnostics \| probe values: see detail | syntax.html (Unary operators; binary operators) | none |
| `16-escapes-documented.fs` | R | Control: the documented string escapes (\b \t \n \f \r \uXXXX and the enclosing quote) are accepted and give the expected lengths. | Static: any marker? Console 'PROBE 16.x'. | no diagnostics \| probe values: see detail | tokens.html (string constants) | none |
| `17-escape-backslash.fs` | R | Is the escape `\\` (two backslashes) accepted, and does it produce ONE backslash? (docs do not list it) | Marker on [A]? Console 'PROBE 17.x'. | no diagnostics \| probe values: see detail | tokens.html (only b t n f r, \u, enclosing quote are listed) | none |
| `18-escapes-undocumented.fs` | R | What happens with escapes outside the documented set: `\q`, `\0`, `\/`, the other quote kind? | Markers on [A]-[E] (note text). If the Feature Studio will not commit, report 'blocked' and skip Part B. Console 'PROBE 18.x' gives the string length (2 means backslash kept; 1 means escape resolved). | [A] undocumented-escape(E); [B] undocumented-escape(E); [C] undocumented-escape(E) \| probe values: see detail | tokens.html (string constants) | none |
| `19-bare-throw-caught.fs` | R | What value does a bare `throw;` raise (what does `catch (e)` receive)? What does a bare `throw;` inside a catch block rethrow? | Console lines PROBE 19.x. Static marker on [A]? | [A] throw-without-value(E); [B] throw-without-value(E); L35 unused-variable(I) \| probe values: see detail | exceptions.html (throw; listed as valid) | none |
| `20-bare-throw-uncaught.fs` | R | What does Onshape show when a feature body executes a bare `throw;` uncaught (feature status, notice text)? Compared with `throw "custom message";`. | Insert BOTH features. For each: feature status (red/orange/ok), notice text verbatim. | [A] throw-without-value(E) \| probe values: see detail | exceptions.html | none |
| `21-lexical-errors.fs` | S | Lexical rules: reserved-for-future-use words (assert case default do switch), keywords `inf`/`typeconvert` as names, `case` as member name, non-ASCII in an identifier, `++`/`--`. | Marker on each line [A]-[O] (parse error or not, message). | [A] reserved-word(E), reserved-word(E); [B] reserved-word(E), reserved-word(E); [C] reserved-word(E), reserved-word(E); [D] reserved-word(E), reserved-word(E); [E] reserved-word(E), reserved-word(E); [F] reserved-word(E); [G] syntax-error(E); [H] syntax-error(E), syntax-error(E); [I] reserved-word(E), reserved-word(E); [J] non-ascii-outside-literal(E); [M] increment-operator(E); [N] increment-operator(E), syntax-error(E) | tokens.html (Tokens and Keywords; Reserved for future use; only comments/strings may be non-ASCII; ++ -- not supported) | none |
| `22-misc-syntax-errors.fs` | S | Various documented-invalid statements: typed var without initializer, const without initializer, parenthesised assignment target, `new` of non-box, arrow with non-identifier callee, enum trailing comma / semicolon. | Markers on [A]-[K]. | [A] unused-declaration(W), typed-var-without-initializer(I); [B] unused-declaration(W), const-without-initializer(I); [C] unused-declaration(W), parenthesized-assignment-target(E); [D] unused-declaration(W); [E] unused-declaration(W), new-non-box(E); [F] unused-declaration(W); [G] unused-declaration(W), pipe-callee-not-identifier(E); [H] unused-declaration(W); [I] unused-declaration(W); [J] unused-declaration(W); [K] unused-declaration(W) | variables.html (type constraints); syntax.html; type-tags.html (Assignment and copying; Enumerations); variables.html (Box) | none |
| `23-safe-index-spacing.fs` | R | Does `c?[0]:1` (no spaces) lex as a safe index and fail, while `c ? [0] : 1` is a ternary? | Markers on [A]/[B]. Part B only if it commits: console PROBE 23.x. | [B] syntax-error(E) \| probe values: see detail | type-tags.html / variables.html (safe navigation ?[ ]) | none |
| `24-no-header.fs` | S | Is a Feature Studio without the `FeatureScript <n>;` header (and without any import) accepted? HEADER VARIANT: replace the entire text with this file. | Any marker, esp. on line 1? Does the studio work after deleting the header? | [A] missing-version-header(E) | tutorials/create-a-slot-feature.html (every example starts with the header) | none |
| `25-top-level-forms.fs` | S | Top-level forms: import without version, nonexistent std module, empty version string, top-level `var`, top-level constant holding a `box`. | Markers on [A]-[F]. | [A] import-form(E); [B] unknown-std-module(W); [C] invalid-import-version(E); [D] top-level-var(E), unused-declaration(W); [E] unused-declaration(W), top-level-box(I); [F] unused-declaration(W) | top-level.html (Imports); imports.html (`export import(... version : "")` shown) | VERSION-SENSITIVE for [B] only if a module named nosuchmodule were ever added (it won't). |
| `26-namespaced-import.fs` | R | Namespaced import `NS::import(...)` and `NS::symbol` use; `export import`. | Markers on [A]/[B]; console PROBE 26.x. | no diagnostics \| probe values: see detail | imports.html (Any import can optionally be prefixed by a namespace) | none |
| `27-duplicate-declarations.fs` | R | Duplicate top-level constant, duplicate enum member, two functions with identical signature, vs distinct overloads. | Markers on [A]-[D]; Part B console (only if it commits). | [A] duplicate-top-level(I); [B] unused-declaration(W), duplicate-enum-member(E); [C] ambiguous-overload(I) \| probe values: see detail | top-level.html (Overload resolution); duplicates not documented | none |
| `28-scope-redeclare-usebefore.fs` | R | Same-scope redeclaration (`var a` twice), use before declaration, assignment to const, unknown identifier, unused variable, unreachable statement: what does Onshape's analysis say and what happens at runtime? | Markers on [A]-[F] (severity colour + text); console PROBE 28.x. | [A] redeclared-variable(W); [B] use-before-declaration(W); [C] assign-to-constant(W); [D] unused-variable(I); [E] unknown-identifier(W); [F] unreachable-code(I) \| probe values: see detail | variables.html (Variables and constants; Statement blocks); syntax.html | none |
| `29-operator-predicate-type-rules.fs` | S | Operator overload rules, and predicate/type rules (name clash with a predicate; typecheck naming a non-predicate; type without typecheck). Operators: needs a custom type; `<` must return boolean; arity; non-overloadable operator `==`. (If Onshape accepts [A] it may alter `+` in this studio; re-paste the next case.) | Markers on [A]-[I]. | [A] operator-needs-custom-type(W); [B] operator-lt-returns-boolean(W); [C] operator-arity(W); [D] operator-not-overloadable(E); [G] predicate-function-name-clash(W); [H] typecheck-not-predicate(W); [I] type-without-typecheck(E) | top-level.html (Operator Overloads) | none |
| `30-statement-rules.fs` | R | Statement rules: non-boolean `if`, no-effect expression statement, for-increment that is not call/assignment, unquoted map key equal to a variable, duplicate map keys, assignment used as a condition. | Markers on [A]-[F]; console PROBE 30.x. | [B] expression-statement-no-effect(I); [C] for-increment-form(E); [D] map-key-shadows-variable(E); [E] duplicate-map-key(W); [F] unused-variable(I), assignment-in-expression(E) \| probe values: see detail | syntax.html (Statement types); type-tags.html (Maps); variables.html (Map) | none |
| `31-call-arity-and-types.fs` | R | Call with too few / too many args and a wrong argument type: does analysis flag it, and what does runtime say? | Markers on [A]-[D] (analysis may be silent); console PROBE 31.x. | [A] call-arity(W); [B] call-arity(W); [C] call-arity(W); [D] call-argument-type(W) \| probe values: see detail | top-level.html (Overload resolution); library.html (opExtrude, qEverything) | VERSION-SENSITIVE for [B]/[C]: std signatures of opExtrude/qEverything could have gained overloads by 3132. |
| `32-return-types.fs` | R | `returns T` enforcement: returning the wrong type, `return;` from a `returns map` function, falling off the end of a `returns boolean` function. | Markers [A]-[F]; console PROBE 32.x. | [A] return-type-mismatch(W); [B] return-type-mismatch(W); [C] return-type-mismatch(W); [D] return-type-mismatch(W) \| probe values: see detail | top-level.html (Functions) | none |
| `33-enum-members.fs` | R | Unknown enum member of a user enum / std enum; string-to-enum conversion with an invalid string. | Markers [A]-[C]; console PROBE 33.x. | [A] unknown-enum-member(W); [B] unknown-enum-member(W); [C] invalid-enum-cast(W) \| probe values: see detail | top-level.html (Enumeration declarations); type-tags.html (Enumerations); library.html#EntityType | VERSION-SENSITIVE for [B] (EntityType members could change; none expected). |
| `34-bound-unitless-length.fs` | M | HEADLINE: `isLength(x, { (unitless) : [0, 1, 10] } as LengthBoundSpec)`: static analysis? Dialog? Runtime default? Monitored typecheck? | Static marker on [A] (precondition analysis). Part B: insert ZZ34a: does it insert, what is the length field default, any notice? Repeat ZZ34b (control, meter). Then Monitor the Part Studio and record typecheck warnings. | [A] bound-spec-unit(E) \| probe values: see detail | library.html#LengthBoundSpec (keys are length units); units module | VERSION-SENSITIVE: LengthBoundSpec's typecheck/canBeLengthBoundSpec could have been tightened/loosened after 2960. |
| `35-bound-wrong-dimension.fs` | M | Bound-spec unit of the wrong dimension: degrees for a LengthBoundSpec, metres for an AngleBoundSpec, metres for an IntegerBoundSpec. Control: degrees for an AngleBoundSpec. | Static markers [A]-[D]. Insert ZZ35a-d: dialog default / notices. Then Monitor and record typecheck warnings. | [A] bound-spec-unit-dimension(W); [B] bound-spec-unit-dimension(W); [C] bound-spec-unit-dimension(W) \| probe values: see detail | library.html#LengthBoundSpec, #AngleBoundSpec, #IntegerBoundSpec; units module | VERSION-SENSITIVE (typechecks of *BoundSpec). |
| `36-bound-range-shape-integer.fs` | M | Bound-spec value problems: min<=default<=max violated, non-unit key, short triple, non-integer IntegerBoundSpec default; control: RealBoundSpec with 2.5. | Static markers [A]-[F]. Insert ZZ36a (range), ZZ36b (string key), ZZ36c (integer), ZZ36d (consts feature, prints B/D/F). Notices; then Monitor and record typecheck warnings. | [A] bound-spec-shape(E), bound-spec-range(E); [B] bound-spec-range(I); [C] bound-spec-shape(E), bound-spec-shape(E); [D] bound-spec-shape(I); [E] bound-spec-integer(E); L9 precondition-analysis-failed(E); L20 precondition-analysis-failed(E) \| probe values: see detail | library.html#LengthBoundSpec / #IntegerBoundSpec / #RealBoundSpec | VERSION-SENSITIVE (typechecks of *BoundSpec). |
| `37-bound-wrong-spec-for-predicate.fs` | M | Bound spec of the wrong kind for the predicate (angle spec in isLength; length spec in isInteger) and `isAngle` with no bounds argument. | Static markers [A]-[C]. Insert ZZ37a-c: dialog/notices; Monitor for typecheck warnings. | [A] bound-spec-kind(E); [B] bound-spec-kind(E); [C] quantity-missing-bounds(E); L31 precondition-analysis-failed(E) \| probe values: see detail | library.html (isLength / isInteger / isAngle signatures); uispec.html (Quantities: bounds) | VERSION-SENSITIVE (predicate overloads). |
| `38-feature-annotation-typos.fs` | R | Feature/parameter annotation mistakes: unknown feature key, missing callback function, string for MaxNumberOfPicks, string Filter, misspelt parameter key; plus a feature without Feature Type Name. | Static markers [A]-[F]; Part B: ZZ38 inserts? dialog? notices (esp. the missing 'Editing Logic Function'). | [A] feature-callback-not-found(E); [B] feature-callback-not-found(E); [C] max-picks-not-integer-literal(W); [D] query-filter-form(E), query-filter-form(E); [F] feature-missing-type-name(I); L10 precondition-analysis-failed(E) \| probe values: see detail | uispec.html (Feature annotations; Queries; Feature parameters); annotations.html | Documented keys may have changed. |
| `39-feature-parameter-forms.fs` | R | Parameter-spec problems: wrong Default type, enum not exported, same parameter twice, condition on a later parameter, default type vs kind, undeclared definition.x in body, unknown key in defineFeature defaults. | Static markers [A]-[G]; Part B: console PROBE 39.x and notices. | [A] parameter-default-type(E); [B] enum-parameter-not-exported(E); [C] duplicate-parameter(W); [D] condition-references-unspecified-parameter(E); [E] parameter-default-type(W); [F] undeclared-definition-parameter(I); [G] undeclared-definition-parameter(I); L12 precondition-analysis-failed(E) \| probe values: see detail | uispec.html (Booleans, Strings, Enums; Conditional visibility; Arrays); library.html#defineFeature | none |
| `40-feature-shape.fs` | R | Feature function shape: non-exported feature, signature without `id`, feature with no precondition. | Static markers [A]-[C]. Part B: which of ZZ40a/b/c can be inserted; status and notices for each. | [A] feature-not-exported(E), unused-declaration(W); [B] feature-signature(E); [C] feature-missing-precondition(E) \| probe values: see detail | uispec.html (Defining a feature dialog); feature-types.html | none |
| `41-ui-annotation-values.fs` | S | Annotation value problems: non-string Name, malformed lookup table, a non-parameter statement in a precondition. | Markers [A]-[C]. | [A] annotation-value-type(I); [B] lookup-table-not-identifier(E); [C] precondition-no-matching-predicate(E); L9 precondition-analysis-failed(E) | uispec.html (Feature parameters; Lookup tables; Defining a feature dialog) | none |
| `42-names-and-types.fs` | R | Unknown type after `is`, undeclared namespace, unknown symbol through a std namespace, `@` builtin identifier. | Markers [A]-[D]; console PROBE 42.x. | [A] unknown-type(E); [B] unknown-namespace(E); [C] unknown-std-symbol(E); [D] builtin-without-call(E) \| probe values: see detail | type-tags.html; imports.html; tokens.html (@ identifiers) | VERSION-SENSITIVE only for [C] if a function of that name were ever added (no). |
| `43-pass-slot-tutorial.fs` | S | PASS: the official slot tutorial feature (verbatim) must show NO errors/warnings. | Record ANY marker (expected: none). | no diagnostics | tutorials/create-a-slot-feature.html | none |
| `44-pass-ui-parameters.fs` | S | PASS: combined doc snippets for every parameter kind, groups, arrays, conditional visibility, UIHint must show NO errors. | Record ANY marker (expected: none). | no diagnostics | uispec.html | VERSION-SENSITIVE (UIHint/bounds constants). |
| `45-pass-language-examples.fs` | S | PASS: combined language examples from variables/type-tags/top-level/exceptions/syntax pages must show NO errors. | Record ANY marker (expected: none). | no diagnostics | variables.html, type-tags.html, top-level.html, exceptions.html, syntax.html | none |

Mode: S = static markers only; R = static + commit + run features in the Part Studio and read notices; M = R + Monitor.

## Version gap: cases whose outcome could differ because of 2960 -> 3132

The linter's documentation index and std-library mirror are v2960; Onshape is at 3132. Pure language/syntax cases are version-independent. Flagged below: cases that depend on std-library signatures, definition-map fields, enum members, UIHint/bound-spec typechecks or documented key sets. If one of these disagrees with the linter, check the Onshape release notes / current FsDoc for that symbol before treating it as a linter bug.

* `01-switch-expression.fs`: Language feature; low risk of version difference.
* `04-predicate-var-assign-for.fs`: std 3132 library may differ from the v2960 mirror but this tests the language, not the library.
* `07-uihint-forms.fs`: UIHint enum members may have been added after 2960 (names used here exist in std for years).
* `10-optional-definition-fields.fs`: VERSION-SENSITIVE: std precondition of getAttributes/setAttribute may differ between 2960 and 3132.
* `11-undocumented-annotation-keys.fs`: Documented key set may have grown by 3132.
* `25-top-level-forms.fs`: VERSION-SENSITIVE for [B] only if a module named nosuchmodule were ever added (it won't).
* `31-call-arity-and-types.fs`: VERSION-SENSITIVE for [B]/[C]: std signatures of opExtrude/qEverything could have gained overloads by 3132.
* `33-enum-members.fs`: VERSION-SENSITIVE for [B] (EntityType members could change; none expected).
* `34-bound-unitless-length.fs`: VERSION-SENSITIVE: LengthBoundSpec's typecheck/canBeLengthBoundSpec could have been tightened/loosened after 2960.
* `35-bound-wrong-dimension.fs`: VERSION-SENSITIVE (typechecks of *BoundSpec).
* `36-bound-range-shape-integer.fs`: VERSION-SENSITIVE (typechecks of *BoundSpec).
* `37-bound-wrong-spec-for-predicate.fs`: VERSION-SENSITIVE (predicate overloads).
* `38-feature-annotation-typos.fs`: Documented keys may have changed.
* `42-names-and-types.fs`: VERSION-SENSITIVE only for [C] if a function of that name were ever added (no).
* `44-pass-ui-parameters.fs`: VERSION-SENSITIVE (UIHint/bounds constants).

## Case details

### 01  `01-switch-expression.fs`

* **Question:** D1: Is `switch (x) { K : v, ... }` accepted (expression and statement form) although tokens.html lists `switch` as reserved? What does it evaluate to?
* **Mode:** R    **Group:** D1    **Doc:** tokens.html (Reserved for future use); no switch form documented
* **Observe:** Static: marker on [A]/[B]? Part B: console lines for PROBE 01.x.
* **Part Studio features (Step 2):** `ZZ01 switch`

| tag | line (in ready file) | linter prediction (actual run) | note / what the docs or linter claim |
|---|---|---|---|
| [A] | 13 | no diagnostic | Onshape: accepted? (library uses it) ; linter: info switch-expression |
| [B] | 28 | no diagnostic | same, statement form |
| [C] | 23 | no diagnostic | no matching case: value / throw / undefined is UNVERIFIED |

| console line (`PROBE <label> => ...`) | expected / linter | alternative or note |
|---|---|---|
| `01.green` | 2 | THROWS if switch unsupported |
| `01.nomatch` | unknown (linter: n/a) | undefined or THROWS - just record |
| `01.stmt` | 'PROBE 01.stmt => took GREEN' then 'ran' |  |

### 02  `02-placeholder-import-version.fs`

* **Question:** D2a: Is the import version string `"✨"` (mirror placeholder) accepted/flagged by Onshape?
* **Mode:** S    **Group:** D2    **Doc:** top-level.html (Imports); `✨` undocumented
* **Observe:** Marker on [A]? Message text. (A normal valid import is already on line 2.)

| tag | line (in ready file) | linter prediction (actual run) | note / what the docs or linter claim |
|---|---|---|---|
| [A] | 9 | invalid-import-version(E) | linter: no diagnostic (its version-placeholder rule only looks at the header). Onshape: ? (expect import error / unresolved version) |

### 03  `03-placeholder-header.fs`

* **Question:** D2b: Is the header `FeatureScript ✨;` accepted by Onshape? HEADER VARIANT: replace the whole Feature Studio text with this file (line 1 is NOT the normal header).
* **Mode:** S    **Group:** D2    **Doc:** top-level.html / tutorials header form `FeatureScript <version>;`
* **Observe:** Marker on line 1 [A]? Message text; does the rest of the file get analyzed?
* **HEADER VARIANT:** replace the entire Feature Studio text with this file; line 1 is intentionally not the normal header.

| tag | line (in ready file) | linter prediction (actual run) | note / what the docs or linter claim |
|---|---|---|---|
| [A] | 1 | version-placeholder(E) | line 1 `FeatureScript ✨;`. linter: version-placeholder warning + non-ascii-outside-literal error expected |

### 04  `04-predicate-var-assign-for.fs`

* **Question:** D3: Does Onshape enforce 'no assignments / no var declarations / no C-style for in predicates'? (docs say forbidden; std library does it.)
* **Mode:** R    **Group:** D3    **Doc:** top-level.html (Predicates)
* **Observe:** Static markers on [A]-[D]; Part B console: whether calling each predicate works.
* **Part Studio features (Step 2):** `ZZ04 predicates`

| tag | line (in ready file) | linter prediction (actual run) | note / what the docs or linter claim |
|---|---|---|---|
| [A] | 11 | predicate-declaration(E) | linter: predicate-declaration warning |
| [B] | 17 | predicate-side-effect(E) | linter: predicate-side-effect warning |
| [C] | 23 | no diagnostic | linter: predicate-declaration/side-effect warnings |
| [D] | 31 | no diagnostic | linter: no diagnostic |

| console line (`PROBE <label> => ...`) | expected / linter | alternative or note |
|---|---|---|
| `04.var(5)` | true (interpreter) / THROWS if enforced |  |
| `04.assign(5)` | true / THROWS |  |
| `04.cfor(5)` | true / THROWS |  |
| `04.forin` | true |  |

### 05  `05-annotation-local-variable.fs`

* **Question:** D4: Can an annotation value use a predicate parameter / function local (docs: no access), or a top-level constant?
* **Mode:** R    **Group:** D4    **Doc:** annotations.html (annotation values do not have access to function local variables)
* **Observe:** Static markers on [A]/[B]; Part B: the label of the parameters shown in the feature dialog (what is their Name?), and any notices.
* **Part Studio features (Step 2):** `ZZ05 annotation locals`

| tag | line (in ready file) | linter prediction (actual run) | note / what the docs or linter claim |
|---|---|---|---|
| [A] | 13 | no diagnostic | linter: annotation-local-variable (info). Onshape: ? (analysis warning? dialog label?) |
| [B] | 22 | no diagnostic | linter: no diagnostic |

| console line (`PROBE <label> => ...`) | expected / linter | alternative or note |
|---|---|---|
| `05.dynLen / 05.topLen` | both print a default length e.g. '0.0254 meter'/'1 inch' | Part B also: dialog shows parameter named 'Dynamic label'? and 'Top-level constant name'? (record both labels; blank/missing is a finding) |

### 06  `06-precondition-condition-forms.fs`

* **Question:** D5: Which `if (...)` condition forms does precondition analysis accept: ==/!= on prior params, a function call, `!= undefined`?
* **Mode:** S    **Group:** D5    **Doc:** uispec.html (Conditional visibility)
* **Observe:** Markers on [A]-[C] (precondition analysis warnings).

| tag | line (in ready file) | linter prediction (actual run) | note / what the docs or linter claim |
|---|---|---|---|
| [A] | 21 | no diagnostic | linter: no diagnostic |
| [B] | 27 | precondition-no-matching-predicate(E) | linter: precondition-condition-form info |
| [C] | 33 | no diagnostic | linter: precondition-condition-form info (no unspecified-parameter warning) |

Linter diagnostics on untagged lines: L15 precondition-analysis-failed(E)

### 07  `07-uihint-forms.fs`

* **Question:** D6: Is `"UIHint"` accepted as a string / array of strings, or only `UIHint.X` / arrays of them?
* **Mode:** S    **Group:** D6    **Doc:** uispec.html (UIHints)
* **Observe:** Markers on [A]-[D].

| tag | line (in ready file) | linter prediction (actual run) | note / what the docs or linter claim |
|---|---|---|---|
| [A] | 13 | no diagnostic | linter: none |
| [B] | 16 | no diagnostic | linter: none (accepted, names a UIHint) |
| [C] | 19 | no diagnostic | linter: none |
| [D] | 22 | no diagnostic | linter: uihint-form warning |

Linter diagnostics on untagged lines: L10 precondition-analysis-failed(E); L23 uihint-form(E)

### 08  `08-feature-type-name.fs`

* **Question:** D7: Is a defineFeature constant without an annotation / without "Feature Type Name" / without export flagged, and does it appear as a feature?
* **Mode:** R    **Group:** D7    **Doc:** annotations.html / uispec.html (Feature annotations; Defining a feature dialog)
* **Observe:** Static markers [A]-[D]. Part B: in the Part Studio feature list (search 'ZZ08'), which of the named features are offered (ZZ08 control, ZZ08 notexported)?
* **Part Studio features (Step 2):** `ZZ08 control`; `ZZ08 notexported (may not exist)`

| tag | line (in ready file) | linter prediction (actual run) | note / what the docs or linter claim |
|---|---|---|---|
| [A] | 9 | unused-declaration(W) | linter: feature-missing-type-name info |
| [B] | 16 | feature-missing-type-name(I) | linter: feature-missing-type-name warning |
| [C] | 30 | no diagnostic | linter: none |
| [D] | 23 | feature-not-exported(E), unused-declaration(W) | linter: feature-not-exported warning (unverified) |

| console line (`PROBE <label> => ...`) | expected / linter | alternative or note |
|---|---|---|
| `08 control` | 'PROBE 08 control' printed when ZZ08 control inserted | ZZ08 notexported probably not offered at all |

### 09  `09-local-shadows-outer.fs`

* **Question:** D8: Does a local `const f = f();` see the outer `f` in its own initializer? Nested-scope redeclaration? Self-reference with no outer binding?
* **Mode:** R    **Group:** D8    **Doc:** variables.html (Statement blocks) - scope start not specified
* **Observe:** Static markers [A]-[C]; console PROBE 09.x.
* **Part Studio features (Step 2):** `ZZ09 shadowing`

| tag | line (in ready file) | linter prediction (actual run) | note / what the docs or linter claim |
|---|---|---|---|
| [A] | 13 | no diagnostic | linter: none |
| [B] | 21 | no diagnostic | linter: none (outer binding exists) |
| [C] | 28 | use-before-declaration(W) | linter: use-before-declaration warning |

| console line (`PROBE <label> => ...`) | expected / linter | alternative or note |
|---|---|---|
| `09.viaShadow` | 7 | THROWS if the local is already in scope in its initializer |
| `09.nestedShadow` | 2 | THROWS |
| `09.selfRef` | THROWS |  |

### 10  `10-optional-definition-fields.fs`

* **Question:** D9: Are definition-map fields that library.html does not mark 'Optional' really optional (std calls omit them)? Negative control: a truly required field missing.
* **Mode:** R    **Group:** D9    **Doc:** library.html (getAttributes / setAttribute definition fields)
* **Observe:** Console PROBE 10.x (no throw vs THROWS and the message).
* **Part Studio features (Step 2):** `ZZ10 optional fields`

Linter diagnostics on untagged lines: L31 missing-definition-field(W); L33 missing-definition-field(I); L33 missing-definition-field(I)

| console line (`PROBE <label> => ...`) | expected / linter | alternative or note |
|---|---|---|
| `10.getAttributes.noName` | no throw (value is an empty array, printed '[]' or similar) | THROWS if 'name' is required |
| `10.getAttributes.noEntities` | THROWS (precondition on entities) |  |
| `10.setAttribute.noName` | 'ran' | THROWS if name required |
| `10.setAttribute.noNameNoAttr` | THROWS (precondition: name or attribute) |  |

### 11  `11-undocumented-annotation-keys.fs`

* **Question:** D11: Does Onshape flag annotation keys that uispec.html does not list (std uses some)? Control: a clearly bogus key.
* **Mode:** R    **Group:** D11    **Doc:** uispec.html (Feature annotations; per-parameter annotation keys)
* **Observe:** Markers on [A]-[F]; Part B: does the feature insert, and does the dialog show 6 parameters?
* **Part Studio features (Step 2):** `ZZ11 undocumented keys`

| tag | line (in ready file) | linter prediction (actual run) | note / what the docs or linter claim |
|---|---|---|---|
| [A] | 13 | no diagnostic | linter: unknown-parameter-annotation-key info |
| [B] | 16 | no diagnostic | linter: info |
| [C] | 19 | array-parameter-annotation(E) | linter: info |
| [D] | 9 | no diagnostic | linter: unknown-feature-annotation-key info |
| [E] | 27 | no diagnostic | linter: info (control: if Onshape flags E but not A-C, std keys are 'known') |
| [F] | 9 | no diagnostic | linter: info |

Linter diagnostics on untagged lines: L10 precondition-analysis-failed(E); L20 array-parameter-annotation(E); L21 array-parameter-loop(E)

| console line (`PROBE <label> => ...`) | expected / linter | alternative or note |
|---|---|---|
| `11 len` | default length printed |  |

### 12  `12-typecheck-monitor.fs`

* **Question:** D12: Is a custom type's `typecheck` run when a value is tagged `as T`? (docs: not executed; Onshape debugging page: only in Monitor mode, as a warning).
* **Mode:** M    **Group:** D12    **Doc:** top-level.html (Type declarations); debugging-in-feature-studios.html (Type checking)
* **Observe:** Run the feature twice: (1) plain Part Studio, (2) after clicking 'Monitor' on the Part Studio from the Feature Studio toolbar. Record console and any typecheck warning.
* **Part Studio features (Step 2):** `ZZ12 typecheck`

| tag | line (in ready file) | linter prediction (actual run) | note / what the docs or linter claim |
|---|---|---|---|
| [A] | 40 | no diagnostic | linter: no diagnostic here (typecheck-failed currently fires only for std typechecks it can evaluate). Doc claim: unmonitored no message; monitored a warning in notices |
| [B] | 43 | no diagnostic | no warning |

| console line (`PROBE <label> => ...`) | expected / linter | alternative or note |
|---|---|---|
| `12.tagged` | console line printed in BOTH runs (flow of execution does not change) |  |
| `12.is` | false? (explicit `is` may run the typecheck) - record |  |
| `12.good.is` | true |  |

### 13  `13-precedence-arith-concat.fs`

* **Question:** Operator precedence/associativity: + - * / % ^ ~ == < (docs publish no table).
* **Mode:** R    **Group:** PREC    **Doc:** syntax.html (Expression types: binary operators) - no precedence table; type-tags.html examples
* **Observe:** Console lines 'PROBE P13.xx => value'. Record all verbatim. P13.00 must be 2 or the harness itself is broken (then also report the compile/runtime error).
* **Part Studio features (Step 2):** `ZZ13 precedence arith`

| console label | expression | linter interpreter value | expected if linter's precedence/semantics are right | alternative interpretation (what Onshape would show instead) |
|---|---|---|---|---|
| `PROBE P13.00` | `1 + 1` | 2 | 2 | (harness sanity: must be 2) |
| `PROBE P13.01` | `2 + 3 * 4` | 14 | 14 | 20 (+ tighter than *) |
| `PROBE P13.02` | `2 * 3 ^ 2` | 18 | 18 | 36 (* tighter than ^) |
| `PROBE P13.03` | `2 ^ 3 * 2` | 16 | 16 | 64 |
| `PROBE P13.04` | `2 ^ 3 ^ 2` | 512 | 512 (right assoc) | 64 (left assoc) |
| `PROBE P13.05` | `10 - 4 - 3` | 3 | 3 | 9 |
| `PROBE P13.06` | `100 / 10 / 5` | 2 | 2 | 50 |
| `PROBE P13.07` | `7 % 4 * 2` | 6 | 6 | 7 |
| `PROBE P13.08` | `2 * 3 % 4` | 2 | 2 | 6 |
| `PROBE P13.09` | `"a" ~ 1 + 2` | a3 | a3 | THROWS (~ tighter than +) |
| `PROBE P13.10` | `1 + 2 ~ "a"` | 3a | 3a | THROWS |
| `PROBE P13.11` | `"x" ~ 2 * 3` | x6 | x6 | THROWS |
| `PROBE P13.12` | `"a" ~ "b" == "ab"` | afalse | true | afalse (== tighter than ~) |
| `PROBE P13.13` | `1 + 2 < 4` | true | true | THROWS (< tighter than +) |
| `PROBE P13.14` | `1 < 2 == true` | true | true | THROWS (== tighter than <) |
| `PROBE P13.15` | `true == 1 < 2` | true | true | THROWS |
| `PROBE P13.16` | `2 * meter ~ ""` | ValueWithUnits { "value" : 2 , "unit" : UnitSpec { "meter" : 1 } } | 2 meter (doc example, type-tags.html) | THROWS (~ tighter than *) |

### 14  `14-precedence-logic-is-as.fs`

* **Question:** Operator precedence: && || ! ?: ?? and `is` vs arithmetic/unary.
* **Mode:** R    **Group:** PREC    **Doc:** syntax.html; tokens.html (?? operator); type-tags.html (`E.A is E == true`)
* **Observe:** Console lines 'PROBE P14.xx => ...'. THROWS lines are meaningful (they select between interpretations); record the printed exception too.
* **Part Studio features (Step 2):** `ZZ14 precedence logic`

Linter diagnostics on untagged lines: L41 non-boolean-condition(W); L42 non-boolean-condition(W)

| console label | expression | linter interpreter value | expected if linter's precedence/semantics are right | alternative interpretation (what Onshape would show instead) |
|---|---|---|---|---|
| `PROBE P14.01` | `false && false \|\| true` | true | true | false (\|\| tighter than &&) |
| `PROBE P14.02` | `true \|\| false && false` | true | true | false |
| `PROBE P14.03` | `!false && false` | false | false | true (! looser than &&) |
| `PROBE P14.04` | `5 is number == true` | true | true (doc example form) | THROWS |
| `PROBE P14.05` | `2 * 3 is number` | true | THROWS (is tighter than *: 2 * (3 is number)) | true ((2*3) is number) |
| `PROBE P14.06` | `1 + 2 is number` | true | THROWS | true |
| `PROBE P14.07` | `-2 is number` | true | true ((-2) is number) | THROWS (-(2 is number)) |
| `PROBE P14.08` | `!true is boolean` | true | true ((!true) is boolean) | false (!(true is boolean)) |
| `PROBE P14.09` | `1 ?? 2 + 3` | 1 | 1 (?? looser than +) | 4 |
| `PROBE P14.10` | `1 ?? 2 == 1` | 1 | 1 (?? looser than ==) | true |
| `PROBE P14.11` | `1 ?? 2 \|\| true` | 1 | THROWS (?? same level as \|\|, left assoc: (1??2)\|\|true) | 1 if ?? is looser than \|\|; THROWS if same/tighter |
| `PROBE P14.12` | `false \|\| undefined ?? true` | error: type error: expected a boolean, got undefined | THROWS ((false\|\|undefined) first) | true if ?? is tighter than \|\| |
| `PROBE P14.13` | `true ? 1 : 2 + 3` | 1 | 1 | 4 |
| `PROBE P14.14` | `true ? 1 : true ? 2 : 3` | 1 | 1 (right assoc) | THROWS (left assoc: (true?1:true)?2:3) |
| `PROBE P14.15` | `true \|\| false ? 1 : 2` | 1 | 1 | true |

### 15  `15-precedence-unary-minus-pow.fs`

* **Question:** Unary minus vs `^` (`-2 ^ 2`), unary minus vs `%`, unary minus vs postfix `->`.
* **Mode:** R    **Group:** PREC    **Doc:** syntax.html (Unary operators; binary operators)
* **Observe:** Console lines 'PROBE P15.xx => ...'.
* **Part Studio features (Step 2):** `ZZ15 precedence unary`

| console label | expression | linter interpreter value | expected if linter's precedence/semantics are right | alternative interpretation (what Onshape would show instead) |
|---|---|---|---|---|
| `PROBE P15.01` | `-2 ^ 2` | 4 | 4 (unary minus binds tighter than ^) | -4 (math convention) |
| `PROBE P15.02` | `-(2 ^ 2)` | -4 | -4 (control) |  |
| `PROBE P15.03` | `(-2) ^ 2` | 4 | 4 (control) |  |
| `PROBE P15.04` | `-4 ^ 0.5` | error: runtime error: Invalid number (NaN) | NaN / THROWS (invalid numeric op) if unary tighter | -2 if ^ tighter |
| `PROBE P15.05` | `2 ^ -1` | 0.5 | 0.5 | THROWS (parse error would be a compile error instead) |
| `PROBE P15.06` | `2 - -2` | 4 | 4 |  |
| `PROBE P15.07` | `-3 % 2` | 1 | 1 (docs: sign of % result is sign of 2nd operand) | -1 (if % binds tighter than unary minus) |
| `PROBE P15.08` | `-[1, 2, 3]->size()` | -3 | -3 (-> postfix binds tighter) | THROWS |

### 16  `16-escapes-documented.fs`

* **Question:** Control: the documented string escapes (\b \t \n \f \r \uXXXX and the enclosing quote) are accepted and give the expected lengths.
* **Mode:** R    **Group:** ESC    **Doc:** tokens.html (string constants)
* **Observe:** Static: any marker? Console 'PROBE 16.x'.
* **Part Studio features (Step 2):** `ZZ16 escapes documented`

| console label | expression | linter interpreter value | expected if linter's precedence/semantics are right | alternative interpretation (what Onshape would show instead) |
|---|---|---|---|---|
| `PROBE 17.tab` | `length("a\tb")` | 3 | 3 |  |
| `PROBE 17.newline` | `length("a\nb")` | 3 | 3 |  |
| `PROBE 17.bfr` | `length("\b\f\r")` | 3 | 3 |  |
| `PROBE 17.u0041` | `"\u0041"` | A | A |  |
| `PROBE 17.dq` | `length("say \"hi\"")` | 8 | 8 |  |
| `PROBE 17.sq` | `'it\'s'` | it's | it's |  |

### 17  `17-escape-backslash.fs`

* **Question:** Is the escape `\\` (two backslashes) accepted, and does it produce ONE backslash? (docs do not list it)
* **Mode:** R    **Group:** ESC    **Doc:** tokens.html (only b t n f r, \u, enclosing quote are listed)
* **Observe:** Marker on [A]? Console 'PROBE 17.x'.
* **Part Studio features (Step 2):** `ZZ17 backslash escape`

| tag | line (in ready file) | linter prediction (actual run) | note / what the docs or linter claim |
|---|---|---|---|
| [A] | 31 | no diagnostic | linter: accepted silently (unverified) |

| console label | expression | linter interpreter value | expected if linter's precedence/semantics are right | alternative interpretation (what Onshape would show instead) |
|---|---|---|---|---|
| `PROBE 18.len` | `length("a\\b")` | 3 | 3 if `\\` is an escape for one backslash | 4 would mean two backslashes kept; compile error means unsupported |
| `PROBE 18.value` | `"a\\b"` | a\b | a\b (single backslash) |  |

### 18  `18-escapes-undocumented.fs`

* **Question:** What happens with escapes outside the documented set: `\q`, `\0`, `\/`, the other quote kind?
* **Mode:** R    **Group:** ESC    **Doc:** tokens.html (string constants)
* **Observe:** Markers on [A]-[E] (note text). If the Feature Studio will not commit, report 'blocked' and skip Part B. Console 'PROBE 18.x' gives the string length (2 means backslash kept; 1 means escape resolved).
* **Part Studio features (Step 2):** `ZZ18 escapes undocumented`

| tag | line (in ready file) | linter prediction (actual run) | note / what the docs or linter claim |
|---|---|---|---|
| [A] | 31 | undocumented-escape(E) | linter: undocumented-escape warning |
| [B] | 32 | undocumented-escape(E) | linter: warning |
| [C] | 33 | undocumented-escape(E) | linter: warning |
| [D] | 34 | no diagnostic | linter: warning |
| [E] | 35 | no diagnostic | linter: warning |

| console line (`PROBE <label> => ...`) | expected / linter | alternative or note |
|---|---|---|
| `18.q` | linter interpreter: not computed | record the length (2 = backslash kept, 1 = escape resolved) |
| `18.zero` |  | record length |
| `18.slash` |  | record length |
| `18.sq-in-dq` |  | record length |
| `18.dq-in-sq` |  | record length |

### 19  `19-bare-throw-caught.fs`

* **Question:** What value does a bare `throw;` raise (what does `catch (e)` receive)? What does a bare `throw;` inside a catch block rethrow?
* **Mode:** R    **Group:** THROW    **Doc:** exceptions.html (throw; listed as valid)
* **Observe:** Console lines PROBE 19.x. Static marker on [A]?
* **Part Studio features (Step 2):** `ZZ19 bare throw caught`

| tag | line (in ready file) | linter prediction (actual run) | note / what the docs or linter claim |
|---|---|---|---|
| [A] | 17 | throw-without-value(E) | linter: none (grammar: valid). Linter interpreter throws undefined |
| [B] | 36 | throw-without-value(E) | linter: none. Value unknown (undefined vs the active exception) |

Linter diagnostics on untagged lines: L35 unused-variable(I)

| console line (`PROBE <label> => ...`) | expected / linter | alternative or note |
|---|---|---|
| `19.bare.isUndefined` | true (linter interpreter) | false |
| `19.bare.text` | '<undefined or...>' / blank | record |
| `19.string` | msg |  |
| `19.rethrow.isUndefined` | true (linter interpreter) | false => rethrows 'inner' |
| `19.rethrow.text` |  | 'inner' if it rethrows the active exception |

### 20  `20-bare-throw-uncaught.fs`

* **Question:** What does Onshape show when a feature body executes a bare `throw;` uncaught (feature status, notice text)? Compared with `throw "custom message";`.
* **Mode:** R    **Group:** THROW    **Doc:** exceptions.html
* **Observe:** Insert BOTH features. For each: feature status (red/orange/ok), notice text verbatim.
* **Part Studio features (Step 2):** `ZZ20a bare throw`; `ZZ20b string throw`

| tag | line (in ready file) | linter prediction (actual run) | note / what the docs or linter claim |
|---|---|---|---|
| [A] | 14 | throw-without-value(E) | linter: none |
| [B] | 23 | no diagnostic | linter: none |

| console line (`PROBE <label> => ...`) | expected / linter | alternative or note |
|---|---|---|
| `c20a notice` | unknown | record exact text / empty |
| `c20b notice` | custom message |  |

### 21  `21-lexical-errors.fs`

* **Question:** Lexical rules: reserved-for-future-use words (assert case default do switch), keywords `inf`/`typeconvert` as names, `case` as member name, non-ASCII in an identifier, `++`/`--`.
* **Mode:** S    **Group:** LEX    **Doc:** tokens.html (Tokens and Keywords; Reserved for future use; only comments/strings may be non-ASCII; ++ -- not supported)
* **Observe:** Marker on each line [A]-[O] (parse error or not, message).

| tag | line (in ready file) | linter prediction (actual run) | note / what the docs or linter claim |
|---|---|---|---|
| [A] | 9 | reserved-word(E), reserved-word(E) | linter: reserved-word error |
| [B] | 10 | reserved-word(E), reserved-word(E) | linter: error |
| [C] | 11 | reserved-word(E), reserved-word(E) | linter: error |
| [D] | 12 | reserved-word(E), reserved-word(E) | linter: error |
| [E] | 13 | reserved-word(E), reserved-word(E) | linter: error |
| [F] | 14 | reserved-word(E) | linter: reserved-word WARNING (member) |
| [G] | 15 | syntax-error(E) | linter: syntax-error |
| [H] | 16 | syntax-error(E), syntax-error(E) | linter: syntax-error |
| [I] | 17 | reserved-word(E), reserved-word(E) | linter: none |
| [J] | 20 | non-ascii-outside-literal(E) | linter: non-ascii-outside-literal error |
| [K] | 19 | no diagnostic | none |
| [L] | 18 | no diagnostic | none |
| [M] | 21 | increment-operator(E) | linter: increment-operator error |
| [N] | 22 | increment-operator(E), syntax-error(E) | linter: increment-operator error |
| [O] | 23 | no diagnostic | none |

### 22  `22-misc-syntax-errors.fs`

* **Question:** Various documented-invalid statements: typed var without initializer, const without initializer, parenthesised assignment target, `new` of non-box, arrow with non-identifier callee, enum trailing comma / semicolon.
* **Mode:** S    **Group:** SYN    **Doc:** variables.html (type constraints); syntax.html; type-tags.html (Assignment and copying; Enumerations); variables.html (Box)
* **Observe:** Markers on [A]-[K].

| tag | line (in ready file) | linter prediction (actual run) | note / what the docs or linter claim |
|---|---|---|---|
| [A] | 9 | unused-declaration(W), typed-var-without-initializer(I) | linter: typed-var-without-initializer error |
| [B] | 10 | unused-declaration(W), const-without-initializer(I) | linter: const-without-initializer error |
| [C] | 11 | unused-declaration(W), parenthesized-assignment-target(E) | linter: parenthesized-assignment-target error |
| [D] | 12 | unused-declaration(W) | none |
| [E] | 13 | unused-declaration(W), new-non-box(E) | linter: new-non-box warning (unverified) + unknown-identifier |
| [F] | 14 | unused-declaration(W) | none |
| [G] | 15 | unused-declaration(W), pipe-callee-not-identifier(E) | linter: pipe-callee-not-identifier error |
| [H] | 16 | unused-declaration(W) | none |
| [I] | 17 | unused-declaration(W) | linter: enum-trailing-comma error |
| [J] | 18 | unused-declaration(W) | linter: enum-trailing-semicolon error |
| [K] | 19 | unused-declaration(W) | none |

### 23  `23-safe-index-spacing.fs`

* **Question:** Does `c?[0]:1` (no spaces) lex as a safe index and fail, while `c ? [0] : 1` is a ternary?
* **Mode:** R    **Group:** SYN    **Doc:** type-tags.html / variables.html (safe navigation ?[ ])
* **Observe:** Markers on [A]/[B]. Part B only if it commits: console PROBE 23.x.
* **Part Studio features (Step 2):** `ZZ23 safe index spacing`

| tag | line (in ready file) | linter prediction (actual run) | note / what the docs or linter claim |
|---|---|---|---|
| [A] | 25 | no diagnostic | linter: none |
| [B] | 26 | syntax-error(E) | linter: syntax-error (lexes ?[ as safe index) |

| console line (`PROBE <label> => ...`) | expected / linter | alternative or note |
|---|---|---|
| `23.spaced` | [0] printed as array |  |
| `23.nospace` | not reachable if compile error | [0] if Onshape lexes it as ternary |

### 24  `24-no-header.fs`

* **Question:** Is a Feature Studio without the `FeatureScript <n>;` header (and without any import) accepted? HEADER VARIANT: replace the entire text with this file.
* **Mode:** S    **Group:** HDR    **Doc:** tutorials/create-a-slot-feature.html (every example starts with the header)
* **Observe:** Any marker, esp. on line 1? Does the studio work after deleting the header?
* **HEADER VARIANT:** replace the entire Feature Studio text with this file; line 1 is intentionally not the normal header.

| tag | line (in ready file) | linter prediction (actual run) | note / what the docs or linter claim |
|---|---|---|---|
| [A] | 7 | missing-version-header(E) | linter: missing-version-header info (unverified) |

### 25  `25-top-level-forms.fs`

* **Question:** Top-level forms: import without version, nonexistent std module, empty version string, top-level `var`, top-level constant holding a `box`.
* **Mode:** S    **Group:** TOP    **Doc:** top-level.html (Imports); imports.html (`export import(... version : "")` shown)
* **Observe:** Markers on [A]-[F].

| tag | line (in ready file) | linter prediction (actual run) | note / what the docs or linter claim |
|---|---|---|---|
| [A] | 9 | import-form(E) | linter: import-form error |
| [B] | 10 | unknown-std-module(W) | linter: unknown-std-module warning |
| [C] | 11 | invalid-import-version(E) | linter: none |
| [D] | 12 | top-level-var(E), unused-declaration(W) | linter: top-level-var error |
| [E] | 13 | unused-declaration(W), top-level-box(I) | linter: top-level-box error |
| [F] | 14 | unused-declaration(W) | none |

### 26  `26-namespaced-import.fs`

* **Question:** Namespaced import `NS::import(...)` and `NS::symbol` use; `export import`.
* **Mode:** R    **Group:** TOP    **Doc:** imports.html (Any import can optionally be prefixed by a namespace)
* **Observe:** Markers on [A]/[B]; console PROBE 26.x.
* **Part Studio features (Step 2):** `ZZ26 namespaced import`

| tag | line (in ready file) | linter prediction (actual run) | note / what the docs or linter claim |
|---|---|---|---|
| [A] | 9 | no diagnostic | linter: none |
| [B] | 10 | no diagnostic | linter: none |

| console line (`PROBE <label> => ...`) | expected / linter | alternative or note |
|---|---|---|
| `26.NS::inch` | 1 inch |  |
| `26.NS::qNothing` | a Query map (any printed form) | THROWS => namespaced std symbol unsupported |

### 27  `27-duplicate-declarations.fs`

* **Question:** Duplicate top-level constant, duplicate enum member, two functions with identical signature, vs distinct overloads.
* **Mode:** R    **Group:** TOP    **Doc:** top-level.html (Overload resolution); duplicates not documented
* **Observe:** Markers on [A]-[D]; Part B console (only if it commits).
* **Part Studio features (Step 2):** `ZZ27 duplicates`

| tag | line (in ready file) | linter prediction (actual run) | note / what the docs or linter claim |
|---|---|---|---|
| [A] | 10 | duplicate-top-level(I) | linter: duplicate-top-level warning (unverified) |
| [B] | 11 | unused-declaration(W), duplicate-enum-member(E) | linter: duplicate-enum-member warning (unverified) |
| [C] | 13 | ambiguous-overload(I) | linter: ambiguous-overload warning |
| [D] | 15 | no diagnostic | none |

| console line (`PROBE <label> => ...`) | expected / linter | alternative or note |
|---|---|---|
| `27.dupConst` | unknown (1 or 2 or THROWS) |  |
| `27.same` | unknown |  |
| `27.over.num` | 1 |  |
| `27.over.str` | 2 |  |

### 28  `28-scope-redeclare-usebefore.fs`

* **Question:** Same-scope redeclaration (`var a` twice), use before declaration, assignment to const, unknown identifier, unused variable, unreachable statement: what does Onshape's analysis say and what happens at runtime?
* **Mode:** R    **Group:** SCOPE    **Doc:** variables.html (Variables and constants; Statement blocks); syntax.html
* **Observe:** Markers on [A]-[F] (severity colour + text); console PROBE 28.x.
* **Part Studio features (Step 2):** `ZZ28 scope`

| tag | line (in ready file) | linter prediction (actual run) | note / what the docs or linter claim |
|---|---|---|---|
| [A] | 9 | redeclared-variable(W) | linter: redeclared-variable warning (unverified) |
| [B] | 10 | use-before-declaration(W) | linter: use-before-declaration warning (unverified) |
| [C] | 11 | assign-to-constant(W) | linter: assign-to-constant error |
| [D] | 12 | unused-variable(I) | linter: unused-variable warning (convention) |
| [E] | 13 | unknown-identifier(W) | linter: unknown-identifier error |
| [F] | 14 | unreachable-code(I) | linter: unreachable-code warning (convention) |

| console line (`PROBE <label> => ...`) | expected / linter | alternative or note |
|---|---|---|
| `28.redeclare` | 2 | THROWS |
| `28.useBefore` | THROWS |  |
| `28.assignConst` | THROWS |  |
| `28.unused` | 0 |  |
| `28.unknownIdent` | THROWS |  |
| `28.unreachable` | 1 |  |

### 29  `29-operator-predicate-type-rules.fs`

* **Question:** Operator overload rules, and predicate/type rules (name clash with a predicate; typecheck naming a non-predicate; type without typecheck). Operators: needs a custom type; `<` must return boolean; arity; non-overloadable operator `==`. (If Onshape accepts [A] it may alter `+` in this studio; re-paste the next case.)
* **Mode:** S    **Group:** STRUCT    **Doc:** top-level.html (Operator Overloads)
* **Observe:** Markers on [A]-[I].

| tag | line (in ready file) | linter prediction (actual run) | note / what the docs or linter claim |
|---|---|---|---|
| [A] | 12 | operator-needs-custom-type(W) | linter: operator-needs-custom-type error |
| [B] | 17 | operator-lt-returns-boolean(W) | linter: operator-lt-returns-boolean error |
| [C] | 22 | operator-arity(W) | linter: operator-arity error |
| [D] | 27 | operator-not-overloadable(E) | linter: operator-not-overloadable error |
| [E] | 32 | no diagnostic | none |
| [F] | 37 | no diagnostic | none |
| [G] | 42 | predicate-function-name-clash(W) | linter: predicate-function-name-clash error |
| [H] | 45 | typecheck-not-predicate(W) | linter: typecheck-not-predicate error |
| [I] | 46 | type-without-typecheck(E) | linter: type-without-typecheck warning (unverified) |

### 30  `30-statement-rules.fs`

* **Question:** Statement rules: non-boolean `if`, no-effect expression statement, for-increment that is not call/assignment, unquoted map key equal to a variable, duplicate map keys, assignment used as a condition.
* **Mode:** R    **Group:** STMT    **Doc:** syntax.html (Statement types); type-tags.html (Maps); variables.html (Map)
* **Observe:** Markers on [A]-[F]; console PROBE 30.x.
* **Part Studio features (Step 2):** `ZZ30 statements`

| tag | line (in ready file) | linter prediction (actual run) | note / what the docs or linter claim |
|---|---|---|---|
| [A] | 9 | no diagnostic | linter: non-boolean-condition (only for literals; here no diagnostic) |
| [B] | 10 | expression-statement-no-effect(I) | linter: expression-statement-no-effect warning |
| [C] | 11 | for-increment-form(E) | linter: for-increment-form error |
| [D] | 12 | map-key-shadows-variable(E) | linter: map-key-shadows-variable warning |
| [E] | 13 | duplicate-map-key(W) | linter: duplicate-map-key warning (convention) |
| [F] | 14 | unused-variable(I), assignment-in-expression(E) | linter: assignment-in-expression warning (unverified) |

| console line (`PROBE <label> => ...`) | expected / linter | alternative or note |
|---|---|---|
| `30.ifNumber` | THROWS (no implicit boolean conversion, per docs) |  |
| `30.noEffect` | 1 |  |
| `30.forIncrement` | loop body |  |
| `30.mapKeyShadow` | a map; check whether the key is "one" or 1 (docs say it draws a complaint) |  |
| `30.dupKey` | 3 | 2 or THROWS |
| `30.assignCond` | assigned | THROWS |

### 31  `31-call-arity-and-types.fs`

* **Question:** Call with too few / too many args and a wrong argument type: does analysis flag it, and what does runtime say?
* **Mode:** R    **Group:** TYPES    **Doc:** top-level.html (Overload resolution); library.html (opExtrude, qEverything)
* **Observe:** Markers on [A]-[D] (analysis may be silent); console PROBE 31.x.
* **Part Studio features (Step 2):** `ZZ31 call arity`

| tag | line (in ready file) | linter prediction (actual run) | note / what the docs or linter claim |
|---|---|---|---|
| [A] | 34 | call-arity(W) | linter: call-arity error |
| [B] | 35 | call-arity(W) | linter: call-arity error |
| [C] | 36 | call-arity(W) | linter: call-arity error |
| [D] | 37 | call-argument-type(W) | linter: call-argument-type error |

| console line (`PROBE <label> => ...`) | expected / linter | alternative or note |
|---|---|---|
| `31.twoArgs(1)` | THROWS |  |
| `31.opExtrude(c,id)` | THROWS |  |
| `31.qEverything(4 args)` | THROWS |  |
| `31.typed(string)` | THROWS |  |
| `31.twoArgs(1,2)` | 3 |  |

### 32  `32-return-types.fs`

* **Question:** `returns T` enforcement: returning the wrong type, `return;` from a `returns map` function, falling off the end of a `returns boolean` function.
* **Mode:** R    **Group:** TYPES    **Doc:** top-level.html (Functions)
* **Observe:** Markers [A]-[F]; console PROBE 32.x.
* **Part Studio features (Step 2):** `ZZ32 return types`

| tag | line (in ready file) | linter prediction (actual run) | note / what the docs or linter claim |
|---|---|---|---|
| [A] | 9 | return-type-mismatch(W) | linter: return-type-mismatch warning |
| [B] | 10 | return-type-mismatch(W) | linter: warning |
| [C] | 11 | return-type-mismatch(W) | linter: warning |
| [D] | 12 | return-type-mismatch(W) | linter: warning |
| [E] | 13 | no diagnostic | linter: none |
| [F] | 14 | no diagnostic | none |

| console line (`PROBE <label> => ...`) | expected / linter | alternative or note |
|---|---|---|
| `32.r1` | THROWS |  |
| `32.r2` | THROWS |  |
| `32.r3` | THROWS (also prints 1 first) |  |
| `32.r4` | THROWS |  |
| `32.r5` | returns {} or THROWS |  |
| `32.r6` | 1 inch |  |

### 33  `33-enum-members.fs`

* **Question:** Unknown enum member of a user enum / std enum; string-to-enum conversion with an invalid string.
* **Mode:** R    **Group:** TYPES    **Doc:** top-level.html (Enumeration declarations); type-tags.html (Enumerations); library.html#EntityType
* **Observe:** Markers [A]-[C]; console PROBE 33.x.
* **Part Studio features (Step 2):** `ZZ33 enum members`

| tag | line (in ready file) | linter prediction (actual run) | note / what the docs or linter claim |
|---|---|---|---|
| [A] | 34 | unknown-enum-member(W) | linter: unknown-enum-member error |
| [B] | 35 | unknown-enum-member(W) | linter: unknown-enum-member error |
| [C] | 36 | invalid-enum-cast(W) | linter: invalid-enum-cast error |

| console line (`PROBE <label> => ...`) | expected / linter | alternative or note |
|---|---|---|
| `33.user.BLUE` | THROWS (or undefined) |  |
| `33.EntityType.SURFACE` | THROWS (or undefined) |  |
| `33.PURPLE as` | THROWS |  |
| `33.RED as` | RED |  |
| `33.RED` | RED |  |

### 34  `34-bound-unitless-length.fs`

* **Question:** HEADLINE: `isLength(x, { (unitless) : [0, 1, 10] } as LengthBoundSpec)`: static analysis? Dialog? Runtime default? Monitored typecheck?
* **Mode:** M    **Group:** BOUND    **Doc:** library.html#LengthBoundSpec (keys are length units); units module
* **Observe:** Static marker on [A] (precondition analysis). Part B: insert ZZ34a: does it insert, what is the length field default, any notice? Repeat ZZ34b (control, meter). Then Monitor the Part Studio and record typecheck warnings.
* **Part Studio features (Step 2):** `ZZ34a unitless length`; `ZZ34b meter length (control)`

| tag | line (in ready file) | linter prediction (actual run) | note / what the docs or linter claim |
|---|---|---|---|
| [A] | 13 | bound-spec-unit(E) | linter: bound-spec-unit error (+ typecheck-failed warning with std) |
| [B] | 24 | no diagnostic | none |

| console line (`PROBE <label> => ...`) | expected / linter | alternative or note |
|---|---|---|
| `34a depth` | prints a default (1?) or notice/error |  |
| `34b depth` | 1 meter |  |

### 35  `35-bound-wrong-dimension.fs`

* **Question:** Bound-spec unit of the wrong dimension: degrees for a LengthBoundSpec, metres for an AngleBoundSpec, metres for an IntegerBoundSpec. Control: degrees for an AngleBoundSpec.
* **Mode:** M    **Group:** BOUND    **Doc:** library.html#LengthBoundSpec, #AngleBoundSpec, #IntegerBoundSpec; units module
* **Observe:** Static markers [A]-[D]. Insert ZZ35a-d: dialog default / notices. Then Monitor and record typecheck warnings.
* **Part Studio features (Step 2):** `ZZ35a degree in length`; `ZZ35b meter in angle`; `ZZ35c meter in integer`; `ZZ35d degree in angle (control)`

| tag | line (in ready file) | linter prediction (actual run) | note / what the docs or linter claim |
|---|---|---|---|
| [A] | 13 | bound-spec-unit-dimension(W) | linter: bound-spec-unit error |
| [B] | 24 | bound-spec-unit-dimension(W) | linter: bound-spec-unit error |
| [C] | 35 | bound-spec-unit-dimension(W) | linter: bound-spec-unit error |
| [D] | 46 | no diagnostic | none |

| console line (`PROBE <label> => ...`) | expected / linter | alternative or note |
|---|---|---|
| `35a-d value` | see notices; 44d prints 45 degree (or its radian equivalent) |  |

### 36  `36-bound-range-shape-integer.fs`

* **Question:** Bound-spec value problems: min<=default<=max violated, non-unit key, short triple, non-integer IntegerBoundSpec default; control: RealBoundSpec with 2.5.
* **Mode:** M    **Group:** BOUND    **Doc:** library.html#LengthBoundSpec / #IntegerBoundSpec / #RealBoundSpec
* **Observe:** Static markers [A]-[F]. Insert ZZ36a (range), ZZ36b (string key), ZZ36c (integer), ZZ36d (consts feature, prints B/D/F). Notices; then Monitor and record typecheck warnings.
* **Part Studio features (Step 2):** `ZZ36a out of range`; `ZZ36b string key`; `ZZ36c integer 2.5`; `ZZ36d consts`

| tag | line (in ready file) | linter prediction (actual run) | note / what the docs or linter claim |
|---|---|---|---|
| [A] | 13 | bound-spec-shape(E), bound-spec-range(E) | linter: bound-spec-range error |
| [B] | 41 | bound-spec-range(I) | linter: bound-spec-range error |
| [C] | 24 | bound-spec-shape(E), bound-spec-shape(E) | linter: bound-spec-shape error |
| [D] | 42 | bound-spec-shape(I) | linter: bound-spec-shape error |
| [E] | 35 | bound-spec-integer(E) | linter: bound-spec-integer error |
| [F] | 43 | no diagnostic | none |

Linter diagnostics on untagged lines: L9 precondition-analysis-failed(E); L20 precondition-analysis-failed(E)

| console line (`PROBE <label> => ...`) | expected / linter | alternative or note |
|---|---|---|
| `36a value` | notice / default |  |
| `36b value` | notice / default |  |
| `36c value` | notice / default |  |
| `36d B` | printed map |  |
| `36d D` | printed map |  |
| `36d F` | printed map |  |

### 37  `37-bound-wrong-spec-for-predicate.fs`

* **Question:** Bound spec of the wrong kind for the predicate (angle spec in isLength; length spec in isInteger) and `isAngle` with no bounds argument.
* **Mode:** M    **Group:** BOUND    **Doc:** library.html (isLength / isInteger / isAngle signatures); uispec.html (Quantities: bounds)
* **Observe:** Static markers [A]-[C]. Insert ZZ37a-c: dialog/notices; Monitor for typecheck warnings.
* **Part Studio features (Step 2):** `ZZ37a angle spec in isLength`; `ZZ37b length spec in isInteger`; `ZZ37c isAngle no bounds`

| tag | line (in ready file) | linter prediction (actual run) | note / what the docs or linter claim |
|---|---|---|---|
| [A] | 13 | bound-spec-kind(E) | linter: call-argument-type error |
| [B] | 24 | bound-spec-kind(E) | linter: call-argument-type error |
| [C] | 35 | quantity-missing-bounds(E) | linter: quantity-missing-bounds error |

Linter diagnostics on untagged lines: L31 precondition-analysis-failed(E)

| console line (`PROBE <label> => ...`) | expected / linter | alternative or note |
|---|---|---|
| `37a-c value` | notices |  |

### 38  `38-feature-annotation-typos.fs`

* **Question:** Feature/parameter annotation mistakes: unknown feature key, missing callback function, string for MaxNumberOfPicks, string Filter, misspelt parameter key; plus a feature without Feature Type Name.
* **Mode:** R    **Group:** UI    **Doc:** uispec.html (Feature annotations; Queries; Feature parameters); annotations.html
* **Observe:** Static markers [A]-[F]; Part B: ZZ38 inserts? dialog? notices (esp. the missing 'Editing Logic Function').
* **Part Studio features (Step 2):** `ZZ38 typos`

| tag | line (in ready file) | linter prediction (actual run) | note / what the docs or linter claim |
|---|---|---|---|
| [A] | 9 | feature-callback-not-found(E) | linter: unknown-feature-annotation-key info |
| [B] | 9 | feature-callback-not-found(E) | linter: feature-callback-not-found warning |
| [C] | 13 | max-picks-not-integer-literal(W) | linter: max-picks-not-integer-literal error |
| [D] | 15 | query-filter-form(E), query-filter-form(E) | linter: query-filter-form warning |
| [E] | 17 | no diagnostic | linter: unknown-parameter-annotation-key info |
| [F] | 25 | feature-missing-type-name(I) | linter: feature-missing-type-name warning |

Linter diagnostics on untagged lines: L10 precondition-analysis-failed(E)

| console line (`PROBE <label> => ...`) | expected / linter | alternative or note |
|---|---|---|
| `38 flag` | prints default (false) or notice/error |  |

### 39  `39-feature-parameter-forms.fs`

* **Question:** Parameter-spec problems: wrong Default type, enum not exported, same parameter twice, condition on a later parameter, default type vs kind, undeclared definition.x in body, unknown key in defineFeature defaults.
* **Mode:** R    **Group:** UI    **Doc:** uispec.html (Booleans, Strings, Enums; Conditional visibility; Arrays); library.html#defineFeature
* **Observe:** Static markers [A]-[G]; Part B: console PROBE 39.x and notices.
* **Part Studio features (Step 2):** `ZZ39 parameter forms`

| tag | line (in ready file) | linter prediction (actual run) | note / what the docs or linter claim |
|---|---|---|---|
| [A] | 15 | parameter-default-type(E) | linter: parameter-default-type warning |
| [B] | 18 | enum-parameter-not-exported(E) | linter: enum-parameter-not-exported error |
| [C] | 20 | duplicate-parameter(W) | linter: duplicate-parameter error |
| [D] | 21 | condition-references-unspecified-parameter(E) | linter: condition-references-unspecified-parameter warning |
| [E] | 23 | parameter-default-type(W) | linter: parameter-default-type warning |
| [F] | 31 | undeclared-definition-parameter(I) | linter: undeclared-definition-parameter warning |
| [G] | 33 | undeclared-definition-parameter(I) | linter: undeclared-definition-parameter warning |

Linter diagnostics on untagged lines: L12 precondition-analysis-failed(E)

| console line (`PROBE <label> => ...`) | expected / linter | alternative or note |
|---|---|---|
| `39.flag` | false or error |  |
| `39.missing` | <undefined> |  |

### 40  `40-feature-shape.fs`

* **Question:** Feature function shape: non-exported feature, signature without `id`, feature with no precondition.
* **Mode:** R    **Group:** UI    **Doc:** uispec.html (Defining a feature dialog); feature-types.html
* **Observe:** Static markers [A]-[C]. Part B: which of ZZ40a/b/c can be inserted; status and notices for each.
* **Part Studio features (Step 2):** `ZZ40a not exported (may not exist)`; `ZZ40b no id`; `ZZ40c no precondition`

| tag | line (in ready file) | linter prediction (actual run) | note / what the docs or linter claim |
|---|---|---|---|
| [A] | 10 | feature-not-exported(E), unused-declaration(W) | linter: feature-not-exported warning (unverified) |
| [B] | 15 | feature-signature(E) | linter: feature-signature warning |
| [C] | 20 | feature-missing-precondition(E) | linter: feature-missing-precondition warning |

| console line (`PROBE <label> => ...`) | expected / linter | alternative or note |
|---|---|---|
| `40b ran` |  | error expected at insert |
| `40c ran` | printed if allowed |  |

### 41  `41-ui-annotation-values.fs`

* **Question:** Annotation value problems: non-string Name, malformed lookup table, a non-parameter statement in a precondition.
* **Mode:** S    **Group:** UI    **Doc:** uispec.html (Feature parameters; Lookup tables; Defining a feature dialog)
* **Observe:** Markers [A]-[C].

| tag | line (in ready file) | linter prediction (actual run) | note / what the docs or linter claim |
|---|---|---|---|
| [A] | 12 | annotation-value-type(I) | linter: annotation-value-type warning |
| [B] | 14 | lookup-table-not-identifier(E) | linter: lookup-table-form warning (x2) |
| [C] | 16 | precondition-no-matching-predicate(E) | linter: precondition-unrecognized-statement info |

Linter diagnostics on untagged lines: L9 precondition-analysis-failed(E)

### 42  `42-names-and-types.fs`

* **Question:** Unknown type after `is`, undeclared namespace, unknown symbol through a std namespace, `@` builtin identifier.
* **Mode:** R    **Group:** SCOPE    **Doc:** type-tags.html; imports.html; tokens.html (@ identifiers)
* **Observe:** Markers [A]-[D]; console PROBE 42.x.
* **Part Studio features (Step 2):** `ZZ42 names and types`

| tag | line (in ready file) | linter prediction (actual run) | note / what the docs or linter claim |
|---|---|---|---|
| [A] | 11 | unknown-type(E) | linter: unknown-type error |
| [B] | 12 | unknown-namespace(E) | linter: unknown-namespace error |
| [C] | 13 | unknown-std-symbol(E) | linter: unknown-std-symbol error |
| [D] | 14 | builtin-without-call(E) | linter: builtin-identifier warning |

| console line (`PROBE <label> => ...`) | expected / linter | alternative or note |
|---|---|---|
| `42.*` | all THROWS |  |

### 43  `43-pass-slot-tutorial.fs`

* **Question:** PASS: the official slot tutorial feature (verbatim) must show NO errors/warnings.
* **Mode:** S    **Group:** PASS    **Doc:** tutorials/create-a-slot-feature.html
* **Observe:** Record ANY marker (expected: none).

### 44  `44-pass-ui-parameters.fs`

* **Question:** PASS: combined doc snippets for every parameter kind, groups, arrays, conditional visibility, UIHint must show NO errors.
* **Mode:** S    **Group:** PASS    **Doc:** uispec.html
* **Observe:** Record ANY marker (expected: none).

### 45  `45-pass-language-examples.fs`

* **Question:** PASS: combined language examples from variables/type-tags/top-level/exceptions/syntax pages must show NO errors.
* **Mode:** S    **Group:** PASS    **Doc:** variables.html, type-tags.html, top-level.html, exceptions.html, syntax.html
* **Observe:** Record ANY marker (expected: none).

## Items NOT turned into a case

* **D10** (std `holeDefinition.faceNames` documented as `string` but an array is passed; `opMoveCurveBoundary` `trimTo` vs `trimToPoints`): both need real model geometry (hole / curve-on-face operations) and the question is about the accuracy of the library docs, not about linter-vs-compiler agreement. Not testable cheaply in a scratch Feature Studio.
* **Std operation definition-map rules** (`unknown-definition-field`, `definition-field-type`, `missing-conditional-definition-field`, e.g. `opExtrude` `endDepht` / missing `endDepth`, `opFillet` `radius : "wide"`): the Onshape docs only describe analysis of syntax, names and feature preconditions (not op definition maps), and at runtime the op fails first for unrelated reasons on an empty Part Studio (`qNothing()`), so a failure cannot be attributed to the field under test. Only the cheap, geometry-free optional-field probes (D9: `getAttributes` / `setAttribute`) were included (case 10). The linter's index of 1,511 std symbols cannot be spot-checked exhaustively; it is v2960 vs live 3132.
* **Assignment-operator precedence and compound assignment** (`=`, `+=`, `||=`, `??=`, right associativity) and the `.`/`[]`/`()`/`->` tightest-binding level: not probed (low value; the unary-minus/`->` and `?:` probes cover the unverified rows). `x as A as B` chains and `is`/`as` associativity also not probed.
* **Namespaced import of another Feature Studio / Part Studio tab** (`MyThing::import(path : "<tab id>", ...)`, the `pass/namespaced_import.fs` fixture): closed by checks 46c and 46e (2026-12-08), which used a scratch tab of the verification document; only the namespaced *std* import form was tested before (case 26).
* **Pass fixtures not included:** `fake_extrude`, `fillet_everything`, `soda_lookup_table`, `outer_binding_and_hints` (similar coverage to the three included; `soda_lookup_table` would add a valid lookup table form and can be added on request).
* **Valid lookup-table form and feature-dialog behaviours** (conditional visibility actually toggling, defaults displayed, UIHint effect): need UI interaction beyond reading markers/notices, so only static markers plus dialog defaults/labels where cheap are requested.
* **`switch` unmatched value, bare `throw;` value, `~` of undefined** are included as probes but their "expected" values are only the linter interpreter's guess (marked as unknown where the linter has no value).
* **Convention-basis lints** (`unused-variable`, `unreachable-code`, `duplicate-map-key`, ...) are only observed (what Onshape reports); they have no "right answer" to confirm.
* **Not Onshape questions:** error recovery (multiple syntax errors per file), JSON/CLI output, rule configuration, the 265-file corpus round-trip.
* **Linter-vs-version caveat:** any `VERSION-SENSITIVE` case could differ for std-library reasons (v2960 mirror vs 3132), independent of the linter's logic.

