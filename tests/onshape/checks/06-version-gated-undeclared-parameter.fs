FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 06: reading a definition field that the precondition does NOT declare, inside an isAtVersionOrLater branch (helix.fs:375 `definition.heldBack_PRE_V1998`).
// WHY: baseline linter warns undeclared-definition-parameter; std code does this on purpose for old-version compatibility, so it is probably noise.
// LINTER (baseline): warning undeclared-definition-parameter on [A] and [B].
// OBSERVE: editor markers on [A]/[B] (expect none: body reads are not statically analysed) and that "ZZ chk06" regenerates fine; PROBE 06.* shows undefined.
// LINTER: `undeclared-definition-parameter` (info) for the reads of fields the precondition does not specify; Onshape
//         shows nothing.
// DECISION: the rule is an info: a version-gated read of an undeclared parameter returns undefined.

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

annotation { "Feature Type Name" : "ZZ chk06" }
export const chk06 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        if (!isAtVersionOrLater(context, FeatureScriptVersionNumber.V1998_HELIX_UI_UPGRADE) && definition.heldBack_PRE_V1998 == true)     // [A]
            println("PROBE 06.old path");
        probe("06.undeclared read", function() { return definition.neverDeclared; });                                                       // [B]
    }, { flag : false });
