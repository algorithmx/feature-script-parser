FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 04: explicit `return undefined;` and bare `return;` from functions with a declared return type (bridgingCurve.fs:1424, ruledSurface.fs:994).
// WHY: baseline linter warns return-type-mismatch; case 32 saw only the runtime message "Function with a return type returned undefined." for falling off the end.
//      Need the exact behaviour for the explicit forms and for a custom type (typecheck predicate) vs builtin type.
// LINTER (baseline): warning return-type-mismatch on [A] [B] [C].
// OBSERVE: any editor marker (expect none) and console PROBE 04.*  (exact exception text for each form).
export type Pt typecheck canBePt;
export predicate canBePt(v) { v is map; v.x is number; }

function retMapUndef() returns map { return undefined; }        // [A]
function retMapBare() returns map { return; }                   // [B]
function retPtUndef() returns Pt { return undefined; }          // [C]
function retPtOk() returns Pt { return { "x" : 1 } as Pt; }     // control
function retNumUndef() returns number { return undefined; }     // [D] builtin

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

annotation { "Feature Type Name" : "ZZ chk04" }
export const chk04 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        probe("04.mapUndef", function() { return retMapUndef(); });
        probe("04.mapBare", function() { return retMapBare(); });
        probe("04.ptUndef", function() { return retPtUndef(); });
        probe("04.ptOk (control)", function() { return retPtOk(); });
        probe("04.numUndef", function() { return retNumUndef(); });
    });

// LINTER: `return-type-mismatch` warnings with the text Onshape gives at regeneration ("Function with a return type
//         returned undefined."): Onshape shows nothing static.
// DECISION: kept as a warning: the forms fail at run time, in Onshape's runtime words.
