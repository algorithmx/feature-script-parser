FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 16: the two markers of the legacy bound-spec form — where Onshape puts them for an INLINE spec, and for a
// constant used as bounds at two and at three calls.
// WHY: v5 reproduced check 09's companion ("definition.count: Expected a range" at the quantity predicate) from one
//      observation, a constant with a single use. The linter reports one companion per spec at ONE use site (the first
//      call for a constant, the last for an inline spec); Onshape was not observed for an inline spec or for several
//      uses of one constant (REVIEW.md v5, known limitation).
// LINTER (v5): 16a: both findings on the isInteger line. 16b / 16c: "min and max no longer allowed" at the constant,
//      "Expected a range" at the FIRST isInteger only. [D]: nothing (the spec is a value there, not bounds).
// OBSERVE: line:column and text of every marker, per feature.
// DECISION CRITERIA: a companion per call if Onshape reports each call; otherwise the v5 behaviour stands.
// LINTER: the same, as errors (yellow in Onshape, but the feature is hidden): for an inline spec both markers on the
//         call's line -- "definition.<p>: Expected a range" at the call and "definition.<p>: min and max no longer
//         allowed (see valueBounds.fs documentation)" at the spec; for a constant the latter at its initializer, once
//         per parameter that uses it, and "Expected a range" at every call (all under `bound-spec-legacy-minmax`);
//         the summary; `bound-spec-legacy-minmax` (info, "value only") at the declaration of each legacy spec, [D]
//         included, where Onshape is silent.
// DECISION: the v5 limitation is gone: "Expected a range" is reported once per call, the legacy message once per spec
//           and use.

export const LEGACY_TWO = { "min" : 2, "max" : 250, (unitless) : [2, 4, 250] } as IntegerBoundSpec;
export const LEGACY_THREE = { "min" : 3, "max" : 300, (unitless) : [3, 6, 300] } as IntegerBoundSpec;
export const VALUE_ONLY_SIZE = size({ "min" : 4, "max" : 400, (unitless) : [4, 8, 400] } as IntegerBoundSpec);   // [D] a legacy spec that is only a value

annotation { "Feature Type Name" : "ZZ chk16a inline" }
export const chk16a = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Count" }
        isInteger(definition.count, { "min" : 2, "max" : 250, (unitless) : [2, 4, 250] } as IntegerBoundSpec);
    }
    {
        println(definition.count ~ VALUE_ONLY_SIZE);
    }, { count : 4 });

annotation { "Feature Type Name" : "ZZ chk16b two calls" }
export const chk16b = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "A" }
        isInteger(definition.a, LEGACY_TWO);
        annotation { "Name" : "B" }
        isInteger(definition.b, LEGACY_TWO);
    }
    {
        println(definition.a ~ definition.b);
    });

annotation { "Feature Type Name" : "ZZ chk16c three calls" }
export const chk16c = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "A" }
        isInteger(definition.a, LEGACY_THREE);
        annotation { "Name" : "B" }
        isInteger(definition.b, LEGACY_THREE);
        annotation { "Name" : "C" }
        isInteger(definition.c, LEGACY_THREE);
    }
    {
        println(definition.a ~ definition.b ~ definition.c);
    });
