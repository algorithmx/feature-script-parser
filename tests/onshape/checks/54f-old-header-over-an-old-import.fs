FeatureScript 638;
import(path : "onshape/std/geometry.fs", version : "638.0");

// CHECK 54f: the same definition under the header of the import: the shape of the corpus studio, which is on record as silent.
// WHY: the control of check 54e: the two together separate the header's version from the import's.
// OBSERVE: colour, text.
// LINTER: nothing, as for check 54e.
// DECISION: Onshape is silent (parser 3149, 2026-12-21), as for the corpus studio.

annotation { "Feature Type Name" : "Extend" }
export const extendSurface = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        return;
    });
