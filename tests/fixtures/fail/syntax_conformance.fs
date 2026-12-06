// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/tokens.html ; variables.html ; top-level.html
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

// Expected diagnostics (rule @ line), derived from the cited documentation:
// expect: enum-trailing-comma @ 6
// expect: typed-var-without-initializer @ 10
// expect: const-without-initializer @ 11
// expect: parenthesized-assignment-target @ 13
// expect: reserved-word @ 14
// expect: undocumented-escape @ 15
// expect: reserved-word @ 16
// ignore: unused-private-symbol
