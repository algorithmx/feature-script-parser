# Lint rules

Generated from the rule registry (`crates/fs-analysis/src/rules.rs`); regenerate with
`fscript rules --markdown`. A test (`fs-lint/tests/docs.rs`) fails if this table drifts.

The sole reference is the official Onshape FeatureScript documentation
(https://cad.onshape.com/FsDoc/). The FsDoc pages have no HTML anchors, except the
Standard Library page (`library.html#symbol`), so citations give the page plus the section
title in parentheses.

**basis** column:
* `doc-derived`: the docs state the rule, or it follows directly from documented grammar,
  semantics or a documented Standard Library signature or definition table.
* `unverified`: the docs are silent or only imply it. **Unverified — needs Onshape
  confirmation.**
* `convention`: a code-quality lint (for example unused variables). The docs do not
  forbid the construct; the citation names the doc section the lint relates to.

No rule has been checked against the Onshape compiler itself ("Onshape-confirmed"): every
rule is backed by the documentation only.

The approved Standard Library copy (`../onshape-std-library-mirror`, commit `a2a7b13`, v2960)
is used only for symbol visibility through imports, for interpreter-run typechecks
(`typecheck-failed`) and as a regression corpus. Several severities were lowered where
library code disagrees with the docs; docs/GRAMMAR_AUDIT.md lists each disagreement
(D1–D12) as needing Onshape confirmation.

Severities are defaults. Change them with `--allow/--info/--warn/--deny <rule>` or a
`.fslint.json` config (`{"rules": {"<rule>": "allow|info|warning|error"}}`).

| id | default | category | basis | official source | summary |
|---|---|---|---|---|---|
| `syntax-error` | error | syntax | doc-derived | https://cad.onshape.com/FsDoc/syntax.html | Text does not match the FeatureScript grammar (parser recovers and reports every error). |
| `non-ascii-outside-literal` | error | syntax | doc-derived | https://cad.onshape.com/FsDoc/tokens.html (Tokens and Keywords) | Characters other than 7-bit ASCII may only appear in comments or string constants. |
| `increment-operator` | error | syntax | doc-derived | https://cad.onshape.com/FsDoc/tokens.html (Tokens and Keywords) | `++` / `--` are not supported. |
| `undocumented-escape` | warning | syntax | doc-derived | https://cad.onshape.com/FsDoc/tokens.html (Tokens and Keywords) | String escape outside the documented set (\b \t \n \f \r \uXXXX, matching quote). |
| `reserved-word` | error | syntax | doc-derived | https://cad.onshape.com/FsDoc/tokens.html (Reserved for future use) | `assert` `case` `default` `do` `switch` used as a name (warning when used as a `.key`). |
| `switch-expression` | info | syntax | unverified | https://cad.onshape.com/FsDoc/tokens.html (Reserved for future use) | `switch` is listed as reserved for future use; the `switch (x) {..}` form is undocumented but used throughout the std library (needs Onshape confirmation). |
| `enum-trailing-comma` | error | syntax | doc-derived | https://cad.onshape.com/FsDoc/type-tags.html (Enumerations) | "trailing comma and semicolon are not allowed" in enum declarations. |
| `enum-trailing-semicolon` | error | syntax | doc-derived | https://cad.onshape.com/FsDoc/type-tags.html (Enumerations) | "trailing comma and semicolon are not allowed" in enum declarations. |
| `operator-not-overloadable` | error | syntax | doc-derived | https://cad.onshape.com/FsDoc/top-level.html (Operator Overloads) | Only + - * / % ^ < can be overloaded. |
| `typed-var-without-initializer` | error | syntax | doc-derived | https://cad.onshape.com/FsDoc/variables.html (Type constraints) | A variable with a type constraint must be initialized. |
| `const-without-initializer` | error | syntax | doc-derived | https://cad.onshape.com/FsDoc/syntax.html (Statement types) | A constant requires an initial value. |
| `parenthesized-assignment-target` | error | syntax | doc-derived | https://cad.onshape.com/FsDoc/type-tags.html (Assignment and copying) | Redundant parentheses are not allowed on the left-hand side: `(x).y = z`. |
| `new-non-box` | warning | syntax | unverified | https://cad.onshape.com/FsDoc/variables.html (Box) | Only `new box(value)` is documented. |
| `version-placeholder` | warning | syntax | unverified | https://cad.onshape.com/FsDoc/top-level.html (Imports) | `✨` is a std-library-mirror placeholder, not a documented token. |
| `missing-version-header` | info | syntax | unverified | https://cad.onshape.com/FsDoc/tutorials/create-a-slot-feature.html | No `FeatureScript <version>;` header (every documented Feature Studio has one). |
| `top-level-var` | error | structure | doc-derived | https://cad.onshape.com/FsDoc/top-level.html | Top-level constructs are imports, subroutines, constants and types; `var` is not one. |
| `top-level-box` | error | structure | doc-derived | https://cad.onshape.com/FsDoc/top-level.html (Constant declarations) | A top-level constant may not contain a box. |
| `import-form` | error | structure | doc-derived | https://cad.onshape.com/FsDoc/top-level.html (Imports) | Import must be `import(path : "...", version : "...");`. |
| `unknown-std-module` | warning | structure | doc-derived | https://cad.onshape.com/FsDoc/library.html | `onshape/std/X.fs` import of a module not in the Standard Library documentation. |
| `predicate-function-name-clash` | error | structure | doc-derived | https://cad.onshape.com/FsDoc/top-level.html (Overload resolution) | A predicate cannot have the same name as a function. |
| `ambiguous-overload` | warning | structure | doc-derived | https://cad.onshape.com/FsDoc/top-level.html (Overload resolution) | Two overloads with identical arity and constraints: no single most-specific overload. |
| `duplicate-top-level` | warning | structure | unverified | https://cad.onshape.com/FsDoc/top-level.html | Constant/enum/type declared twice in a module. |
| `duplicate-enum-member` | warning | structure | unverified | https://cad.onshape.com/FsDoc/top-level.html (Enumeration declarations) | Enum member declared twice. |
| `operator-arity` | error | structure | doc-derived | https://cad.onshape.com/FsDoc/top-level.html (Operator Overloads) | Operator overloads take two arguments (unary `-` may take one). |
| `operator-needs-custom-type` | error | structure | doc-derived | https://cad.onshape.com/FsDoc/top-level.html (Operator Overloads) | At least one operator argument must have a custom type or enum constraint. |
| `operator-lt-returns-boolean` | error | structure | doc-derived | https://cad.onshape.com/FsDoc/top-level.html (Operator Overloads) | `operator<` must be declared to return a boolean. |
| `typecheck-not-predicate` | error | structure | doc-derived | https://cad.onshape.com/FsDoc/top-level.html (Predicates) | "A typecheck for a custom type must be a predicate." |
| `type-without-typecheck` | warning | structure | unverified | https://cad.onshape.com/FsDoc/top-level.html (Custom type declarations) | `type X;` without `typecheck` is not shown in the docs. |
| `unknown-identifier` | error | scope | doc-derived | https://cad.onshape.com/FsDoc/variables.html (Statement blocks); https://cad.onshape.com/FsDoc/imports.html | Name not declared in scope, in this module, or in a documented std-library module that is imported. |
| `unknown-type` | error | scope | doc-derived | https://cad.onshape.com/FsDoc/type-tags.html | Type after `is`/`as`/`returns` is not a standard type, a declared type/enum, or a documented std type. |
| `unknown-namespace` | error | scope | doc-derived | https://cad.onshape.com/FsDoc/imports.html | `NS::x` without a matching `NS::import(...)`. |
| `unknown-std-symbol` | error | scope | doc-derived | https://cad.onshape.com/FsDoc/library.html | `NS::x` where NS imports the std library and x is not documented. |
| `use-before-declaration` | warning | scope | unverified | https://cad.onshape.com/FsDoc/variables.html (Statement blocks) | Local used before its `var`/`const` in the same scope. |
| `redeclared-variable` | warning | scope | unverified | https://cad.onshape.com/FsDoc/variables.html | Same name declared twice in one scope. |
| `assign-to-constant` | error | scope | doc-derived | https://cad.onshape.com/FsDoc/variables.html (Variables and constants) | "cannot assign to constant". |
| `annotation-local-variable` | info | scope | doc-derived | https://cad.onshape.com/FsDoc/annotations.html | Annotation value uses a local variable; the docs say annotation values do not have access to function locals (the std library does this in tolerance.fs: needs Onshape confirmation). |
| `unused-variable` | warning | scope | convention | https://cad.onshape.com/FsDoc/variables.html | Local variable/constant never read (prefix with `_` to silence). |
| `unused-private-symbol` | info | scope | convention | https://cad.onshape.com/FsDoc/top-level.html | Non-exported top-level symbol never used in the module. |
| `builtin-identifier` | warning | scope | doc-derived | https://cad.onshape.com/FsDoc/tokens.html | "Identifiers prefixed with @ are reserved for functions provided by the runtime." |
| `unreachable-code` | warning | flow | convention | https://cad.onshape.com/FsDoc/syntax.html (Statement types) | Statement after return/throw/break/continue never executes. |
| `predicate-declaration` | warning | flow | doc-derived | https://cad.onshape.com/FsDoc/top-level.html (Predicates) | No variable declarations in a predicate or precondition (except a for-in loop variable). The std library violates this in 4 places (needs Onshape confirmation of enforcement). |
| `predicate-side-effect` | warning | flow | doc-derived | https://cad.onshape.com/FsDoc/top-level.html (Predicates) | No assignments in a predicate or precondition. The std library has C-style for-loops in predicates (needs Onshape confirmation of enforcement). |
| `expression-statement-no-effect` | warning | flow | doc-derived | https://cad.onshape.com/FsDoc/syntax.html (Statement types) | Expression statement that is not a call or assignment "probably won't have any effect". |
| `non-boolean-condition` | warning | flow | doc-derived | https://cad.onshape.com/FsDoc/syntax.html; https://cad.onshape.com/FsDoc/type-tags.html (Booleans) | Literal non-boolean where a boolean is required (no implicit conversion). |
| `for-increment-form` | error | flow | doc-derived | https://cad.onshape.com/FsDoc/syntax.html (Statement types) | For-loop increment must be a function call or an assignment. |
| `pipe-callee-not-identifier` | error | flow | doc-derived | https://cad.onshape.com/FsDoc/syntax.html (Expression types) | In `x->f(...)` the function name must be an identifier. |
| `assignment-in-expression` | warning | flow | unverified | https://cad.onshape.com/FsDoc/syntax.html (Statement types) | Assignment is documented as a statement; use inside a larger expression is undocumented. |
| `map-key-shadows-variable` | warning | flow | doc-derived | https://cad.onshape.com/FsDoc/type-tags.html (Maps); https://cad.onshape.com/FsDoc/variables.html (Map) | Unquoted map key equal to a visible variable must be quoted or parenthesized. |
| `duplicate-map-key` | warning | flow | convention | https://cad.onshape.com/FsDoc/type-tags.html (Maps) | Same literal key twice in a map literal (last one wins). |
| `unknown-enum-member` | error | types | doc-derived | https://cad.onshape.com/FsDoc/top-level.html (Enumeration declarations); https://cad.onshape.com/FsDoc/library.html | `E.X` where X is not a member of enum E. |
| `invalid-enum-cast` | error | types | doc-derived | https://cad.onshape.com/FsDoc/type-tags.html (Enumerations) | `"Z" as E` / `0 as E`: only strings naming a member convert. |
| `return-type-mismatch` | warning | types | doc-derived | https://cad.onshape.com/FsDoc/top-level.html (Functions) | A `returns T` function returns a value whose static type cannot satisfy T, or returns without a value (undefined) where T excludes undefined. |
| `call-arity` | error | types | doc-derived | https://cad.onshape.com/FsDoc/top-level.html (Overload resolution); https://cad.onshape.com/FsDoc/library.html | No overload (local or documented std) takes this many arguments. |
| `call-argument-type` | error | types | doc-derived | https://cad.onshape.com/FsDoc/top-level.html (Overload resolution); https://cad.onshape.com/FsDoc/library.html | Statically known argument type satisfies no overload's `is` constraints. |
| `unknown-definition-field` | warning | types | doc-derived | https://cad.onshape.com/FsDoc/library.html | Key in a definition-map literal not documented for that std function. |
| `missing-definition-field` | info | types | unverified | https://cad.onshape.com/FsDoc/library.html | Definition-map field without an "Optional"/"Required if" note missing. The docs mark optional fields explicitly; treating unmarked fields as required is an inference. |
| `missing-conditional-definition-field` | warning | types | doc-derived | https://cad.onshape.com/FsDoc/library.html ("Required if ..." field notes) | A field documented as "Required if `f` is `V`" is missing while the literal map sets `f` to `V` (e.g. opExtrude endDepth with endBound BLIND). |
| `definition-field-type` | warning | types | doc-derived | https://cad.onshape.com/FsDoc/library.html | Literal value of a definition-map field conflicts with the documented field type. |
| `typecheck-failed` | warning | types | doc-derived | https://cad.onshape.com/FsDoc/library.html (typecheck predicates); https://cad.onshape.com/FsDoc/top-level.html (Type declarations) | Interpreter evaluation against the std library: a value tagged `as T` fails T's documented typecheck. (The docs note typechecks are not currently executed by Onshape on tagging, so this is a warning.) |
| `bound-spec-unit` | error | types | doc-derived | https://cad.onshape.com/FsDoc/library.html#LengthBoundSpec (also AngleBoundSpec, IntegerBoundSpec, RealBoundSpec; units module) | Bound-spec key unit has the wrong dimension for the spec type. |
| `bound-spec-shape` | error | types | doc-derived | https://cad.onshape.com/FsDoc/library.html#LengthBoundSpec | First bound-spec entry must be [min, default, max]; others a default number; keys `(unit)`. |
| `bound-spec-range` | error | types | doc-derived | https://cad.onshape.com/FsDoc/library.html#LengthBoundSpec | Bound spec needs min <= default <= max. |
| `bound-spec-integer` | error | types | doc-derived | https://cad.onshape.com/FsDoc/library.html#IntegerBoundSpec | IntegerBoundSpec values must be integers. |
| `feature-missing-type-name` | warning | feature | doc-derived | https://cad.onshape.com/FsDoc/uispec.html (Feature annotations); https://cad.onshape.com/FsDoc/annotations.html | "A constant needs a Feature Type Name to be processed as a feature." Warning when an annotation exists without it; info when there is no annotation (a FeatureScript-only feature function). |
| `feature-not-exported` | warning | feature | unverified | https://cad.onshape.com/FsDoc/uispec.html (Defining a feature dialog) | The minimal valid feature declaration is `export const`. |
| `feature-signature` | warning | feature | doc-derived | https://cad.onshape.com/FsDoc/uispec.html (Defining a feature dialog) | Feature function should be `function(context is Context, id is Id, definition is map)`. |
| `feature-missing-precondition` | warning | feature | doc-derived | https://cad.onshape.com/FsDoc/uispec.html (Defining a feature dialog) | Feature function has no precondition block. |
| `unknown-feature-annotation-key` | info | feature | doc-derived | https://cad.onshape.com/FsDoc/uispec.html (Feature annotations) | Feature annotation key not in the documented list. |
| `feature-callback-not-found` | warning | feature | doc-derived | https://cad.onshape.com/FsDoc/uispec.html (Feature annotations) | "Manipulator Change Function"/"Editing Logic Function" names no function in this module. |
| `annotation-value-type` | warning | feature | doc-derived | https://cad.onshape.com/FsDoc/uispec.html | Annotation value of the wrong literal type (e.g. non-string "Name"). |
| `unknown-parameter-annotation-key` | info | feature | doc-derived | https://cad.onshape.com/FsDoc/uispec.html (Feature parameters) | Parameter annotation key not documented for that parameter kind. |
| `parameter-default-type` | warning | feature | doc-derived | https://cad.onshape.com/FsDoc/uispec.html (Booleans, Strings, Enums, isAnything) | "Default" literal does not match the parameter kind / enum members. |
| `enum-parameter-not-exported` | error | feature | doc-derived | https://cad.onshape.com/FsDoc/uispec.html (Enums) | Enum parameter "must refer to an enum that this module exports". |
| `max-picks-not-integer-literal` | error | feature | doc-derived | https://cad.onshape.com/FsDoc/uispec.html (Queries) | "MaxNumberOfPicks" must be an integer literal. |
| `query-filter-form` | warning | feature | doc-derived | https://cad.onshape.com/FsDoc/uispec.html (Queries) | "Filter" may only combine values of the documented filter enums with && \|\| !. |
| `uihint-form` | warning | feature | doc-derived | https://cad.onshape.com/FsDoc/uispec.html (UIHints) | "UIHint" must be a UIHint value or an array of them; string hints (std-library usage, undocumented) must name a UIHint member. |
| `duplicate-parameter` | error | feature | doc-derived | https://cad.onshape.com/FsDoc/uispec.html (Conditional visibility; Arrays) | A parameter specification can only appear once per feature; inner names unique across the feature. |
| `precondition-condition-form` | info | feature | doc-derived | https://cad.onshape.com/FsDoc/uispec.html (Conditional visibility) | Visibility conditions may compare boolean/enum parameters with ==/!= to fixed values and use && \|\| !. The std library uses other forms (calls, `!= undefined`), so info only (needs Onshape confirmation). |
| `condition-references-unspecified-parameter` | warning | feature | doc-derived | https://cad.onshape.com/FsDoc/uispec.html (Conditional visibility) | Visibility condition references a parameter not specified earlier. |
| `quantity-missing-bounds` | error | feature | doc-derived | https://cad.onshape.com/FsDoc/uispec.html (Quantities) | isLength/isAngle/isInteger/isReal parameters require a bounds argument. |
| `precondition-unrecognized-statement` | info | feature | doc-derived | https://cad.onshape.com/FsDoc/uispec.html (Defining a feature dialog) | Statement in a feature precondition that is not a documented parameter form. |
| `undeclared-definition-parameter` | warning | feature | doc-derived | https://cad.onshape.com/FsDoc/uispec.html (Feature parameters) | `definition.x` used in the feature body but never specified in the precondition. |
| `lookup-table-form` | warning | feature | doc-derived | https://cad.onshape.com/FsDoc/uispec.html (Lookup tables) | Lookup table node must have "name", "displayName", "entries" (optional "default"). |
