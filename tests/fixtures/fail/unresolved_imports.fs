// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/imports.html (Importing other Feature Studios; namespaced imports) ; library.html (qEverything, opExtrude). Written for this repo.
// Policy (README, unresolved-import): one info per import whose file is not available; unknown
// names are then only reported when they are a near miss of a known local or std name (warning
// with "did you mean"); unknown-namespace is suppressed (an import may `export import` it).
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
import(path : "0a0a0a0a0a0a0a0a0a0a0a0a/1b1b1b1b1b1b1b1b1b1b1b1b/2c2c2c2c2c2c2c2c2c2c2c2c", version : "3d3d3d3d3d3d3d3d3d3d3d3d");
Lib::import(path : "4e4e4e4e4e4e4e4e4e4e4e4e", version : "5f5f5f5f5f5f5f5f5f5f5f5f");

export function useImports(context is Context, id is Id) returns Query
{
    const helperResult = helperFromOtherTab(context);
    const typo = qEverytihng(EntityType.BODY);
    const other = Other::thing(1);
    const local = loaclHelper(helperResult);
    return qUnion([typo, local, other, Lib::item]);
}

function localHelper(x)
{
    return x;
}

// expect: unresolved-import @ 8
// expect: unresolved-import @ 9
// expect: unknown-identifier @ 14
// expect: unknown-identifier @ 16
// expect: unused-private-symbol @ 20
