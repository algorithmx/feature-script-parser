// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/top-level.html (Functions: return type constraint; return without a value returns undefined)
// onshape: calibrated against FS 3132, onshape-cases 32: no Onshape static markers; runtime "Return value should be number, was string" etc.; return-type-mismatch stays a warning
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
export function a() returns number
{
    return "x";
}

export function b() returns map
{
    return;
}

export function c(x) returns boolean
{
    println(x);
}

export function d(x is number) returns string
{
    return x;
}

export function e(x is map) returns Vector
{
    return x; // fine: a map may carry the Vector tag
}

export function f() returns ValueWithUnits
{
    return 1 * inch;
}

export const g = function(v) returns string { return 3; };
export const h = (v is number) returns string => v;

// Expected diagnostics (rule @ line), derived from the cited documentation and calibrated against Onshape FS 3132 where noted:
// expect: return-type-mismatch @ 9
// expect: return-type-mismatch @ 14
// expect: return-type-mismatch @ 20
// expect: return-type-mismatch @ 24
// expect: return-type-mismatch @ 37
// expect: return-type-mismatch @ 38
