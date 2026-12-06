// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/library.html#IntegerBoundSpec ; #LengthBoundSpec (only `(unit) : [min, default, max]` entries are documented). Written for this repo.
// The legacy `"min"` / `"max"` form gets one bound-spec-legacy-minmax finding per spec (severity
// PENDING Onshape checks 09/09b: error at parameter sites, warning for value-only constants);
// the remaining unit entries are still checked.
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");

const LEGACY_COUNT = { "min" : 1, "max" : 10, (unitless) : [1, 2, 10] } as IntegerBoundSpec;

annotation { "Feature Type Name" : "Legacy bounds" }
export const legacyBounds = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Count" }
        isInteger(definition.count, { "min" : 1, "max" : 10, (unitless) : [1, 2, 10] } as IntegerBoundSpec);
        annotation { "Name" : "Depth" }
        isLength(definition.depth, { "min" : 0 * meter, (meter) : [0, 5, 1] } as LengthBoundSpec);
    }
    {
        println(LEGACY_COUNT);
    });

// expect: bound-spec-legacy-minmax @ 9
// expect: bound-spec-legacy-minmax @ 16
// expect: bound-spec-legacy-minmax @ 18
// expect: bound-spec-range @ 18
// expect: precondition-analysis-failed @ 12
