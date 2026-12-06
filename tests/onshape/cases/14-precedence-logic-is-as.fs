FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 14  precedence-logic-is-as  (group PREC, mode R) =====
// QUESTION: Operator precedence: && || ! ?: ?? and `is` vs arithmetic/unary.
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 14 for what to observe.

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

annotation { "Feature Type Name" : "ZZ14 precedence logic" }
export const c14 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        probe("P14.01", function() { return false && false || true; });
        probe("P14.02", function() { return true || false && false; });
        probe("P14.03", function() { return !false && false; });
        probe("P14.04", function() { return 5 is number == true; });
        probe("P14.05", function() { return 2 * 3 is number; });
        probe("P14.06", function() { return 1 + 2 is number; });
        probe("P14.07", function() { return -2 is number; });
        probe("P14.08", function() { return !true is boolean; });
        probe("P14.09", function() { return 1 ?? 2 + 3; });
        probe("P14.10", function() { return 1 ?? 2 == 1; });
        probe("P14.11", function() { return 1 ?? 2 || true; });
        probe("P14.12", function() { return false || undefined ?? true; });
        probe("P14.13", function() { return true ? 1 : 2 + 3; });
        probe("P14.14", function() { return true ? 1 : true ? 2 : 3; });
        probe("P14.15", function() { return true || false ? 1 : 2; });
    });
