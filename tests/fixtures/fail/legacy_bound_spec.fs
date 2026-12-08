// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/library.html#IntegerBoundSpec ; #LengthBoundSpec (only `(unit) : [min, default, max]` entries are documented). Written for this repo.
// The legacy `"min"` / `"max"` form gets a bound-spec-legacy-minmax finding at its first legacy key
// once per use as bounds plus, when no valid unit range precedes that key, "Expected a range" at the
// quantity predicate (Onshape check 09, and check 16 for a constant used at several calls: yellow
// "min and max no longer allowed" and "definition.count: Expected a range", feature hidden, so errors
// here; info for value-only constants and for files older than FeatureScript 442: accepted at 432,
// check 20b). Onshape stops at the first key that is not a unit (checks 16b, 16c): the unit entries
// after a legacy key are not analysed, so line 20 reports the legacy form only.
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

// expect: bound-spec-legacy-minmax @ 13
// expect: bound-spec-legacy-minmax @ 20
// expect: bound-spec-legacy-minmax @ 20
// expect: bound-spec-legacy-minmax @ 22
// expect: bound-spec-legacy-minmax @ 22
// expect: precondition-analysis-failed @ 16
