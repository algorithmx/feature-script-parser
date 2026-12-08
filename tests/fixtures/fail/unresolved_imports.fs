// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/imports.html (Importing other Feature Studios; namespaced imports) ; library.html (qEverything, flip). Written for this repo.
// Policy (README, unresolved-import): one info per import whose file is not available; unknown
// names are then only reported when they are a near miss of a known local or std name (warning
// with "did you mean"), and as likely-undeclared-variable when a lowercase non-callee name no
// resolved import supplies looks like an undeclared local (constants are ALL_CAPS: silent);
// unknown-namespace is suppressed (an import may `export import` it). An assignment to a bare
// name is different: an import cannot provide a variable, so an undeclared target is an
// unknown-identifier even here, and a std constant/function as target is assign-to-constant.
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
    const looksLocal = someUndeclaredName;
    const caps = SOME_UNDECLARED_CAPS;
    undeclaredTarget = 1;
    anotherUndeclared += 1;
    flip = 3;
    return qUnion([typo, local, other, Lib::item, looksLocal, caps]);
}

function localHelper(x)
{
    return x;
}

// expect: likely-undeclared-variable @ 21
// expect: unknown-identifier @ 18
// expect: unknown-identifier @ 20
// expect: unknown-identifier @ 23
// expect: unknown-identifier @ 24
// expect: unknown-identifier @ 25
// expect: unresolved-import @ 12
// expect: unresolved-import @ 13
// expect: unused-declaration @ 29
