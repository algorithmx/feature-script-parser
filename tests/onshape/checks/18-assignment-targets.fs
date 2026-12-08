FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 18: what Onshape says, statically, for assignment TARGETS that are not variables.
// WHY: v5 (REVIEW.md 3) made an undeclared bare target an `unknown-identifier` even in files with unresolved imports
//      ("an import cannot provide a variable"), and a std or resolved-import constant/function/predicate target an
//      `assign-to-constant`. Neither was observed in Onshape; case 28 [C] only showed a module constant
//      ("Cannot assign to constant c."). The wording, the colour (and so the severity) and whether a feature with such
//      a statement in its body is hidden are open.
// LINTER (v5): [A] [B] warning unknown-identifier "Variable plainTarget not found." / "Variable compoundTarget not
//      found."; [C1] [C2] [C3] [F] warning assign-to-constant "Cannot assign to constant <name>."; [G] nothing.
// OBSERVE: per feature: marker line:column, colour, text; whether the feature is offered.
// DECISION CRITERIA: severity and wording of both rules follow the colour and text seen here.
// LINTER: the same, warnings as Onshape's yellow: `unknown-identifier` "Variable X not found." for an undeclared
//         target ([A] [B]) and for a std predicate ([C1]) or a builtin ([C3]) as a target; `assign-to-constant`
//         "Cannot assign to constant X." for a std constant ([C2]) and a constant of the module ([F]); [G] clean.
// DECISION: `assign-to-constant` is a warning (Onshape's yellow; it throws at run time); a std predicate or a builtin
//           as an assignment target is `unknown-identifier`, in Onshape's words.

export const K18 = 5;

annotation { "Feature Type Name" : "ZZ chk18a plain target" }
export const chk18a = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        plainTarget = 1;                                         // [A] bare target, declared nowhere
        println(definition.flag);
    });

annotation { "Feature Type Name" : "ZZ chk18b compound target" }
export const chk18b = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        compoundTarget += 1;                                     // [B] compound assignment, declared nowhere
        println(definition.flag);
    });

annotation { "Feature Type Name" : "ZZ chk18c1 std function target" }
export const chk18c1 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        isInteger = 1;                                           // [C1] a std function (valueBounds.fs)
        println(definition.flag);
    });

annotation { "Feature Type Name" : "ZZ chk18c2 std constant target" }
export const chk18c2 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        LENGTH_BOUNDS = 1;                                       // [C2] a std constant (valueBounds.fs)
        println(definition.flag);
    });

annotation { "Feature Type Name" : "ZZ chk18c3 builtin target" }
export const chk18c3 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        size = 1;                                                // [C3] a builtin function
        println(definition.flag);
    });

annotation { "Feature Type Name" : "ZZ chk18f module constant" }
export const chk18f = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        K18 = 6;                                                 // [F] a constant of this module (case 28 [C])
        println(definition.flag ~ K18);
    });

annotation { "Feature Type Name" : "ZZ chk18g control" }
export const chk18g = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        var ok = 1;                                              // [G] control: a declared variable
        ok = 2;
        println(definition.flag ~ ok);
    });
