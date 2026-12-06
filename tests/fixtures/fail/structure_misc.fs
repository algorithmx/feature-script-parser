// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/imports.html ; top-level.html ; tokens.html (Reserved for future use) ; variables.html (Box)
// onshape: calibrated against FS 3132, onshape-cases 01, 22 [E] [J], 25 [A], 27 [A]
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

// Expected diagnostics (rule @ line), derived from the cited documentation and calibrated against Onshape FS 3132 where noted:
// note: the switch expression (line 15) and the trailing `;` after the enum (line 11) are
// accepted by Onshape 3132 (onshape-cases 01, 22 [J]): switch-expression and enum-trailing-semicolon
// are allow-by-default. `new map()` is reported only as new-non-box (Onshape's
// "mismatched input 'map' expecting 'box'"); `map` is no longer looked up as a name.
// expect: duplicate-top-level @ 10
// expect: import-form @ 7
// expect: new-non-box @ 17
