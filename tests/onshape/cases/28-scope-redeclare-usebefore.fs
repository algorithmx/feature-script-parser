FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 28  scope-redeclare-usebefore  (group SCOPE, mode R) =====
// QUESTION: Same-scope redeclaration (`var a` twice), use before declaration, assignment to const, unknown identifier, unused variable, unreachable statement: what does Onshape's analysis say and what happens at runtime?
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 28 for what to observe.

function s1() { var a = 1; var a = 2; return a; }              // [A] redeclare
function s2() { println(b); var b = 5; return b; }             // [B] use before declaration
function s3() { const c = 3; c = 4; return c; }                // [C] assign to const
function s4() { var unused = 6; return 0; }                    // [D] unused variable
function s5() { return undefinedThing36; }                     // [E] unknown identifier
function s6() { return 1; println("never"); }                  // [F] unreachable code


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

annotation { "Feature Type Name" : "ZZ28 scope" }
export const c28 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        probe("28.redeclare", function() { return s1(); });
        probe("28.useBefore", function() { return s2(); });
        probe("28.assignConst", function() { return s3(); });
        probe("28.unused", function() { return s4(); });
        probe("28.unknownIdent", function() { return s5(); });
        probe("28.unreachable", function() { return s6(); });
    });
