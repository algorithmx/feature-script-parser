FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 26  namespaced-import  (group TOP, mode R) =====
// QUESTION: Namespaced import `NS::import(...)` and `NS::symbol` use; `export import`.
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 26 for what to observe.

NS26::import(path : "onshape/std/common.fs", version : "VERSION.0");        // [A]
export import(path : "onshape/std/tool.fs", version : "VERSION.0");         // [B]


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

annotation { "Feature Type Name" : "ZZ26 namespaced import" }
export const c26 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        probe("26.NS::inch", function() { return NS26::inch; });
        probe("26.NS::qNothing", function() { return NS26::qNothing(); });
    });
