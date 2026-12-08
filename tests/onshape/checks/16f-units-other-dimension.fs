FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 16f: a unit key of another dimension, in forms with no other problem on the line.
// WHY: check 16c [J] [K] saw no marker for `(degree)` in a length spec and `(meter)` for
//      isInteger, and [I] was read as "`(unitless)` beside a length unit: no marker"; but the
//      later entry of [I] was a range, which Onshape marks ("Only the first map entry may have a
//      min and a max"), so that line was not clean. Open: `(unitless)` beside a unit of the right
//      dimension with a default only after it, the same for an angle and an integer spec, and the
//      unit keys of a legacy spec (the corpus has many: min, max, then unit keys).
// OBSERVE: per line: colour, text; "Nonconforming" per feature.
// LINTER: the same, as errors (`bound-spec-unit` at the key, without the summary; the legacy rules with it), plus
//         three warnings beyond Onshape static (`bound-spec-unit-dimension`) for [D] [E] [G].
// DECISION: a `(unitless)` key in a length or angle spec is a static error at the key unless the walk over the
//           entries fails first; `(degree)` in a length spec, a length for isInteger and the unit keys after a legacy
//           key are a warning beyond Onshape static, resting on the std typecheck of the spec (valueBounds.fs,
//           `canBeBoundSpec`).

annotation { "Feature Type Name" : "ZZ chk16fa unitless, then a length default" }
export const chk16fa = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "A" }
        isLength(definition.pA, { (unitless) : [0, 1, 2], (meter) : 5 } as LengthBoundSpec);   // [A]
    }
    {
        println(definition.pA);
    });

annotation { "Feature Type Name" : "ZZ chk16fb length range, then a unitless default" }
export const chk16fb = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "B" }
        isLength(definition.pB, { (meter) : [0, 1, 2], (unitless) : 5 } as LengthBoundSpec);   // [B]
    }
    {
        println(definition.pB);
    });

annotation { "Feature Type Name" : "ZZ chk16fc angle spec, unitless, then a degree default" }
export const chk16fc = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "C" }
        isAngle(definition.pC, { (unitless) : [0, 1, 2], (degree) : 5 } as AngleBoundSpec);    // [C]
    }
    {
        println(definition.pC);
    });

annotation { "Feature Type Name" : "ZZ chk16fd integer spec, unitless, then a length default" }
export const chk16fd = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "D" }
        isInteger(definition.pD, { (unitless) : [0, 1, 2], (meter) : 5 });                      // [D]
    }
    {
        println(definition.pD);
    });

annotation { "Feature Type Name" : "ZZ chk16fe length range, then a degree default" }
export const chk16fe = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "E" }
        isLength(definition.pE, { (meter) : [0, 1, 2], (degree) : 5 } as LengthBoundSpec);     // [E]
    }
    {
        println(definition.pE);
    });

annotation { "Feature Type Name" : "ZZ chk16ff legacy keys, then a length range" }
export const chk16ff = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "F" }
        isLength(definition.pF, { "min" : 0 * meter, "max" : 1 * meter, (meter) : [0, 0.5, 1] } as LengthBoundSpec);   // [F]
    }
    {
        println(definition.pF);
    });

annotation { "Feature Type Name" : "ZZ chk16fg legacy keys, then a degree range" }
export const chk16fg = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "G" }
        isLength(definition.pG, { "min" : 0 * meter, "max" : 1 * meter, (degree) : [0, 0.5, 1] } as LengthBoundSpec);   // [G]
    }
    {
        println(definition.pG);
    });

annotation { "Feature Type Name" : "ZZ chk16fh legacy number keys only, integer spec" }
export const chk16fh = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "H" }
        isInteger(definition.pH, { "min" : 0, "max" : 10 } as IntegerBoundSpec);                // [H]
    }
    {
        println(definition.pH);
    });

annotation { "Feature Type Name" : "ZZ chk16fi control" }
export const chk16fi = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "I" }
        isLength(definition.pI, { (meter) : [0, 1, 2], (centimeter) : 5 } as LengthBoundSpec);  // [I] control
    }
    {
        println(definition.pI);
    });
