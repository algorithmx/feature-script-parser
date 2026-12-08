FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 02: var declaration / assignment statements INSIDE A FEATURE PRECONDITION (case 04 only covered free predicates).
// WHY: linter baseline gives predicate-declaration / predicate-side-effect WARNINGS; Onshape case 04 showed RED errors for predicates.
//      std features (sectionpart.fs: `var queries = keys(...)` inside an `if` in a feature precondition) do this and ship.
// LINTER (baseline): warning predicate-declaration (A), warning predicate-side-effect (B), info precondition-unrecognized-statement.
// OBSERVE per feature: marker text/colour/line, whether "ZZ chk02a/b" is offered in the Part Studio feature list (Alt+C), regeneration result.
// DECISION CRITERIA: if RED/hidden -> raise both rules to error for features; if no marker and features work -> relax
//                    to info.
// LINTER: the same, as errors (yellow in Onshape, but both features are hidden): `precondition-unexpected-statement`
//         "Unexpected statement type (variable declaration)" or "(assignment)", and the summary; an `unused-variable`
//         (info) for the variable of [A].
// DECISION: raised to errors for feature preconditions: the features do not work (they are hidden).
annotation { "Feature Type Name" : "ZZ chk02a var" }
export const chk02a = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        var local = 1;                                  // [A]
        annotation { "Name" : "Depth", "UIHint" : UIHint.ALWAYS_HIDDEN }
        isLength(definition.depth, LENGTH_BOUNDS);
    }
    {
    });

annotation { "Feature Type Name" : "ZZ chk02b assign" }
export const chk02b = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        definition.extra = 1;                           // [B]
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
    });
