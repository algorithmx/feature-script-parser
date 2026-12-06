FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 01  switch-expression  (group D1, mode R) =====
// QUESTION: D1: Is `switch (x) { K : v, ... }` accepted (expression and statement form) although tokens.html lists `switch` as reserved? What does it evaluate to?
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 01 for what to observe.

enum C01Color { RED, GREEN, BLUE }

function pick(c is C01Color)
{
    return switch (c)           // [A] expression form
    {
        C01Color.RED : 1,
        C01Color.GREEN : 2,
        C01Color.BLUE : 3
    };
}

function noMatch()
{
    return switch (5) { 1 : "a", 2 : "b" };     // [C] value matches no case
}

function stmtForm(c is C01Color)
{
    switch (c)                  // [B] statement form
    {
        C01Color.RED : println("PROBE 01.stmt => took RED"),
        C01Color.GREEN : println("PROBE 01.stmt => took GREEN")
    };
}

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

annotation { "Feature Type Name" : "ZZ01 switch" }
export const c01 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        probe("01.green", function() { return pick(C01Color.GREEN); });
        probe("01.nomatch", function() { return noMatch(); });
        probe("01.stmt", function() { stmtForm(C01Color.GREEN); return "ran"; });
    });
