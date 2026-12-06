FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 11  undocumented-annotation-keys  (group D11, mode R) =====
// QUESTION: D11: Does Onshape flag annotation keys that uispec.html does not list (std uses some)? Control: a clearly bogus key.
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 11 for what to observe.

annotation { "Feature Type Name" : "ZZ11 undocumented keys", "Deprecated" : true, "Bogus Feature Key" : 1 }    // [D] "Deprecated"  [F] bogus feature key
export const c11 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Len", "Column Name" : "X" }                                  // [A] "Column Name" on a length
        isLength(definition.len, LENGTH_BOUNDS);

        annotation { "Name" : "Faces", "Filter" : EntityType.FACE, "AdditionalBoxSelectFilter" : EntityType.FACE }   // [B]
        definition.faces is Query;

        annotation { "Name" : "Items", "MaxNumberOfPicks" : 2 }                              // [C] on an array
        definition.items is array;
        for (var item in definition.items)
        {
            annotation { "Name" : "Item flag" }
            item.flag is boolean;
        }

        annotation { "Name" : "Bogus", "Bogus Key" : 1 }                                     // [E] control
        definition.bogus is boolean;
    }
    {
        println("PROBE 11 len => " ~ definition.len);
    });
