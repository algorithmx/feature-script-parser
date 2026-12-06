FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 31  call-arity-and-types  (group TYPES, mode R) =====
// QUESTION: Call with too few / too many args and a wrong argument type: does analysis flag it, and what does runtime say?
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 31 for what to observe.

function twoArgs(a, b) { return a + b; }
function typed(a is number) { return a; }


function probeCtx(label is string, context, f)
{
    try
    {
        const v = f(context);
        var text = try silent ("" ~ v);
        println("PROBE " ~ label ~ " => " ~ (text == undefined ? "<undefined or not printable>" : text));
    }
    catch (e)
    {
        println("PROBE " ~ label ~ " => THROWS");
        println(e);
    }
}

annotation { "Feature Type Name" : "ZZ31 call arity" }
export const c31 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        probeCtx("31.twoArgs(1)", context, function(c) { return twoArgs(1); });                                  // [A]
        probeCtx("31.opExtrude(c,id)", context, function(c) { return opExtrude(c, makeId("x")); });              // [B]
        probeCtx("31.qEverything(4 args)", context, function(c) { return qEverything(EntityType.BODY, 1, 2, 3); });  // [C]
        probeCtx("31.typed(string)", context, function(c) { return typed("s"); });                               // [D]
        probeCtx("31.twoArgs(1,2)", context, function(c) { return twoArgs(1, 2); });                             // control
    });
