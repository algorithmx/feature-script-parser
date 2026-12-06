// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/tokens.html ; variables.html ; top-level.html
// onshape: calibrated against FS 3132, onshape-cases 18, 21, 22
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
enum Trailing { A, B, }

export function g()
{
    var n is number;
    const k;
    var m = {};
    (m).x = 1;
    var case = 2;
    var s = "tab\qx";
    return [n, k, s, case];
}

// Expected diagnostics (rule @ line), derived from the cited documentation and calibrated against Onshape FS 3132 where noted:
// expect: const-without-initializer @ 12
// expect: parenthesized-assignment-target @ 14
// expect: reserved-word @ 15
// expect: reserved-word @ 17
// expect: typed-var-without-initializer @ 11
// expect: undocumented-escape @ 16
// ignore: unused-private-symbol
