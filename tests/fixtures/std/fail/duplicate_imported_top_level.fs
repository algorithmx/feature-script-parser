// fixture: Onshape-confirmed (FS 3132), example-07-drafted-enclosure ("Duplicate top level symbol name 'LENGTH_BOUNDS'")
// source: https://cad.onshape.com/FsDoc/top-level.html
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

export const LENGTH_BOUNDS = 15;

// Expected diagnostics (rule @ line), calibrated against Onshape FS 3132:
// expect: duplicate-imported-top-level @ 7
