// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/imports.html ; top-level.html ; tokens.html (Reserved for future use) ; variables.html (Box)
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
import(path : "onshape/std/common.fs");

export const DUP = 1;
export const DUP = 2;

export enum E { A, B };

export function g(x)
{
    var s = switch (x) { "a" : 1, "b" : 2 };
    var n = new map();
    return [s, n];
}

// Expected diagnostics (rule @ line), derived from the cited documentation:
// expect: import-form @ 6
// expect: duplicate-top-level @ 9
// expect: enum-trailing-semicolon @ 11
// expect: switch-expression @ 15
// expect: unknown-identifier @ 16
// expect: new-non-box @ 16
