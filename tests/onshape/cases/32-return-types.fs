FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 32  return-types  (group TYPES, mode R) =====
// QUESTION: `returns T` enforcement: returning the wrong type, `return;` from a `returns map` function, falling off the end of a `returns boolean` function.
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 32 for what to observe.

function r1() returns number { return "x"; }                   // [A]
function r2() returns map { return; }                          // [B]
function r3(x) returns boolean { println(x); }                 // [C] no return statement
function r4(x is number) returns string { return x; }          // [D]
function r5(x is map) returns Vector { return x; }             // [E] untagged map as Vector
function r6() returns ValueWithUnits { return 1 * inch; }      // [F] control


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

annotation { "Feature Type Name" : "ZZ32 return types" }
export const c32 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        probe("32.r1", function() { return r1(); });
        probe("32.r2", function() { return r2(); });
        probe("32.r3", function() { return r3(1); });
        probe("32.r4", function() { return r4(1); });
        probe("32.r5", function() { return r5({}); });
        probe("32.r6", function() { return r6(); });
    });
