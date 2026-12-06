FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 09  local-shadows-outer  (group D8, mode R) =====
// QUESTION: D8: Does a local `const f = f();` see the outer `f` in its own initializer? Nested-scope redeclaration? Self-reference with no outer binding?
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 09 for what to observe.

function c09fn() { return 7; }

function viaShadow()
{
    const c09fn = c09fn();              // [A] initializer uses the outer function
    return c09fn;
}

function nestedShadow()
{
    const v = 1;
    {
        const v = v + 1;                // [B] initializer uses the outer local
        return v;
    }
}

function selfRef()
{
    var w = w + 1;                      // [C] no outer w anywhere
    return w;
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

annotation { "Feature Type Name" : "ZZ09 shadowing" }
export const c09 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        probe("09.viaShadow", function() { return viaShadow(); });
        probe("09.nestedShadow", function() { return nestedShadow(); });
        probe("09.selfRef", function() { return selfRef(); });
    });
