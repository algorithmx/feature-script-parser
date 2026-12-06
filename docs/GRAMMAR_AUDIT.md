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

## Not covered

* No construct has been confirmed against the Onshape compiler. The whole audit is
  doc-derived.
* The Standard Library corpus round-trip test (`tests/corpus.rs`) and the four std-library
  interpreter tests did not run: no corpus was present, and the docs-only rule forbids
  downloading one from unofficial mirrors. They skip with a note unless `FS_STD_CORPUS`
  points at a copy.
