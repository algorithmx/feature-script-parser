// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/library.html#canBeVector-  #canBeIntegerBoundSpec-  #canBeId-  (typecheck predicates, executed by the interpreter in the std copy)
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");

export const EMPTY_VECTOR = [] as Vector;
export const TWO_ENTRIES = { (unitless) : [1, 2, 10], (unitless) : 3 } as IntegerBoundSpec;
export const NOT_AN_ID = 5 as Id;

// Expected diagnostics (rule @ line), derived from the cited documentation:
// expect: typecheck-failed @ 7
// expect: typecheck-failed @ 8
// expect: typecheck-failed @ 9
