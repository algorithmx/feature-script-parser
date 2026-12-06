FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 04  predicate-var-assign-for  (group D3, mode R) =====
// QUESTION: D3: Does Onshape enforce 'no assignments / no var declarations / no C-style for in predicates'? (docs say forbidden; std library does it.)
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 04 for what to observe.

predicate hasVar(x)
{
    var y = x;                              // [A] var in predicate
    y is number;
}

predicate hasAssign(x)
{
    x = 1;                                  // [B] assignment in predicate
    x is number;
}

predicate hasCFor(v)
{
    for (var i = 0; i < 2; i += 1)          // [C] C-style for in predicate
    {
        v is number;
    }
}

predicate hasForIn(v is array)
{
    for (var e in v)                        // [D] documented-allowed control
    {
        e is number;
    }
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

annotation { "Feature Type Name" : "ZZ04 predicates" }
export const c04 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        probe("04.var(5)", function() { return hasVar(5); });
        probe("04.assign(5)", function() { return hasAssign(5); });
        probe("04.cfor(5)", function() { return hasCFor(5); });
        probe("04.forin", function() { return hasForIn([1, 2]); });
    });
