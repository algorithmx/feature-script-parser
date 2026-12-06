// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/imports.html (an import makes the module's exported symbols visible) ; resolved with the std copy's export graph
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/vector.fs", version : "2960.0");
Q::import(path : "onshape/std/query.fs", version : "2960.0");

export function f(context is Context, id is Id)
{
    var v = vector(1, 2, 3);
    opExtrude(context, id, {});
    var q = Q::qEverything(EntityType.BODY);
    var r = Q::opExtrude;
    return [v, q, r];
}

// Expected diagnostics (rule @ line), derived from the cited documentation:
// expect: unknown-type @ 8
// expect: unknown-type @ 8
// expect: unknown-identifier @ 11
// expect: unknown-identifier @ 12
// expect: unknown-std-symbol @ 13
