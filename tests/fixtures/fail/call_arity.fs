// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/library.html (documented signatures); top-level.html (Overload resolution)
// onshape: calibrated against FS 3132, onshape-cases 31: yellow "Function twoArgs with 1 argument(s) not found" (A, C); 31 [B] (opExtrude with 2 args) has no Onshape static marker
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

// Expected diagnostics (rule @ line), derived from the cited documentation and calibrated against Onshape FS 3132 where noted:
// expect: call-arity @ 14
// expect: call-arity @ 15
// expect: call-arity @ 16
