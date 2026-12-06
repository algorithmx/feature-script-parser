// fixture: Onshape-confirmed (FS 3132), onshape-cases 11, 25 [C], 31 [D], 40 [C]
// source: https://cad.onshape.com/FsDoc/imports.html ; https://cad.onshape.com/FsDoc/uispec.html (array parameters, "Item name") ; https://cad.onshape.com/FsDoc/library.html#defineFeature ; https://cad.onshape.com/FsDoc/variables.html (Typed parameters)
// Messages mirror the Onshape 3132 editor markers recorded in onshape-cases/results.
// call-argument-type: Onshape reports `typed("s")` only at runtime ("Call typed(string)
// does not match typed(number)", case 31 [D]); the linter warns statically.
// expect: array-parameter-annotation @ 21
// expect: array-parameter-annotation @ 22
// expect: array-parameter-loop @ 23
// expect: call-argument-type @ 44
// expect: feature-missing-precondition @ 33
// expect: invalid-import-version @ 15
// expect: precondition-analysis-failed @ 18
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
import(path : "onshape/std/units.fs", version : "");

annotation { "Feature Type Name" : "Array params" }
export const arrayParams = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Items", "MaxNumberOfPicks" : 2 }
        definition.items is array;
        for (var item in definition.items)
        {
            annotation { "Name" : "Item flag" }
            item.flag is boolean;
        }
    }
    {
    });

annotation { "Feature Type Name" : "No precondition" }
export const noPrecondition = defineFeature(function(context is Context, id is Id, definition is map)
    {
    });

export function typed(x is number) returns number
{
    return x;
}

export function callTyped() returns number
{
    return typed("s");
}
