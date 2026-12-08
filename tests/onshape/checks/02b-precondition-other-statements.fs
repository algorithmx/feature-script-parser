FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 02b: the statements a feature precondition can hold other than parameter specifications.
// WHY: check 02 settled variable declarations and assignments ("Unexpected statement type (...)",
//      feature hidden). For every other non-spec statement the linter has
//      `precondition-unrecognized-statement` (info), whose Onshape evidence is "not verified".
// (A `break;` statement is not among them: Onshape answers it with a red error that suppresses every
// other semantic notice in the file — check 02d.)
// OBSERVE: per line: colour, text; "Nonconforming" per feature.
// DECISION CRITERIA: the severity and wording of precondition-unrecognized-statement follow this.
// LINTER: the same, as errors (yellow in Onshape, but the feature is hidden), at the statement or the call:
//         `precondition-unexpected-statement` "Unexpected statement type (try)", "(loop)", "(throw)";
//         `precondition-unrecognized-statement` "Unexpected expression type (string)", "(box reference)";
//         `precondition-no-matching-predicate` "No matching predicate declaration for println", "for size"; and the
//         summary.
// DECISION: the three rules report exactly these statements and calls, in Onshape's words.

annotation { "Feature Type Name" : "ZZ chk02ba string literal" }
export const chk02ba = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
        "literal";   // [A]
    }
    {
        println(definition.flag);
    });

annotation { "Feature Type Name" : "ZZ chk02bb try" }
export const chk02bb = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
        try silent { println("b"); }   // [B]
    }
    {
        println(definition.flag);
    });

annotation { "Feature Type Name" : "ZZ chk02bc while" }
export const chk02bc = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
        while (false) { println("c"); }   // [C]
    }
    {
        println(definition.flag);
    });

annotation { "Feature Type Name" : "ZZ chk02bd throw" }
export const chk02bd = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
        throw "d";   // [D]
    }
    {
        println(definition.flag);
    });

annotation { "Feature Type Name" : "ZZ chk02bf if" }
export const chk02bf = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
        if (definition.flag) { println("f"); }   // [F]
    }
    {
        println(definition.flag);
    });

annotation { "Feature Type Name" : "ZZ chk02bg C-style for" }
export const chk02bg = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
        for (var i = 0; i < 2; i += 1) { println("g"); }   // [G]
    }
    {
        println(definition.flag);
    });

annotation { "Feature Type Name" : "ZZ chk02bh nested block" }
export const chk02bh = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
        { println("h"); }   // [H]
    }
    {
        println(definition.flag);
    });

annotation { "Feature Type Name" : "ZZ chk02bi parameter reference" }
export const chk02bi = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
        definition.pI;   // [I]
    }
    {
        println(definition.flag);
    });

annotation { "Feature Type Name" : "ZZ chk02bj std function call" }
export const chk02bj = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
        size(definition.pJ);   // [J]
    }
    {
        println(definition.flag);
    });

annotation { "Feature Type Name" : "ZZ chk02bm println (control, case 41 [C])" }
export const chk02bm = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
        println("m");   // [M]
    }
    {
        println(definition.flag);
    });
