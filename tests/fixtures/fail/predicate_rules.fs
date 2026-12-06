// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/top-level.html (Predicate declarations, Type declarations)
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
export predicate isGood(x)
{
    var y = x;
    y is number;
}

export function isGood(x, y)
{
    return x;
}

function notAPredicate(v) { return true; }

export type Thing typecheck notAPredicate;

// Expected diagnostics (rule @ line), derived from the cited documentation:
// expect: predicate-function-name-clash @ 6
// expect: predicate-declaration @ 8
// expect: typecheck-not-predicate @ 19
