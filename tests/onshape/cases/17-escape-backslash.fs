FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 17  escape-backslash  (group ESC, mode R) =====
// QUESTION: Is the escape `\\` (two backslashes) accepted, and does it produce ONE backslash? (docs do not list it)
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 17 for what to observe.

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

annotation { "Feature Type Name" : "ZZ17 backslash escape" }
export const c17 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        probe("17.len", function() { return length("a\\b"); });          // [A]
        probe("17.value", function() { return "a\\b"; });
    });
