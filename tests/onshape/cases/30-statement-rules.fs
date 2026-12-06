FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 30  statement-rules  (group STMT, mode R) =====
// QUESTION: Statement rules: non-boolean `if`, no-effect expression statement, for-increment that is not call/assignment, unquoted map key equal to a variable, duplicate map keys, assignment used as a condition.
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 30 for what to observe.

function t1(x) { if (x) { return "taken"; } return "not taken"; }     // [A] x is a number at the call
function t2(x is number) { x + 1; return 1; }                         // [B] no-effect statement
function t3() { for (var i = 0; i < 3; i) { return "loop body"; } }   // [C] increment `i` is neither call nor assignment
function t4() { var one = 1; var m = { one : 5 }; return m; }         // [D] unquoted key equals a variable
function t5() { var m = { "k" : 2, "k" : 3 }; return m.k; }           // [E] duplicate key
function t6() { var b = false; if (b = true) { return "assigned"; } return "not"; }   // [F] assignment as condition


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

annotation { "Feature Type Name" : "ZZ30 statements" }
export const c30 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        probe("30.ifNumber", function() { return t1(5); });
        probe("30.noEffect", function() { return t2(1); });
        probe("30.forIncrement", function() { return t3(); });
        probe("30.mapKeyShadow", function() { return t4(); });
        probe("30.dupKey", function() { return t5(); });
        probe("30.assignCond", function() { return t6(); });
    });
