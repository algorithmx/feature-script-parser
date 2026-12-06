FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 07  uihint-forms  (group D6, mode S) =====
// QUESTION: D6: Is `"UIHint"` accepted as a string / array of strings, or only `UIHint.X` / arrays of them?
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 07 for what to observe.

annotation { "Feature Type Name" : "ZZ07 uihint forms" }
export const c07 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flip1", "UIHint" : UIHint.OPPOSITE_DIRECTION }                    // [A] documented
        definition.flip1 is boolean;

        annotation { "Name" : "Flip2", "UIHint" : "OPPOSITE_DIRECTION" }                         // [B] string
        definition.flip2 is boolean;

        annotation { "Name" : "Len", "UIHint" : ["DISPLAY_SHORT", "FIRST_IN_ROW"] }               // [C] array of strings
        isLength(definition.len, LENGTH_BOUNDS);

        annotation { "Name" : "Flip4", "UIHint" : "OPPOSITE_DIRECTON" }                          // [D] typo
        definition.flip4 is boolean;
    }
    {
        println("PROBE 07 flip1 => " ~ definition.flip1);
    });
