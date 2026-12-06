FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 38  feature-annotation-typos  (group UI, mode R) =====
// QUESTION: Feature/parameter annotation mistakes: unknown feature key, missing callback function, string for MaxNumberOfPicks, string Filter, misspelt parameter key; plus a feature without Feature Type Name.
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 38 for what to observe.

annotation { "Feature Type Name" : "ZZ38 typos", "Feature Name" : "Oops", "Editing Logic Function" : "missingFn" }   // [A] unknown key "Feature Name"; [B] callback missing
export const c38 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Faces", "Filter" : EntityType.FACE, "MaxNumberOfPicks" : "2" }   // [C]
        definition.faces is Query;
        annotation { "Name" : "Edges", "Filter" : "EDGE" }                                     // [D]
        definition.edges is Query;
        annotation { "Name" : "Flag", "Defualt" : true }                                       // [E]
        definition.flag is boolean;
    }
    {
        println("PROBE 38 flag => " ~ definition.flag);
    });

annotation { "Feature Name" : "no type name" }
export const c38b = defineFeature(function(context is Context, id is Id, definition is map)    // [F]
    precondition { }
    { });
