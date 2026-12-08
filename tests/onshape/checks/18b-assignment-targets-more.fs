FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 18b: assignment targets check 18 left open.
// WHY: check 18 saw a module constant and a std constant answered with "Cannot assign to constant X."
//      and a std function and a builtin with "Variable X not found.". Open: a function and a predicate
//      of this module, a std predicate, an enum name, a std type name, a unit constant, a parameter of
//      the enclosing function, a compound assignment to a constant, a local constant, a member of a
//      constant, and a member of a constant box (variables.html allows changing a box's value).
// OBSERVE: per line: colour, text; "Nonconforming" per feature.
// DECISION CRITERIA: which targets are `assign-to-constant` and which are `unknown-identifier` follows this.
// LINTER: the same, warnings as Onshape's yellow: `unknown-identifier` "Variable X not found." for an undeclared
//         target and for a std predicate ([A]-[C] [K]); `assign-to-constant` "Cannot assign to constant X." ([F] [G]
//         [H] [L]) and "Cannot assign to enum X." ([D]); `assign-to-type` "Expected constant or enum: Vector" ([K]).
// DECISION: `assign-to-constant` and `assign-to-type` keep Onshape's wording and colour for these targets.

export const K18B = 5;

export function localFn18b() { return 1; }
export predicate localPred18b(value) { value is number; }
export enum Mode18b { option1, option2 }

annotation { "Feature Type Name" : "ZZ chk18ba module function" }
export const chk18ba = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        localFn18b = 1;                                          // [A]
        println(definition.flag);
    });

annotation { "Feature Type Name" : "ZZ chk18bb module predicate" }
export const chk18bb = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        localPred18b = 1;                                        // [B]
        println(definition.flag);
    });

annotation { "Feature Type Name" : "ZZ chk18bc std predicate" }
export const chk18bc = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        isLength = 1;                                            // [C]
        println(definition.flag);
    });

annotation { "Feature Type Name" : "ZZ chk18bd enum name" }
export const chk18bd = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        Mode18b = 1;                                             // [D]
        println(definition.flag);
    });

annotation { "Feature Type Name" : "ZZ chk18be parameter" }
export const chk18be = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        definition = 1;                                          // [E]
        println("e");
    });

annotation { "Feature Type Name" : "ZZ chk18bf compound to constant" }
export const chk18bf = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        K18B += 1;                                               // [F]
        println(definition.flag ~ K18B);
    });

annotation { "Feature Type Name" : "ZZ chk18bg local constant" }
export const chk18bg = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        const c18b = 1;                                          // [G]
        c18b = 2;
        println(c18b);
    });

annotation { "Feature Type Name" : "ZZ chk18bh member of a constant box" }
export const chk18bh = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        const bx18b = new box(1);                                // [H]
        bx18b.value = 2;
        println(bx18b.value);
    });

annotation { "Feature Type Name" : "ZZ chk18bi control" }
export const chk18bi = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        var v18b = 1;                                            // [I] control: a declared variable
        v18b += 1;
        println(v18b);
    });

annotation { "Feature Type Name" : "ZZ chk18bj member of a constant" }
export const chk18bj = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        K18B.value = 1;                                          // [J]
        println(definition.flag);
    });

annotation { "Feature Type Name" : "ZZ chk18bk std type name" }
export const chk18bk = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        Vector = 1;                                              // [K]
        println(definition.flag);
    });

annotation { "Feature Type Name" : "ZZ chk18bl std unit constant" }
export const chk18bl = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        meter = 1;                                               // [L]
        println(definition.flag);
    });
