// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/library.html#IntegerBoundSpec
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
const NON_INTEGER = { (unitless) : [0, 2.5, 10] } as IntegerBoundSpec;
const WITH_UNITS = { (meter) : [1, 2, 3] } as IntegerBoundSpec;
const REAL_OK = { (unitless) : [0, 2.5, 10] } as RealBoundSpec;

// Expected diagnostics (rule @ line), derived from the cited documentation:
// expect: bound-spec-integer @ 6
// expect: bound-spec-unit @ 7
// ignore: unused-private-symbol
// With the std copy, the interpreter-run typecheck agrees:
// expect-std: typecheck-failed @ 7
