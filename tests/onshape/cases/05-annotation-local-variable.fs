FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 05  annotation-local-variable  (group D4, mode R) =====
// QUESTION: D4: Can an annotation value use a predicate parameter / function local (docs: no access), or a top-level constant?
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 05 for what to observe.

const C05_TOP_NAME = "Top-level constant name";

predicate namedLength(definition is map, label is string)
{
    annotation { "Name" : label }           // [A] predicate parameter in annotation
    isLength(definition.dynLen, LENGTH_BOUNDS);
}

annotation { "Feature Type Name" : "ZZ05 annotation locals" }
export const c05 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        namedLength(definition, "Dynamic label");
        annotation { "Name" : C05_TOP_NAME }    // [B] top-level constant in annotation
        isLength(definition.topLen, LENGTH_BOUNDS);
    }
    {
        println("PROBE 05.dynLen => " ~ definition.dynLen);
        println("PROBE 05.topLen => " ~ definition.topLen);
    });
