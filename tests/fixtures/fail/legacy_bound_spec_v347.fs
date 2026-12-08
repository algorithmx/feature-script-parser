// fixture: Onshape-confirmed (FS 3132), corpus onshape-checks 09b
// source: https://cad.onshape.com/FsDoc/library.html#IntegerBoundSpec (only `(unit) : [min, default, max]` entries are documented). Written for this repo.
// At header 347 Onshape accepts the legacy "min"/"max" form silently and the feature is offered
// (check 09b): the finding is info only, and the feature is not reported as hidden.
FeatureScript 347;
import(path : "onshape/std/geometry.fs", version : "347.0");

export const OLD_COUNT = { "min" : 1, "max" : 10, (unitless) : [1, 2, 10] } as IntegerBoundSpec;

annotation { "Feature Type Name" : "Old bounds" }
export const oldBounds = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Count" }
        isInteger(definition.count, { "min" : 1, "max" : 10, (unitless) : [1, 2, 10] } as IntegerBoundSpec);
    }
    {
    });
// expect: bound-spec-legacy-minmax @ 8
// expect: bound-spec-legacy-minmax @ 15
// expect: bound-spec-legacy-minmax @ 15
