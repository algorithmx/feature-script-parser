FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 05: argument-type mismatches against STD functions with several overloads (sheetMetalFlange.fs:3536, topologyUtils.fs:190, matrixWithUnits.fs:164).
// WHY: baseline linter reports call-argument-type as ERROR (3 hits in the std copy, all look like latent library bugs). Onshape's own
//      verdict (static marker? runtime text?) was never recorded for std overload mismatches.
// LINTER (baseline): error call-argument-type on [A] (regenError(ErrorStringEnum, string)), [B] (connectedComponents(..., EntityType)), [C] (transpose of a MatrixWithUnits-like map).
// OBSERVE: editor markers (colour/text) and console PROBE 05.* (exact exception text).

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

annotation { "Feature Type Name" : "ZZ chk05" }
export const chk05 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        probe("05.regenError(enum,string)", function() { return regenError(ErrorStringEnum.POINTS_COINCIDENT, "edges"); });      // [A]
        probe("05.regenError(enum,array) control", function() { return regenError(ErrorStringEnum.POINTS_COINCIDENT, ["edges"]); });
        probe("05.connectedComponents(EntityType)", function() { return connectedComponents(context, qEverything(EntityType.EDGE), EntityType.VERTEX); });   // [B]
        probe("05.transpose(map)", function() { return transpose({ "value" : [[1, 2], [3, 4]], "unit" : unitless }); });         // [C]
    });

// LINTER: `call-argument-type` warnings with the texts Onshape gives at regeneration ("No matching function for
//         regenError(...)", "Call connectedComponents(...)", "Call transpose(map) does not match transpose(Matrix)"):
//         Onshape shows nothing static.
// DECISION: lowered from error to warning: the mismatches are not Onshape's static findings; what the calls do at
//           regeneration is the runtime half of this check.
