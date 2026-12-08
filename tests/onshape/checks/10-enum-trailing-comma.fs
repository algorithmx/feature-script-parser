FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 10: trailing comma after the last enum member (plain, and after an annotated member).
// WHY: the linter reports error enum-trailing-comma because type-tags.html says "trailing comma and semicolon are not allowed" (36 hits, 8 files, 4 models,
//      FeatureScript 455-1549; e.g. `annotation { "Name" : "Stifeners" } STIFF,` then `}`). Never verified in Onshape (case 27 only covered duplicate members).
// LINTER (baseline): error enum-trailing-comma on [A] and [B]; (silent on [C]).
// OBSERVE: markers at [A], [B] (RED parse error vs none); if none, whether the enums work (PROBE 10.*).
// LINTER: clean: nothing for a trailing comma in an enum.
// DECISION: `enum-trailing-comma` is Info and allow-by-default (Onshape accepts the form silently).
export enum Plain10                 // [A]
{
    ONE,
    TWO,
}

export enum Annotated10             // [B]
{
    annotation { "Name" : "First" }
    FIRST,
    annotation { "Name" : "Second" }
    SECOND,
}

export enum Control10               // [C] no trailing comma
{
    ONE,
    TWO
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
annotation { "Feature Type Name" : "ZZ chk10" }
export const chk10 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        probe("10.Plain10.TWO", function() { return Plain10.TWO; });
        probe("10.Annotated10.SECOND", function() { return Annotated10.SECOND; });
        probe("10.Control10.TWO", function() { return Control10.TWO; });
    });
