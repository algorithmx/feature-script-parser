FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 07: (a) private (non-exported) defineFeature WITHOUT a Feature Type Name used as a helper (transformCopy.fs:157);
//           (b) statements after throw / after an exhaustive if-else return (hole.fs:5022, routingCurve.fs:1261, sheetMetalPattern.fs:1474).
// WHY: baseline linter warns feature-not-exported on (a) although Onshape case 08 only showed "Missing export" for features WITH a Feature Type Name;
//      (b) is a convention-level unreachable-code warning, need to know whether Onshape marks it.
// LINTER (baseline): warning feature-not-exported [A]; warning unreachable-code [B] [C].
// OBSERVE: editor markers (colour/text/line) and whether "ZZ chk07" works when it calls the private feature helper.
// LINTER: nothing for the private, unannotated `defineFeature` helper (`feature-not-exported` needs a "Feature Type
//         Name"); `unreachable-code` (info) is the linter's own, Onshape shows nothing.
// DECISION: `feature-not-exported` is reported for a feature with a "Feature Type Name" only; `unreachable-code`
//           stays a convention (info).
const helperFeature = defineFeature(function(context is Context, id is Id, definition is map)       // [A]
    precondition
    {
    }
    {
        println("PROBE 07.helper ran");
    });

function deadAfterThrow(x is number) returns array
{
    if (x > 0)
    {
        throw "positive";
        return [];                                  // [B]
    }
    return [x];
}

function deadAfterIfElse(x is number) returns number
{
    if (x > 0)
    {
        return 1;
    }
    else
    {
        return 2;
    }
    return 3;                                       // [C]
}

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

annotation { "Feature Type Name" : "ZZ chk07" }
export const chk07 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        helperFeature(context, id + "h", {});
        probe("07.deadAfterIfElse", function() { return deadAfterIfElse(1); });
        probe("07.deadAfterThrow", function() { return deadAfterThrow(-1); });
    });
