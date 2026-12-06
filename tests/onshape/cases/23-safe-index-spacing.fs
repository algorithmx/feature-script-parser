FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 23  safe-index-spacing  (group SYN, mode R) =====
// QUESTION: Does `c?[0]:1` (no spaces) lex as a safe index and fail, while `c ? [0] : 1` is a ternary?
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 23 for what to observe.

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

function s1(c is boolean) { return c ? [0] : 1; }              // [A] spaced ternary
function s2(c is boolean) { return c?[0]:1; }                  // [B] no spaces

annotation { "Feature Type Name" : "ZZ23 safe index spacing" }
export const c23 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        probe("23.spaced", function() { return s1(true); });
        probe("23.nospace", function() { return s2(true); });
    });
