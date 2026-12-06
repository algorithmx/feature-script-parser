FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 27  duplicate-declarations  (group TOP, mode R) =====
// QUESTION: Duplicate top-level constant, duplicate enum member, two functions with identical signature, vs distinct overloads.
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 27 for what to observe.

const C27_DUP = 1;
const C27_DUP = 2;                                             // [A] duplicate constant
enum C27E { A, B, A }                                          // [B] duplicate member
function c27same(x) { return 1; }
function c27same(x) { return 2; }                              // [C] identical signature
function c27over(x is number) { return 1; }
function c27over(x is string) { return 2; }                    // [D] control: distinct overload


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

annotation { "Feature Type Name" : "ZZ27 duplicates" }
export const c27 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        probe("27.dupConst", function() { return C27_DUP; });
        probe("27.same", function() { return c27same(0); });
        probe("27.over.num", function() { return c27over(0); });
        probe("27.over.str", function() { return c27over("s"); });
    });
