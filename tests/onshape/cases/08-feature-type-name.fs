FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 08  feature-type-name  (group D7, mode R) =====
// QUESTION: D7: Is a defineFeature constant without an annotation / without "Feature Type Name" / without export flagged, and does it appear as a feature?
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 08 for what to observe.

const c08None = defineFeature(function(context is Context, id is Id, definition is map)     // [A] no annotation, not exported
    precondition { }
    {
        println("PROBE 08 none");
    });

annotation { "Name" : "Wrong key" }
export const c08WrongKey = defineFeature(function(context is Context, id is Id, definition is map)   // [B] annotation without Feature Type Name
    precondition { }
    {
        println("PROBE 08 wrongkey");
    });

annotation { "Feature Type Name" : "ZZ08 notexported" }
const c08NotExp = defineFeature(function(context is Context, id is Id, definition is map)   // [D] annotated, NOT exported
    precondition { }
    {
        println("PROBE 08 notexported");
    });

annotation { "Feature Type Name" : "ZZ08 control" }
export const c08Ok = defineFeature(function(context is Context, id is Id, definition is map)       // [C] control
    precondition { }
    {
        println("PROBE 08 control");
    });
