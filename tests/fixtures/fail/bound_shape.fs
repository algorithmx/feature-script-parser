// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/library.html#LengthBoundSpec
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
const NOT_A_UNIT = { "meter" : [0, 1, 2] } as LengthBoundSpec;
const SHORT_TRIPLE = { (meter) : [0, 1] } as LengthBoundSpec;

// Expected diagnostics (rule @ line), derived from the cited documentation:
// expect: bound-spec-shape @ 6
// expect: bound-spec-shape @ 7
// ignore: unused-private-symbol
// With the std copy, the interpreter-run typecheck agrees:
// expect-std: typecheck-failed @ 6
// expect-std: typecheck-failed @ 7
