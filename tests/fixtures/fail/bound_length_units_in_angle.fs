// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/library.html#AngleBoundSpec
// onshape: calibrated against FS 3132, onshape-cases 35 and check 16c [J]: Onshape has no static marker (runtime "Precondition failed"; the std typecheck `canBeAngleBoundSpec` requires every key to be an angle); kept as a warning `bound-spec-unit-dimension` marked "beyond Onshape static"
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
const A = { (meter) : [0, 1, 2] } as AngleBoundSpec;
const B = { (radian) : [0, 1, 6.3], (degree) : 45 } as AngleBoundSpec;

// Expected diagnostics (rule @ line), derived from the cited documentation and calibrated against Onshape FS 3132 where noted:
// expect: bound-spec-unit-dimension @ 7
// ignore: unused-declaration
// With the std copy, the interpreter-run typecheck agrees:
