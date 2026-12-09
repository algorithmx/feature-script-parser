FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");

// CHECK 50: the `typeconvert` keyword.
// WHY: `typeconvert` is in the keyword list of tokens.html, but no documented grammar uses it and the
//      parser has no rule for it: it can only be a parse error. Whether Onshape knows a form was
//      never observed.
// OBSERVE: per line: colour, text; whether the keyword is accepted at all.
// LINTER: a parse error where the keyword stands (`syntax-error`).
// DECISION: Onshape refuses the keyword as a name: red "extraneous input 'typeconvert' expecting
//           TOP_SEMI" at [A]. The linter's parse error stands; the two agree. The keyword is a
//           top-level declaration form, though: the expected tokens of check 48 name it beside
//           'enum', 'type', 'function', 'predicate', 'operator' and 'const'. What it declares, and
//           with which grammar, was not observed; the linter knows no form of it.
const A50 = typeconvert;             // [A] the keyword as a name
