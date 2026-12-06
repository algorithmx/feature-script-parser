// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/top-level.html (Predicate declarations, Type declarations)
// onshape: calibrated against FS 3132, onshape-cases 04 (red var/assign in predicates), 29 [G] [H] (no Onshape marker; warnings)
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

// Expected diagnostics (rule @ line), derived from the cited documentation and calibrated against Onshape FS 3132 where noted:
// expect: predicate-declaration @ 9
// expect: predicate-function-name-clash @ 7
// expect: typecheck-not-predicate @ 20
