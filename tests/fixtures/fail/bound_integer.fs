// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/library.html#IntegerBoundSpec
// onshape: calibrated against FS 3132, onshape-cases 35 [C], 36 [E]: non-integer IntegerBoundSpec default fails only at runtime in Onshape; "beyond Onshape static"
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
const NON_INTEGER = { (unitless) : [0, 2.5, 10] } as IntegerBoundSpec;
const WITH_UNITS = { (meter) : [1, 2, 3] } as IntegerBoundSpec;
const REAL_OK = { (unitless) : [0, 2.5, 10] } as RealBoundSpec;

// Expected diagnostics (rule @ line), derived from the cited documentation and calibrated against Onshape FS 3132 where noted:
// expect: bound-spec-integer @ 7
// expect: bound-spec-unit @ 8
// expect: unused-declaration @ 7
// expect: unused-declaration @ 8
// expect: unused-declaration @ 9
// ignore: unused-private-symbol
// With the std copy, the interpreter-run typecheck agrees:
