FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 10  optional-definition-fields  (group D9, mode R) =====
// QUESTION: D9: Are definition-map fields that library.html does not mark 'Optional' really optional (std calls omit them)? Negative control: a truly required field missing.
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 10 for what to observe.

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

annotation { "Feature Type Name" : "ZZ10 optional fields" }
export const c10 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        probeCtx("10.getAttributes.noName", context, function(c) { return getAttributes(c, { "entities" : qNothing() }); });
        probeCtx("10.getAttributes.noEntities", context, function(c) { return getAttributes(c, {}); });
        probeCtx("10.setAttribute.noName", context, function(c) { setAttribute(c, { "entities" : qNothing(), "attribute" : { "k" : 1 } }); return "ran"; });
        probeCtx("10.setAttribute.noNameNoAttr", context, function(c) { setAttribute(c, { "entities" : qNothing() }); return "ran"; });
    });
