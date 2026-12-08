FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 16d: a range whose minimum, default and maximum are out of order.
// WHY: case 36 [A] recorded "Max should not be less than the default" for [0, 20, 10]; the other
//      orders were never observed, and the linter guesses "Min should not be greater than the
//      default" for them. A range of constant expressions, and one that names constants of the
//      module, are observed too: does the analysis evaluate them?
// OBSERVE: per line: colour, text; "Nonconforming" per feature.
// LINTER: the same, as errors (yellow in Onshape, but the feature is hidden): `bound-spec-range` "definition.<p>: Min
//         should not be greater than the default" ([A] [C] [D] [E] [G]) or "definition.<p>: Max should not be less
//         than the default" ([B]), with "Expected a range" (`bound-spec-shape`) at the call, and the summary; nothing
//         for [F].
// DECISION: the order of a range is judged minimum first, then maximum, one message per range; constants ([E]) and
//           computed elements ([F] [G]) are evaluated.

const LO_16D = 20;
const HI_16D = 0;

annotation { "Feature Type Name" : "ZZ chk16da min above max" }
export const chk16da = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "A" }
        isLength(definition.pA, { (meter) : [20, 10, 0] } as LengthBoundSpec);            // [A] min > default > max
    }
    {
        println(definition.pA);
    });

annotation { "Feature Type Name" : "ZZ chk16db default above max" }
export const chk16db = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "B" }
        isLength(definition.pB, { (meter) : [0, 20, 10] } as LengthBoundSpec);            // [B] case 36 [A]
    }
    {
        println(definition.pB);
    });

annotation { "Feature Type Name" : "ZZ chk16dc min above default" }
export const chk16dc = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "C" }
        isLength(definition.pC, { (meter) : [10, 5, 20] } as LengthBoundSpec);            // [C] min > default < max
    }
    {
        println(definition.pC);
    });

annotation { "Feature Type Name" : "ZZ chk16dd min above max only" }
export const chk16dd = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "D" }
        isLength(definition.pD, { (meter) : [10, 5, 0] } as LengthBoundSpec);             // [D] min > max, default between
    }
    {
        println(definition.pD);
    });

annotation { "Feature Type Name" : "ZZ chk16de constants in the range" }
export const chk16de = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "E" }
        isLength(definition.pE, { (meter) : [LO_16D, 10, HI_16D] } as LengthBoundSpec);   // [E] out of order, through constants
    }
    {
        println(definition.pE);
    });

annotation { "Feature Type Name" : "ZZ chk16df computed range, in order" }
export const chk16df = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "F" }
        isLength(definition.pF, { (meter) : [1 + 2, 2 * 5, 3 * 10] } as LengthBoundSpec); // [F] control: computed, in order
    }
    {
        println(definition.pF);
    });

annotation { "Feature Type Name" : "ZZ chk16dg computed range, out of order" }
export const chk16dg = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "G" }
        isLength(definition.pG, { (meter) : [2 * 5, 1 + 2, 3 * 10] } as LengthBoundSpec); // [G] computed, min above the default
    }
    {
        println(definition.pG);
    });
