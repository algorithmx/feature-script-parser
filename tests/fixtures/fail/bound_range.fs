// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/library.html#LengthBoundSpec (min <= default <= max)
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
const OUT_OF_RANGE = { (inch) : [0, 20, 10] } as LengthBoundSpec;
const INVERTED = { (millimeter) : [10, 5, 0] } as LengthBoundSpec;

// Expected diagnostics (rule @ line), derived from the cited documentation:
// expect: bound-spec-range @ 6
// expect: bound-spec-range @ 7
// ignore: unused-private-symbol
// With the std copy, the interpreter-run typecheck agrees:
// expect-std: typecheck-failed @ 6
// expect-std: typecheck-failed @ 7
