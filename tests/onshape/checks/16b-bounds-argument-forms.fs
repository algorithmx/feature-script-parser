FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 16b: the bounds argument of a quantity predicate when it is not a valid spec.
// WHY: check 24b saw two markers for `isReal(definition.ratio, missingBounds)`: "definition.ratio:
//      Expected bounds to be a map" and "definition.ratio: Expected a range". The second is the text
//      of the legacy-form companion (checks 09, 16), which the linter reports only for a legacy spec;
//      which arguments get which marker was not observed. [F]-[H] complete the legacy form: a "min"
//      key alone, a legacy key that is not first, and one constant used by two features.
// OBSERVE: per line: colour, text; "Nonconforming" per feature.
// DECISION CRITERIA: a quantity-predicate bounds rule, if Onshape marks any of [A]-[D]; the per-use companions follow
//                    [F]-[H].
// LINTER: the same, as errors (yellow in Onshape, but the feature is hidden): `bound-spec-shape` "definition.<p>:
//         Expected a range" at every call; beside it `bound-spec-bounds-not-map` "definition.<p>: Expected bounds to
//         be a map" at a value that is no map ([A]), or `bound-spec-shape` "definition.<p>: Only a unit or (unitless)
//         allowed as a bounds map key" at a map with another key, inline ([B]) or at the constant's initializer
//         ([C]); `bound-spec-legacy-minmax` "definition.<p>: min and max no longer allowed (see valueBounds.fs
//         documentation)" at the legacy spec ([G]) or at the constant's initializer, once per use ([F] [H]), with
//         "Expected a range" at each call; and the summary. [D] (a spec map without a tag) and [E] (a std spec) are
//         clean; an info ("value only") at the declaration of MIN_ONLY_16B, where Onshape is silent.
// DECISION: the bounds rules judge the argument by what it is (a map literal, a constant's initializer, a std
//           constant), at the constant's initializer where it is refused there (check 16e continues this).

const UNTAGGED_16B = { "x" : 1 };
const SPEC_UNTAGGED_16B = { (meter) : [0, 1, 2] };
const MIN_ONLY_16B = { "min" : 1, (unitless) : [1, 2, 3] } as IntegerBoundSpec;

annotation { "Feature Type Name" : "ZZ chk16ba number" }
export const chk16ba = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "A" }
        isLength(definition.pA, 5);                                // [A]
    }
    {
        println(definition.pA);
    });

annotation { "Feature Type Name" : "ZZ chk16bb map without unit key" }
export const chk16bb = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "B" }
        isLength(definition.pB, { "x" : 1 });                      // [B]
    }
    {
        println(definition.pB);
    });

annotation { "Feature Type Name" : "ZZ chk16bc constant, not a spec" }
export const chk16bc = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "C" }
        isLength(definition.pC, UNTAGGED_16B);                     // [C]
    }
    {
        println(definition.pC);
    });

annotation { "Feature Type Name" : "ZZ chk16bd constant, spec without tag" }
export const chk16bd = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "D" }
        isLength(definition.pD, SPEC_UNTAGGED_16B);                // [D]
    }
    {
        println(definition.pD);
    });

annotation { "Feature Type Name" : "ZZ chk16be std bounds" }
export const chk16be = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "E" }
        isLength(definition.pE, LENGTH_BOUNDS);                    // [E] control: a valid std spec
    }
    {
        println(definition.pE);
    });

annotation { "Feature Type Name" : "ZZ chk16bf min key alone" }
export const chk16bf = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "F" }
        isInteger(definition.pF, MIN_ONLY_16B);                    // [F]
    }
    {
        println(definition.pF);
    });

annotation { "Feature Type Name" : "ZZ chk16bg legacy key last" }
export const chk16bg = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "G" }
        isInteger(definition.pG, { (unitless) : [1, 2, 3], "max" : 3 } as IntegerBoundSpec);   // [G]
    }
    {
        println(definition.pG);
    });

annotation { "Feature Type Name" : "ZZ chk16bh same constant, second feature" }
export const chk16bh = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "H" }
        isInteger(definition.pH, MIN_ONLY_16B);                    // [H]
    }
    {
        println(definition.pH);
    });
