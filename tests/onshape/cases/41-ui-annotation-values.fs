FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 41  ui-annotation-values  (group UI, mode S) =====
// QUESTION: Annotation value problems: non-string Name, malformed lookup table, a non-parameter statement in a precondition.
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 41 for what to observe.
annotation { "Feature Type Name" : "ZZ41 annotation values" }
export const c41 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : 3 }                                                     // [A]
        definition.a is boolean;
        annotation { "Name" : "Table", "Lookup Table" : { "name" : "x" } }            // [B] missing displayName/entries
        definition.t is LookupTablePath;
        println("not a parameter");                                                   // [C]
    }
    {
        println("PROBE 41 a => " ~ definition.a);
    });
