// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/library.html#IntegerBoundSpec
// onshape: calibrated against FS 3132, onshape-cases 35 [C], 36 [E] and check 16c [E] [K]: a non-integer IntegerBoundSpec default and a length key in it have no static marker and fail only at runtime in Onshape (the std typecheck `canBeBoundSpec` / `isUnitless(entry.key)` rejects both); "beyond Onshape static"
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
const NON_INTEGER = { (unitless) : [0, 2.5, 10] } as IntegerBoundSpec;
const WITH_UNITS = { (meter) : [1, 2, 3] } as IntegerBoundSpec;
const REAL_OK = { (unitless) : [0, 2.5, 10] } as RealBoundSpec;

// Expected diagnostics (rule @ line), derived from the cited documentation and calibrated against Onshape FS 3132 where noted:
// expect: bound-spec-integer @ 7
// expect: bound-spec-unit-dimension @ 8
// ignore: unused-declaration
// With the std copy, the interpreter-run typecheck agrees:
