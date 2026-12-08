FeatureScript 432;
import(path : "onshape/std/geometry.fs", version : "432.0");

// CHECK 20b (header 432): the legacy bound-spec form at the LAST version whose std accepts it.
// WHY: companion of 20 (the search: clean at 336, 376, 422, 432; flagged at 442).
// LINTER: `bound-spec-legacy-minmax` infos only, with the note that Onshape accepts the form at header 432 and below
//         and flags it from 442; no error, as Onshape.
// DECISION: see check 20.

export const LEGACY = { "min" : 2, "max" : 250, (unitless) : [2, 4, 250] } as IntegerBoundSpec;

annotation { "Feature Type Name" : "ZZ legacy 432" }
export const legacy432 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Count" }
        isInteger(definition.count, LEGACY);
    }
    {
        println(definition.count);
    });
