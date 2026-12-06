FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 16  escapes-documented  (group ESC, mode R) =====
// QUESTION: Control: the documented string escapes (\b \t \n \f \r \uXXXX and the enclosing quote) are accepted and give the expected lengths.
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 16 for what to observe.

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

annotation { "Feature Type Name" : "ZZ16 escapes documented" }
export const c16 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        probe("16.tab", function() { return length("a\tb"); });
        probe("16.newline", function() { return length("a\nb"); });
        probe("16.bfr", function() { return length("\b\f\r"); });
        probe("16.u0041", function() { return "\u0041"; });
        probe("16.dq", function() { return length("say \"hi\""); });
        probe("16.sq", function() { return 'it\'s'; });
    });
