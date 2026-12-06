// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/top-level.html (Operator overloading)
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

// Expected diagnostics (rule @ line), derived from the cited documentation:
// expect: operator-needs-custom-type @ 9
// expect: operator-lt-returns-boolean @ 14
// expect: operator-arity @ 19
// expect: operator-not-overloadable @ 24
