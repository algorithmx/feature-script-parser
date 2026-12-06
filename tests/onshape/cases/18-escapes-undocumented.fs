FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 18  escapes-undocumented  (group ESC, mode R) =====
// QUESTION: What happens with escapes outside the documented set: `\q`, `\0`, `\/`, the other quote kind?
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 18 for what to observe.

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

annotation { "Feature Type Name" : "ZZ18 escapes undocumented" }
export const c18 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        probe("18.q", function() { return length("a\qb"); });            // [A]
        probe("18.zero", function() { return length("a\0b"); });         // [B]
        probe("18.slash", function() { return length("a\/b"); });        // [C]
        probe("18.sq-in-dq", function() { return length("it\'s"); });    // [D]
        probe("18.dq-in-sq", function() { return length('say \"x\"'); });// [E]
    });
