// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/library.html#LengthBoundSpec
// onshape: calibrated against FS 3132, onshape-cases 36 [C] [D]: "Expected a range" / "Only a unit or (unitless) allowed as a bounds map key"
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
const NOT_A_UNIT = { "meter" : [0, 1, 2] } as LengthBoundSpec;
const SHORT_TRIPLE = { (meter) : [0, 1] } as LengthBoundSpec;

// Expected diagnostics (rule @ line), derived from the cited documentation and calibrated against Onshape FS 3132 where noted:
// expect: bound-spec-shape @ 7
// expect: bound-spec-shape @ 8
// expect: unused-declaration @ 7
// expect: unused-declaration @ 8
// ignore: unused-private-symbol
// With the std copy, the interpreter-run typecheck agrees:
