// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/library.html#LengthBoundSpec ; units module
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
const BAD_BOUNDS = { (degree) : [0, 5, 90] } as LengthBoundSpec;
const GOOD_BOUNDS = { (degree) : [0, 5, 90] } as AngleBoundSpec;

// Expected diagnostics (rule @ line), derived from the cited documentation:
// expect: bound-spec-unit @ 6
// ignore: unused-private-symbol
// With the std copy, the interpreter-run typecheck agrees:
// expect-std: typecheck-failed @ 6
