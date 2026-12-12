# Mutants in the uncommitted buffer (phase 2b)

90 mutants of 25 classes, made by `tools/corpus/mutate.py` from std-only sources (tests/fixtures/pass and the clean check files; `runs/mutation-p2b`), each set as the uncommitted buffer of the verification studio, next to their base files. "Onshape at the line": a warning or error notice of the mutant's run that its base file's run did not have, on the mutation's line. "linter hit": the expected rule at the mutation's line with its default severity (the `control-*` classes must stay silent). Details: `2b-mutants.json`.

| class | mutants | observable | Onshape at the line | linter hit | both | Onshape elsewhere only | Onshape silent, linter reports | neither |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `delete-semicolon` | 4 | 4 | 2 | 4 | 2 | 2 | 0 | 0 |
| `unbalanced-brace` | 4 | 3 | 0 | 3 | 0 | 3 | 0 | 0 |
| `reserved-word` | 4 | 4 | 4 | 4 | 4 | 0 | 0 | 0 |
| `misspelled-std-fn` | 4 | 3 | 3 | 3 | 3 | 0 | 0 | 0 |
| `wrong-arity` | 4 | 4 | 4 | 4 | 4 | 0 | 0 | 0 |
| `unitless-existing` | 1 | 1 | 1 | 1 | 1 | 0 | 0 | 0 |
| `degree-existing` | 1 | 1 | 0 | 1 | 0 | 0 | 1 | 0 |
| `unitless-inline` | 4 | 4 | 3 | 3 | 3 | 0 | 0 | 1 |
| `degree-inline` | 4 | 4 | 0 | 3 | 0 | 0 | 3 | 1 |
| `remove-export` | 4 | 4 | 4 | 4 | 4 | 0 | 0 | 0 |
| `remove-precondition` | 4 | 3 | 3 | 3 | 3 | 0 | 0 | 0 |
| `new-map` | 1 | 1 | 1 | 1 | 1 | 0 | 0 | 0 |
| `top-level-var` | 4 | 3 | 3 | 3 | 3 | 0 | 0 | 0 |
| `bare-throw` | 4 | 4 | 4 | 4 | 4 | 0 | 0 | 0 |
| `control-reformat` | 4 | 4 | 0 | 4/4 silent | 0 | 0 | 0 | 4 |
| `bad-escape-\q` | 4 | 4 | 4 | 4 | 4 | 0 | 0 | 0 |
| `duplicate-enum-member` | 4 | 4 | 4 | 4 | 4 | 0 | 0 | 0 |
| `assign-in-precondition` | 4 | 3 | 3 | 3 | 3 | 0 | 0 | 0 |
| `var-in-precondition` | 4 | 3 | 3 | 3 | 3 | 0 | 0 | 0 |
| `undeclared-variable` | 4 | 4 | 4 | 4 | 4 | 0 | 0 | 0 |
| `assign-undeclared` | 4 | 4 | 4 | 4 | 4 | 0 | 0 | 0 |
| `increment-operator` | 3 | 2 | 2 | 2 | 2 | 0 | 0 | 0 |
| `non-ascii-code` | 4 | 3 | 3 | 3 | 3 | 0 | 0 | 0 |
| `assign-to-const` | 4 | 4 | 4 | 4 | 4 | 0 | 0 | 0 |
| `unknown-enum-member` | 4 | 4 | 4 | 4 | 4 | 0 | 0 | 0 |
"Observable": the base file compiles in Onshape without a red error of its own (a red error suppresses every semantic marker: the mutation could not be seen). Of the 72 mutants Onshape reports, the linter reports 72 too (on another line for 5: a statement that lost its semicolon, an unbalanced brace). Of the 6 it does not report (controls aside), the linter reports 4 beyond Onshape static and matches the silence on 2 with an info. The 8 mutants of bases Onshape could not analyse are left out of every count.

* `delete-semicolon`: 1x 'Incomplete expression statement'; 1x 'Invalid expression (missing operator?)'
* `reserved-word`: 2x "mismatched input 'assert' expecting ID"; 1x "mismatched input 'case' expecting ID"; 1x "mismatched input 'do' expecting ID"
* `misspelled-std-fn`: 2x 'Function defineeFature with 1 argument(s) not found'; 1x "Nonconforming feature function 'chk17d': Call must be to defineFeature"; 1x "Nonconforming feature function 'chk45': Call must be to defineFeature"; 1x 'Function isLegnth with 2 argument(s) not found'
* `wrong-arity`: 1x 'Function defineFeature with 0 argument(s) not found'; 1x "Nonconforming feature function 'q': defineFeature must be called with 1 or 2 arguments"; 1x 'Function isLength with 3 argument(s) not found'; 1x 'Expected two arguments to function, the parameter id and the bounds'
* `unitless-existing`: 1x 'Nonconforming precondition: unknown units in spec:'
* `unitless-inline`: 3x 'Nonconforming precondition: unknown units in spec:'
* `remove-export`: 1x "Nonconforming feature function 'q': Missing export"; 1x 'Unused declaration: fakeExtrude'; 1x "Nonconforming feature function 'fakeExtrude': Missing export"; 1x 'Unused declaration: chk14'
* `remove-precondition`: 1x "Nonconforming feature function 'chk03': Missing precondition"; 1x "Nonconforming feature function 'acceptedForms': Missing precondition"; 1x "Nonconforming feature function 'reExportedEnum': Missing precondition"
* `new-map`: 1x "mismatched input 'map' expecting 'box'"
* `top-level-var`: 3x "extraneous input 'var' expecting {<EOF>, 'annotation', 'export', 'enum', 'type', 'function"; 1x "extraneous input 'var' expecting {<EOF>, 'annotation', 'export', 'import', 'enum', 'type',"
* `bare-throw`: 4x 'Expected expression after throw'
* `bad-escape-\q`: 1x 'String \'"\\qmyManipulator"\' (\\u0022) is not a valid token'; 1x 'String \'"\\q<undefined or not printable>"\' (\\u0022) is not a valid token'; 1x 'no viable alternative at input \'println("PROBE " ~ label ~ " => " ~ (text == undefined ?  '; 1x 'String \'"\\qvalue"\' (\\u0022) is not a valid token'
* `duplicate-enum-member`: 1x 'Duplicate enumeration FIRST'; 1x 'Duplicate enumeration TWO_BY_FOUR'; 1x 'Duplicate enumeration A'; 1x 'Duplicate enumeration ONE'
* `assign-in-precondition`: 4x 'Unexpected statement type (assignment)'
* `var-in-precondition`: 4x 'Unexpected statement type (variable declaration)'
* `undeclared-variable`: 4x 'Variable mutantUndeclaredVar not found.'
* `assign-undeclared`: 4x 'Variable mutantUndeclaredVar not found.'
* `increment-operator`: 3x "no viable alternative at input 'i++)'"
* `non-ascii-code`: 4x "Character '€' (\\u20ac) is not a valid token (only US-ASCII allowed outside comments and st"
* `assign-to-const`: 3x 'Cannot assign to constant v.'; 1x 'Cannot assign to constant first.'
* `unknown-enum-member`: 1x 'Invalid enum access: EntityType.FACEZZ'; 1x 'definition.faces: Invalid string (FACEZZ) for EntityType enum found'; 1x 'definition.faces: Invalid filter'; 1x 'Invalid enum access: BoundingType.BLINDZZ'

