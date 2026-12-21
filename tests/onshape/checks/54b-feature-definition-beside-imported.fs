FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 54b: a feature definition beside an imported constant, enum, type, function or predicate.
// WHY: a feature definition is a constant (`export const x = defineFeature(...)`), and the rule
//      exempted it: the registry said so from two corpus studios whose `extendSurface` and
//      `measureDistance` definitions Onshape leaves alone (checks 54e-54f show why: at the version
//      of their import the std had neither name). Whether Onshape marks a feature definition beside
//      a name the import has was never observed.
// OBSERVE: per feature: colour, text, at which line and column; "Unused declaration" or not.
// LINTER: `duplicate-imported-top-level` (error) on the five `export const` lines; nothing else
//         (an exported declaration is not reported unused).
// DECISION: red "Duplicate top level symbol name 'X'" at the name of each of the five (parser
//           3149, 2026-12-21), whatever the kind of the import, and no "Unused declaration" for an
//           exported one. The exemption is withdrawn.

annotation { "Feature Type Name" : "Second" }
export const second = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        return;
    });           // [A] beside an imported constant

annotation { "Feature Type Name" : "Compare" }
export const CompareType = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        return;
    });       // [B] beside an imported enum

annotation { "Feature Type Name" : "Cone" }
export const Cone = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        return;
    });                // [C] beside an imported type

annotation { "Feature Type Name" : "Fit spline" }
export const skFitSpline = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        return;
    });    // [D] beside an imported function

annotation { "Feature Type Name" : "Tolerant equals" }
export const tolerantEquals = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        return;
    }); // [E] beside an imported predicate
