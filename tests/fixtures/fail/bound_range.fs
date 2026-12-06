// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/library.html#LengthBoundSpec (min <= default <= max)
// onshape: calibrated against FS 3132, onshape-cases 36 [A] [B]: messages mirror Onshape ("Max should not be less than the default"); const bound specs are accepted as values by Onshape (36 [B]), so those sites are warnings
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
const OUT_OF_RANGE = { (inch) : [0, 20, 10] } as LengthBoundSpec;
const INVERTED = { (millimeter) : [10, 5, 0] } as LengthBoundSpec;

// Expected diagnostics (rule @ line), derived from the cited documentation and calibrated against Onshape FS 3132 where noted:
// expect: bound-spec-range @ 7
// expect: bound-spec-range @ 8
// expect: unused-declaration @ 7
// expect: unused-declaration @ 8
// ignore: unused-private-symbol
// With the std copy, the interpreter-run typecheck agrees:
