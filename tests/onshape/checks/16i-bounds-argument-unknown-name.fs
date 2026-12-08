FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 16i: a bounds argument that is a name the module does not declare.
// WHY: check 16e covered the values a bounds argument may take. A name declared nowhere met the
//      linter on the std's pcbStart.fs, resolved against an older std copy.
// OBSERVE: per line: colour, text.
// LINTER: the same: "Variable NO_SUCH_BOUNDS_16I not found." as Onshape's yellow warning (`unknown-identifier`);
//         "definition.a: Expected bounds to be a map" at the name, "definition.a: Expected a range" at the call and
//         the summary as errors (yellow in Onshape, but the feature is hidden); [B] clean.
// DECISION: none (the rule of check 16e holds for a name without a declaration).

annotation { "Feature Type Name" : "ZZ chk16ia" }
export const chk16ia = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "A" }
        isLength(definition.a, NO_SUCH_BOUNDS_16I);                                           // [A]
    }
    {
        println(definition.a);
    });

annotation { "Feature Type Name" : "ZZ chk16ib" }
export const chk16ib = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "B" }
        isLength(definition.b, LATER_BOUNDS_16I);                                             // [B]
    }
    {
        println(definition.b);
    });

const LATER_BOUNDS_16I = { (meter) : [0, 1, 2] } as LengthBoundSpec;
