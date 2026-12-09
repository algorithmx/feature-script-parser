FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");

// CHECK 46d: an enum supplied by a resolved import of another tab as a parameter type, under `export import`.
// WHY: the third part of check 17 under `export import`: an enum supplied by a resolved import of another tab is in
//      the export closure of the importing module, so the parameter type needs no marker (the plain import: check
//      46).
// LINTER (baseline): nothing.
// OBSERVE: per line: colour, text; whether "ZZ chk46d" is offered.
// LINTER: nothing.
// DECISION: CONFIRMED silent: under `export import` of the tab its enum is in the export closure, and Onshape shows
//           no marker (the plain import: check 46).

export import(path : "496837450ae53b0b1f5abc67", version : "01109f44d50273e22eacc247");   // [A]

annotation { "Feature Type Name" : "ZZ chk46d" }
export const chk46d = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        definition.choice is ScratchEnum;             // [B] the imported enum as a parameter type, in the export closure
    }
    {
        println(definition.choice ~ ScratchEnum.BETA);
    });
