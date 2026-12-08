FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 16c: which spec shapes get "Expected a range".
// WHY: checks 16 and 16b showed that "definition.<p>: Expected a range" stands at the quantity
//      predicate whenever no valid unit range precedes the first bad entry of the spec (legacy keys,
//      a string key, a number instead of a map), and is absent when a valid range comes first. The
//      shape of a valid range itself (element count, element type, entry order, an empty map, a unit
//      of the wrong dimension first) was only inferred from case 36.
// OBSERVE: per line: colour, text; "Nonconforming" per feature.
// DECISION CRITERIA: the shape checks of the bounds pass follow this.
// LINTER: the same, as errors (yellow in Onshape, but the feature is hidden): `bound-spec-shape` in Onshape's words
//         ("Expected a range", "Expect bounds value to have 3 elements", "First map entry must have a min and a max",
//         "Expect bounds values to all be numbers", "Only the first map entry may have a min and a max"),
//         `bound-spec-legacy-minmax` for [G], and the summary; `bound-spec-unit-dimension` (warning) for [I] [J] [K]
//         is beyond Onshape static: it rests on the std's typecheck of the spec (check 16f).
// DECISION: none for the range shapes; the marker of `(unitless)` beside a length unit is at the key (check 16f
//           continues this).

annotation { "Feature Type Name" : "ZZ chk16ca two elements" }
export const chk16ca = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "A" }
        isLength(definition.pA, { (meter) : [0, 1] } as LengthBoundSpec);                  // [A]
    }
    {
        println(definition.pA);
    });

annotation { "Feature Type Name" : "ZZ chk16cb number value" }
export const chk16cb = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "B" }
        isLength(definition.pB, { (meter) : 5 } as LengthBoundSpec);                       // [B]
    }
    {
        println(definition.pB);
    });

annotation { "Feature Type Name" : "ZZ chk16cc four elements" }
export const chk16cc = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "C" }
        isLength(definition.pC, { (meter) : [0, 1, 2, 3] } as LengthBoundSpec);            // [C]
    }
    {
        println(definition.pC);
    });

annotation { "Feature Type Name" : "ZZ chk16cd second unit default" }
export const chk16cd = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "D" }
        isLength(definition.pD, { (meter) : [0, 1, 2], (centimeter) : 5 } as LengthBoundSpec);   // [D] control
    }
    {
        println(definition.pD);
    });

annotation { "Feature Type Name" : "ZZ chk16ce default-only entry first" }
export const chk16ce = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "E" }
        isLength(definition.pE, { (centimeter) : 5, (meter) : [0, 1, 2] } as LengthBoundSpec);   // [E]
    }
    {
        println(definition.pE);
    });

annotation { "Feature Type Name" : "ZZ chk16cf empty" }
export const chk16cf = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "F" }
        isLength(definition.pF, {} as LengthBoundSpec);                                    // [F]
    }
    {
        println(definition.pF);
    });

annotation { "Feature Type Name" : "ZZ chk16cg max key first" }
export const chk16cg = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "G" }
        isInteger(definition.pG, { "max" : 3, "min" : 1, (unitless) : [1, 2, 3] } as IntegerBoundSpec);   // [G]
    }
    {
        println(definition.pG);
    });

annotation { "Feature Type Name" : "ZZ chk16ch string in range" }
export const chk16ch = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "H" }
        isLength(definition.pH, { (meter) : [0, 1, "2"] } as LengthBoundSpec);             // [H]
    }
    {
        println(definition.pH);
    });

annotation { "Feature Type Name" : "ZZ chk16ci unitless in a length" }
export const chk16ci = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "I" }
        isLength(definition.pI, { (unitless) : [0, 1, 2], (meter) : [0, 1, 2] } as LengthBoundSpec);   // [I]
    }
    {
        println(definition.pI);
    });

annotation { "Feature Type Name" : "ZZ chk16cj wrong dimension" }
export const chk16cj = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "J" }
        isLength(definition.pJ, { (degree) : [0, 1, 2] } as LengthBoundSpec);              // [J] case 35: runtime only
    }
    {
        println(definition.pJ);
    });

annotation { "Feature Type Name" : "ZZ chk16ck untagged, wrong dimension" }
export const chk16ck = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "K" }
        isInteger(definition.pK, { (meter) : [0, 1, 2] });                                  // [K]
    }
    {
        println(definition.pK);
    });

annotation { "Feature Type Name" : "ZZ chk16cl untagged, valid" }
export const chk16cl = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "L" }
        isReal(definition.pL, { (unitless) : [0, 1, 2] });                                  // [L] control
    }
    {
        println(definition.pL);
    });
