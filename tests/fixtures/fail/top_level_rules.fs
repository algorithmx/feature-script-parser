// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/top-level.html (Constant declarations); imports.html
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
var notAllowed = 1;
const BOXED = new box(1);
import(path : "onshape/std/nosuchmodule.fs", version : "2960.0");

function dup() { return 1; }
function dup() { return 2; }

enum E { A, B, A }

// Expected diagnostics (rule @ line), derived from the cited documentation:
// expect: top-level-var @ 6
// expect: top-level-box @ 7
// expect: unknown-std-module @ 8
// expect: ambiguous-overload @ 11
// expect: duplicate-enum-member @ 13
// ignore: unused-private-symbol
