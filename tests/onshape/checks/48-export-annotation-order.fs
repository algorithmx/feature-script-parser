FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");

// CHECK 48: the order of `export` and `annotation` on a declaration.
// WHY: the parser reads an annotation before `export`, so `export annotation { ... } const X = 1;` is a
//      parse error. Onshape accepts the declarations in either order, or in neither; never observed.
// OBSERVE: per line: colour, text; whether the declarations are accepted.
// LINTER: a parse error at the line of the rejected order (`syntax-error`).
// DECISION: Onshape refuses the other order as well: red "mismatched input 'annotation' expecting
//           {'enum', 'type', 'function', 'predicate', 'operator', 'typeconvert', 'const', TOP_SEMI}"
//           at [B]. The linter's parse error stands; the two agree. The expected tokens also name
//           'typeconvert', a keyword with no grammar of its own (check 50).
annotation { "Name" : "chka48" }
export const A48 = 1;              // [A] the order the parser accepts

export annotation { "Name" : "chkb48" }   // [B] the other order
const B48 = 1;

annotation { "Name" : "chkc48" }
const C48 = 1;                      // [C] an annotation without `export`
