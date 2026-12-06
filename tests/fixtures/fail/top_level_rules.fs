// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/top-level.html (Constant declarations); imports.html
// onshape: calibrated against FS 3132, onshape-cases 25, 27: top-level var is a red parse error; duplicate consts, identical-signature functions and top-level box constants have no Onshape marker (info)
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
var notAllowed = 1;
const BOXED = new box(1);
import(path : "onshape/std/nosuchmodule.fs", version : "2960.0");

function dup() { return 1; }
function dup() { return 2; }

enum E { A, B, A }

// Expected diagnostics (rule @ line), derived from the cited documentation and calibrated against Onshape FS 3132 where noted:
// expect: ambiguous-overload @ 12
// expect: duplicate-enum-member @ 14
// expect: top-level-box @ 8
// expect: top-level-var @ 7
// expect: unknown-std-module @ 9
// expect: unused-declaration @ 8
// ignore: unused-private-symbol
