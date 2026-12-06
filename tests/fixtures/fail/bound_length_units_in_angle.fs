// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/library.html#AngleBoundSpec
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
const A = { (meter) : [0, 1, 2] } as AngleBoundSpec;
const B = { (radian) : [0, 1, 6.3], (degree) : 45 } as AngleBoundSpec;

// Expected diagnostics (rule @ line), derived from the cited documentation:
// expect: bound-spec-unit @ 6
// ignore: unused-private-symbol
// With the std copy, the interpreter-run typecheck agrees:
// expect-std: typecheck-failed @ 6
