FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 39  feature-parameter-forms  (group UI, mode R) =====
// QUESTION: Parameter-spec problems: wrong Default type, enum not exported, same parameter twice, condition on a later parameter, default type vs kind, undeclared definition.x in body, unknown key in defineFeature defaults.
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 39 for what to observe.

enum C39Hidden { A, B }

annotation { "Feature Type Name" : "ZZ39 parameter forms" }
export const c39 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag", "Default" : "yes" }          // [A] string default for a boolean
        definition.flag is boolean;
        annotation { "Name" : "Choice" }
        definition.choice is C39Hidden;                            // [B] enum not exported
        annotation { "Name" : "Flag again" }
        definition.flag is boolean;                                // [C] duplicate parameter
        if (definition.later)                                      // [D] refers to a later parameter
        {
            annotation { "Name" : "Text", "Default" : 3 }          // [E] number default for a string
            definition.text is string;
        }
        annotation { "Name" : "Later" }
        definition.later is boolean;
    }
    {
        println("PROBE 39.flag => " ~ definition.flag);
        var m = try silent ("" ~ definition.missing);             // [F] never specified
        println("PROBE 39.missing => " ~ (m == undefined ? "<undefined>" : m));
    }, { "flag" : false, "nope" : 1 });                           // [G] unknown default key
