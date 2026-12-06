FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 36  bound-range-shape-integer  (group BOUND, mode M) =====
// QUESTION: Bound-spec value problems: min<=default<=max violated, non-unit key, short triple, non-integer IntegerBoundSpec default; control: RealBoundSpec with 2.5.
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 36 for what to observe.
annotation { "Feature Type Name" : "ZZ36a out of range" }
export const c36a = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Value" }
        isLength(definition.value, { (inch) : [0, 20, 10] } as LengthBoundSpec);      // [A] default > max
    }
    {
        println("PROBE 36a value => " ~ definition.value);
    });

annotation { "Feature Type Name" : "ZZ36b string key" }
export const c36b = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Value" }
        isLength(definition.value, { "meter" : [0, 1, 2] } as LengthBoundSpec);       // [C] key is a string, not a unit
    }
    {
        println("PROBE 36b value => " ~ definition.value);
    });

annotation { "Feature Type Name" : "ZZ36c integer 2.5" }
export const c36c = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Value" }
        isInteger(definition.value, { (unitless) : [0, 2.5, 10] } as IntegerBoundSpec); // [E]
    }
    {
        println("PROBE 36c value => " ~ definition.value);
    });

const C36_B = { (millimeter) : [10, 5, 0] } as LengthBoundSpec;   // [B] inverted
const C36_D = { (meter) : [0, 1] } as LengthBoundSpec;             // [D] short triple
const C36_F = { (unitless) : [0, 2.5, 10] } as RealBoundSpec;      // [F] control

annotation { "Feature Type Name" : "ZZ36d consts" }
export const c36d = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        println("PROBE 36d B => " ~ C36_B);
        println("PROBE 36d D => " ~ C36_D);
        println("PROBE 36d F => " ~ C36_F);
    });
