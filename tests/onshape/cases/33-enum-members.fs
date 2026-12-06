FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 33  enum-members  (group TYPES, mode R) =====
// QUESTION: Unknown enum member of a user enum / std enum; string-to-enum conversion with an invalid string.
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 33 for what to observe.

enum C33Color { RED, GREEN }


// ---- test harness: runs f, prints its value or the exception ----
function probe(label is string, f)
{
    try
    {
        const v = f();
        var text = try silent ("" ~ v);
        println("PROBE " ~ label ~ " => " ~ (text == undefined ? "<undefined or not printable>" : text));
    }
    catch (e)
    {
        println("PROBE " ~ label ~ " => THROWS");
        println(e);
    }
}

annotation { "Feature Type Name" : "ZZ33 enum members" }
export const c33 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        probe("33.user.BLUE", function() { return C33Color.BLUE; });                 // [A]
        probe("33.EntityType.SURFACE", function() { return EntityType.SURFACE; });   // [B]
        probe("33.PURPLE as", function() { return "PURPLE" as C33Color; });          // [C]
        probe("33.RED as", function() { return "RED" as C33Color; });                // control
        probe("33.RED", function() { return C33Color.RED; });                        // control
    });
