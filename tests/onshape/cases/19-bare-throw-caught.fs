FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 19  bare-throw-caught  (group THROW, mode R) =====
// QUESTION: What value does a bare `throw;` raise (what does `catch (e)` receive)? What does a bare `throw;` inside a catch block rethrow?
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 19 for what to observe.

annotation { "Feature Type Name" : "ZZ19 bare throw caught" }
export const c19 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        try
        {
            throw;                                                  // [A]
        }
        catch (e)
        {
            println("PROBE 19.bare.isUndefined => " ~ (e == undefined));
            var t1 = try silent ("" ~ e);
            println("PROBE 19.bare.text => " ~ (t1 == undefined ? "<undefined>" : t1));
        }
        try
        {
            throw "msg";
        }
        catch (e)
        {
            println("PROBE 19.string => " ~ e);
        }
        try
        {
            try { throw "inner"; }
            catch (e1) { throw; }                                   // [B] bare throw inside catch
        }
        catch (e2)
        {
            println("PROBE 19.rethrow.isUndefined => " ~ (e2 == undefined));
            var t2 = try silent ("" ~ e2);
            println("PROBE 19.rethrow.text => " ~ (t2 == undefined ? "<undefined>" : t2));
        }
    });
