FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 13  precedence-arith-concat  (group PREC, mode R) =====
// QUESTION: Operator precedence/associativity: + - * / % ^ ~ == < (docs publish no table).
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 13 for what to observe.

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

annotation { "Feature Type Name" : "ZZ13 precedence arith" }
export const c13 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        probe("P13.00", function() { return 1 + 1; });
        probe("P13.01", function() { return 2 + 3 * 4; });
        probe("P13.02", function() { return 2 * 3 ^ 2; });
        probe("P13.03", function() { return 2 ^ 3 * 2; });
        probe("P13.04", function() { return 2 ^ 3 ^ 2; });
        probe("P13.05", function() { return 10 - 4 - 3; });
        probe("P13.06", function() { return 100 / 10 / 5; });
        probe("P13.07", function() { return 7 % 4 * 2; });
        probe("P13.08", function() { return 2 * 3 % 4; });
        probe("P13.09", function() { return "a" ~ 1 + 2; });
        probe("P13.10", function() { return 1 + 2 ~ "a"; });
        probe("P13.11", function() { return "x" ~ 2 * 3; });
        probe("P13.12", function() { return "a" ~ "b" == "ab"; });
        probe("P13.13", function() { return 1 + 2 < 4; });
        probe("P13.14", function() { return 1 < 2 == true; });
        probe("P13.15", function() { return true == 1 < 2; });
        probe("P13.16", function() { return 2 * meter ~ ""; });
    });
