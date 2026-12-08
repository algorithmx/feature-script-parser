// CHECK 22: the positive control of 17 — tests/fixtures/pass/exported_enum_parameter.fs as it is (header 2960).
// WHY: the same transitive `export import` chain as 17 (geometry.fs -> extrude.fs -> extrudeCommon.fs ->
//      boundingtype.gen.fs), at the header the fixture uses; the fixture's first line says the exported side is
//      "not Onshape-observed".
// OBSERVE: markers (expect none); whether "ZZ chk22" is offered.
// DECISION CRITERIA: with 17: the fixture's "Onshape-confirmed" label is earned, or the rule changes.
// LINTER: clean, as Onshape.
// DECISION: with check 17: an exported enum is a valid parameter type through a chain of `export import`s; the
//           fixture's label stands.

FeatureScript 2960;
export import(path : "onshape/std/geometry.fs", version : "2960.0");

annotation { "Feature Type Name" : "ZZ chk22" }
export const reExportedEnum = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Bound" }
        definition.endBound is BoundingType;
    }
    {
        println(definition.endBound);
    }, { endBound : BoundingType.BLIND });
