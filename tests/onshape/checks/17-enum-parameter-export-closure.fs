FeatureScript 3132;
export import(path : "onshape/std/geometry.fs", version : "3132.0");

// CHECK 17: an enum parameter type that the module re-exports with `export import` (a transitive chain).
// WHY: uispec.html (Enums): an enum parameter "must refer to an enum that this module exports". Check 11 flagged
//      `definition.endBound is BoundingType;` under a plain import ("Enum used as parameter type must be exported").
//      v5 treats a transitive `export import` chain as exported by the module (geometry.fs -> extrude.fs ->
//      extrudeCommon.fs -> boundingtype.gen.fs, every step an `export import`): the untested half of the rule.
// LINTER (v5): no finding.
// OBSERVE: markers; whether "ZZ chk17" is offered in Part Studio 1.
// DECISION CRITERIA: a marker here would mean that only the module's own `export` items count; then
//                    `enum-parameter-not-exported` must also fire under `export import`.
// LINTER: clean, as Onshape.
// DECISION: an enum is a valid parameter type through a chain of `export import`s: `enum-parameter-not-exported` is
//           not reported.

annotation { "Feature Type Name" : "ZZ chk17" }
export const chk17 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "End bound" }
        definition.endBound is BoundingType;
    }
    {
        println(definition.endBound);
    }, { endBound : BoundingType.BLIND });
