FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 35  bound-wrong-dimension  (group BOUND, mode M) =====
// QUESTION: Bound-spec unit of the wrong dimension: degrees for a LengthBoundSpec, metres for an AngleBoundSpec, metres for an IntegerBoundSpec. Control: degrees for an AngleBoundSpec.
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 35 for what to observe.
annotation { "Feature Type Name" : "ZZ35a degree in length" }
export const c35a = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Value" }
        isLength(definition.value, { (degree) : [0, 5, 90] } as LengthBoundSpec);     // [A]
    }
    {
        println("PROBE 35a value => " ~ definition.value);
    });

annotation { "Feature Type Name" : "ZZ35b meter in angle" }
export const c35b = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Value" }
        isAngle(definition.value, { (meter) : [0, 1, 2] } as AngleBoundSpec);        // [B]
    }
    {
        println("PROBE 35b value => " ~ definition.value);
    });

annotation { "Feature Type Name" : "ZZ35c meter in integer" }
export const c35c = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Value" }
        isInteger(definition.value, { (meter) : [1, 2, 3] } as IntegerBoundSpec);    // [C]
    }
    {
        println("PROBE 35c value => " ~ definition.value);
    });

annotation { "Feature Type Name" : "ZZ35d degree in angle (control)" }
export const c35d = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Value" }
        isAngle(definition.value, { (degree) : [0, 45, 90] } as AngleBoundSpec);     // [D] control
    }
    {
        println("PROBE 35d value => " ~ definition.value);
    });
