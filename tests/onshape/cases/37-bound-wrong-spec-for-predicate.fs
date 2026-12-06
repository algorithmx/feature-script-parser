FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 37  bound-wrong-spec-for-predicate  (group BOUND, mode M) =====
// QUESTION: Bound spec of the wrong kind for the predicate (angle spec in isLength; length spec in isInteger) and `isAngle` with no bounds argument.
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 37 for what to observe.
annotation { "Feature Type Name" : "ZZ37a angle spec in isLength" }
export const c37a = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Value" }
        isLength(definition.value, ANGLE_360_BOUNDS);       // [A]
    }
    {
        println("PROBE 37a value => " ~ definition.value);
    });

annotation { "Feature Type Name" : "ZZ37b length spec in isInteger" }
export const c37b = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Value" }
        isInteger(definition.value, LENGTH_BOUNDS);         // [B]
    }
    {
        println("PROBE 37b value => " ~ definition.value);
    });

annotation { "Feature Type Name" : "ZZ37c isAngle no bounds" }
export const c37c = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Value" }
        isAngle(definition.value);                          // [C]
    }
    {
        println("PROBE 37c value => " ~ definition.value);
    });
