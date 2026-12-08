FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");
export import(path : "onshape/std/boundingtype.gen.fs", version : "3132.0");

// CHECK 17c: companion of 17 — `export import` of the module that DECLARES the enum (one step, no chain).
// WHY: boundingtype.gen.fs declares `export enum BoundingType`; re-exporting the declaring module directly is the
//      shortest `export import` chain. 17 is the three-step chain through geometry.fs. (common.fs is imported for the
//      feature basics: defineFeature, Context, Id, println.)
// LINTER (v5): no finding.
// OBSERVE: markers; whether "ZZ chk17c" is offered.
// DECISION CRITERIA: with 17: does the length of the chain matter to Onshape?
// LINTER: clean, as Onshape.
// DECISION: `export import` of the declaring module makes the enum exported: the length of the chain does not matter
//           (check 17d: the same for a std enum).

annotation { "Feature Type Name" : "ZZ chk17c" }
export const chk17c = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "End bound" }
        definition.endBound is BoundingType;
    }
    {
        println(definition.endBound);
    }, { endBound : BoundingType.BLIND });
