FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 12  typecheck-monitor  (group D12, mode M) =====
// QUESTION: D12: Is a custom type's `typecheck` run when a value is tagged `as T`? (docs: not executed; Onshape debugging page: only in Monitor mode, as a warning).
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 12 for what to observe.

export type C12Even typecheck canBeC12Even;

export predicate canBeC12Even(value)
{
    value is map;
    value.n % 2 == 0;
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

annotation { "Feature Type Name" : "ZZ12 typecheck" }
export const c12 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        var bad = { "n" : 3 } as C12Even;                 // [A] violates the typecheck
        println("PROBE 12.tagged => reached after tagging");
        probe("12.is", function() { return bad is C12Even; });
        var good = { "n" : 4 } as C12Even;                // [B] control
        probe("12.good.is", function() { return good is C12Even; });
    });
