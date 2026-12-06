FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 42  names-and-types  (group SCOPE, mode R) =====
// QUESTION: Unknown type after `is`, undeclared namespace, unknown symbol through a std namespace, `@` builtin identifier.
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 42 for what to observe.

Std42::import(path : "onshape/std/common.fs", version : "VERSION.0");

function n1() { var a is NoSuchType51 = 5; return a; }             // [A]
function n2() { return Missing51::thing(); }                       // [B]
function n3() { return Std42::noSuchStdFunction(); }               // [C]
function n4() { return @internalThing; }                           // [D]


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

annotation { "Feature Type Name" : "ZZ42 names and types" }
export const c42 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        probe("42.unknownType", function() { return n1(); });
        probe("42.unknownNamespace", function() { return n2(); });
        probe("42.unknownStdSymbol", function() { return n3(); });
        probe("42.builtinIdent", function() { return n4(); });
    });
