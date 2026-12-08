FeatureScript 442;
import(path : "onshape/std/geometry.fs", version : "442.0");

// CHECK 20 (header 442): the legacy bound-spec form at the FIRST version whose std rejects it.
// WHY: the cutoff between "accepted" (check 09b, header 347) and "min and max no longer allowed" (check 09, 3132) was
//      only known to lie between 347 and 442. Searched on 2026-12-07 by header alone over the real std versions
//      (tools/onshape/std_versions.txt): 336, 376, 422, 432 clean; 442, 455 flagged. The companion at 432 is 20b.
// LINTER: the same, as errors (yellow in Onshape, but the feature is hidden): `bound-spec-legacy-minmax`
//         "definition.count: min and max no longer allowed (see valueBounds.fs documentation)" and "definition.count:
//         Expected a range", and the summary; an info ("value only") for the constant, where Onshape is silent.
// DECISION: the version policy of `bound-spec-legacy-minmax` flags the form from 442 on (this check) and accepts it
//           to 432 (check 20b).

export const LEGACY = { "min" : 2, "max" : 250, (unitless) : [2, 4, 250] } as IntegerBoundSpec;

annotation { "Feature Type Name" : "ZZ legacy 442" }
export const legacy442 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Count" }
        isInteger(definition.count, LEGACY);
    }
    {
        println(definition.count);
    });
