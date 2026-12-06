// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/library.html (documented signatures); top-level.html (Overload resolution)
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
function twoArgs(a, b)
{
    return a + b;
}

export function g(context is Context, id is Id)
{
    twoArgs(1);
    opExtrude(context, id);
    println(qEverything(EntityType.BODY, 1, 2, 3));
    return twoArgs(1, 2);
}

// Expected diagnostics (rule @ line), derived from the cited documentation:
// expect: call-arity @ 13
// expect: call-arity @ 14
// expect: call-arity @ 15
