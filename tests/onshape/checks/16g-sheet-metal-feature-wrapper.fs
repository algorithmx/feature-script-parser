FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");
import(path : "onshape/std/sheetMetalUtils.fs", version : "3132.0");

// CHECK 16g: a feature declared through std's `defineSheetMetalFeature`, which calls `defineFeature`.
// WHY: sheetMetalUtils.fs defines `defineSheetMetalFeature(feature is function, defaults is map)` as
//      `defaults.isSheetMetal = true; return defineFeature(feature, defaults);`, and the corpus has
//      features declared through it (sheetmetal*.fs, headers 686-2752). The linter's feature rules
//      and bounds analysis recognise `defineFeature(` only, so such a precondition is not analysed
//      and its inline spec counts as a value only (info). Not observed: whether Onshape's static
//      analysis treats that precondition as a feature precondition. A first form of this check
//      imported common.fs only, so the wrapper was unknown ("Function defineSheetMetalFeature with
//      2 argument(s) not found", red) -- and the preconditions were analysed as feature
//      preconditions all the same. Open too: what triggers that analysis -- a wrapper of this
//      module ([G], [H]), no annotation ([H]), a plain function literal ([I]) -- and whether the
//      "Feature Type Name" key or the function literal is what matters: check 24c [E1] (an
//      annotation without that key on a constant that is a number) drew nothing ([J], [K]).
// OBSERVE: per line: colour, text; "Nonconforming" per feature and the name it uses.
// LINTER: the same: errors (yellow in Onshape, but the feature is hidden) for the feature rules of the features
//         declared through `defineSheetMetalFeature`, and `feature-initializer` for [G] [I] [K]; Onshape's yellow
//         warnings as warnings ("Variable v16g not found.", "Unused declaration: chk16gh"); `unused-variable` (info)
//         for v16g as Onshape's; `feature-missing-type-name` (info) is the linter's own.
// DECISION: the feature rules and the bounds analysis take a feature declared through `defineSheetMetalFeature` in. A
//           constant with a "Feature Type Name" that is initialized through another function is "Call must be to
//           defineFeature" (its precondition analysed all the same); one that is no feature call is "constant must be
//           initialized with defineFeature(...)". The key is the trigger: without it nothing is analysed ([J], [L];
//           check 24c [E1]).

annotation { "Feature Type Name" : "ZZ chk16ga unitless spec" }
export const chk16ga = defineSheetMetalFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "A" }
        isLength(definition.a, { (unitless) : [0, 1, 2] } as LengthBoundSpec);   // [A]
    }
    {
        println(definition.a);
    }, {});

annotation { "Feature Type Name" : "ZZ chk16gb unrecognized type" }
export const chk16gb = defineSheetMetalFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "B" }
        definition.b is number;                                                // [B]
    }
    {
        println(definition.b);
    }, {});

annotation { "Feature Type Name" : "ZZ chk16gc query without filter" }
export const chk16gc = defineSheetMetalFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "C" }
        definition.c is Query;                                                 // [C]
    }
    {
        println(definition.c);
    }, {});

annotation { "Feature Type Name" : "ZZ chk16gd variable declaration" }
export const chk16gd = defineSheetMetalFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "D" }
        definition.d is boolean;
        var v16g = 1;                                                          // [D]
    }
    {
        println(definition.d ~ v16g);
    }, {});

annotation { "Feature Type Name" : "ZZ chk16ge legacy spec" }
export const chk16ge = defineSheetMetalFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "E" }
        isLength(definition.e, { "min" : 0 * meter, "max" : 1 * meter, (meter) : [0, 0.5, 1] } as LengthBoundSpec);   // [E]
    }
    {
        println(definition.e);
    }, {});

annotation { "Feature Type Name" : "ZZ chk16gf control" }
export const chk16gf = defineSheetMetalFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "F" }
        isLength(definition.f, { (meter) : [0, 1, 2] } as LengthBoundSpec);    // [F] control
    }
    {
        println(definition.f);
    }, {});

function wrap16g(f is function) returns function
{
    return f;
}

annotation { "Feature Type Name" : "ZZ chk16gg wrapper of this module" }
export const chk16gg = wrap16g(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "G" }
        definition.g is number;                                                // [G]
    }
    {
        println(definition.g);
    });

const chk16gh = wrap16g(function(context is Context, id is Id, definition is map)   // [H] no annotation
    precondition
    {
        annotation { "Name" : "H" }
        definition.h is number;
    }
    {
        println(definition.h);
    });

annotation { "Feature Type Name" : "ZZ chk16gi plain function literal" }
export const chk16gi = function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "I" }
        definition.i is number;                                                // [I]
    }
    {
        println(definition.i);
    };

annotation { "Name" : "no feature type name" }
export const chk16gj = function(context is Context, id is Id, definition is map)   // [J] no "Feature Type Name"
    precondition
    {
        annotation { "Name" : "J" }
        definition.j is number;
    }
    {
        println(definition.j);
    };

annotation { "Feature Type Name" : "ZZ chk16gk" }
export const chk16gk = 1;                                                     // [K] not a function

annotation { "Name" : "no feature type name" }
export const chk16gl = wrap16g(function(context is Context, id is Id, definition is map)   // [L] wrapper, no "Feature Type Name"
    precondition
    {
        annotation { "Name" : "L" }
        definition.l is number;
    }
    {
        println(definition.l);
    });

annotation { "Name" : "no feature type name" }
export const chk16gm = defineFeature(function(context is Context, id is Id, definition is map)   // [M] defineFeature, no "Feature Type Name"
    precondition
    {
        annotation { "Name" : "M" }
        definition.m is number;
    }
    {
        println(definition.m);
    });
