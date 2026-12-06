FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 06  precondition-condition-forms  (group D5, mode S) =====
// QUESTION: D5: Which `if (...)` condition forms does precondition analysis accept: ==/!= on prior params, a function call, `!= undefined`?
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 06 for what to observe.

function flagIsOn(definition is map) returns boolean
{
    return definition.flag == true;
}

annotation { "Feature Type Name" : "ZZ06 condition forms" }
export const c06 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;

        if (definition.flag == true)                // [A] documented form
        {
            annotation { "Name" : "A" }
            definition.a is boolean;
        }

        if (flagIsOn(definition))                   // [B] function call (std does this)
        {
            annotation { "Name" : "B" }
            definition.b is boolean;
        }

        if (definition.opt != undefined)            // [C] presence test (std does this)
        {
            annotation { "Name" : "C" }
            definition.c is boolean;
        }
    }
    {
        println("PROBE 06 flag => " ~ definition.flag);
    });
