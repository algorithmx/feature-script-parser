FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 15  precedence-unary-minus-pow  (group PREC, mode R) =====
// QUESTION: Unary minus vs `^` (`-2 ^ 2`), unary minus vs `%`, unary minus vs postfix `->`.
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 15 for what to observe.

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

annotation { "Feature Type Name" : "ZZ15 precedence unary" }
export const c15 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        probe("P15.01", function() { return -2 ^ 2; });
        probe("P15.02", function() { return -(2 ^ 2); });
        probe("P15.03", function() { return (-2) ^ 2; });
        probe("P15.04", function() { return -4 ^ 0.5; });
        probe("P15.05", function() { return 2 ^ -1; });
        probe("P15.06", function() { return 2 - -2; });
        probe("P15.07", function() { return -3 % 2; });
        probe("P15.08", function() { return -[1, 2, 3]->size(); });
    });
