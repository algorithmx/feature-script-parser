FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 34  bound-unitless-length  (group BOUND, mode M) =====
// QUESTION: HEADLINE: `isLength(x, { (unitless) : [0, 1, 10] } as LengthBoundSpec)`: static analysis? Dialog? Runtime default? Monitored typecheck?
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 34 for what to observe.
annotation { "Feature Type Name" : "ZZ34a unitless length" }
export const c34a = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Depth" }
        isLength(definition.depth, { (unitless) : [0, 1, 10] } as LengthBoundSpec);   // [A]
    }
    {
        println("PROBE 34a depth => " ~ definition.depth);
    });

annotation { "Feature Type Name" : "ZZ34b meter length (control)" }
export const c34b = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Depth" }
        isLength(definition.depth, { (meter) : [0, 1, 10] } as LengthBoundSpec);      // [B] control
    }
    {
        println("PROBE 34b depth => " ~ definition.depth);
    });
