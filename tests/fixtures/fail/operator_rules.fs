// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/top-level.html (Operator overloading)
// onshape: calibrated against FS 3132, onshape-cases 29: [D] operator-not-overloadable confirmed (red); [A] [B] [C] have no Onshape static marker (kept as warnings), [I] type without typecheck is a red parse error
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
export type Money typecheck isMoney;
export predicate isMoney(v) { v is map; }

export operator+(a is number, b is number) returns number
{
    return a;
}

export operator<(a is Money, b is Money) returns number
{
    return 1;
}

export operator*(a is Money) returns Money
{
    return a;
}

export operator==(a is Money, b is Money) returns boolean
{
    return true;
}

// Expected diagnostics (rule @ line), derived from the cited documentation and calibrated against Onshape FS 3132 where noted:
// expect: operator-arity @ 20
// expect: operator-lt-returns-boolean @ 15
// expect: operator-needs-custom-type @ 10
// expect: operator-not-overloadable @ 25
