// fixture: Onshape-confirmed (FS 3132), corpus onshape-checks 02, 04, 05, 09
// source: https://cad.onshape.com/FsDoc/uispec.html (Defining a feature dialog) ; top-level.html (Functions; Predicates) ; library.html#transpose-Matrix ; library.html#IntegerBoundSpec. Written for this repo.
// Onshape 3132: "Unexpected statement type (variable declaration)" / "(assignment)" with
// "precondition analysis failed", feature not offered (02); "Function with a return type
// returned undefined." at runtime (04); "Call transpose(map) does not match transpose(Matrix)"
// at runtime (05); "definition.count: min and max no longer allowed (see valueBounds.fs
// documentation)" at the constant used as bounds, feature not offered (09).
FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");

annotation { "Feature Type Name" : "Declares" }
export const declares = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        var helper = 2;
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
    });

annotation { "Feature Type Name" : "Assigns" }
export const assigns = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        definition.extra = 1;
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
    });

export function nothingBack() returns map
{
    return;
}

export function wrongArgument() returns Matrix
{
    return transpose({ "a" : 1 });
}

export const OLD_BOUNDS = { "min" : 1, "max" : 9, (unitless) : [1, 3, 9] } as IntegerBoundSpec;

annotation { "Feature Type Name" : "Old count" }
export const oldCount = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Count" }
        isInteger(definition.count, OLD_BOUNDS);
    }
    {
    });
// expect: bound-spec-legacy-minmax @ 43
// expect: bound-spec-legacy-minmax @ 43
// expect: bound-spec-legacy-minmax @ 50
// expect: call-argument-type @ 40
// expect: precondition-analysis-failed @ 12
// expect: precondition-analysis-failed @ 23
// expect: precondition-analysis-failed @ 46
// expect: precondition-unexpected-statement @ 15
// expect: precondition-unexpected-statement @ 26
// expect: return-type-mismatch @ 35
// expect: unused-variable @ 14
