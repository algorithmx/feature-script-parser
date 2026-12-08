FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 18c: assignment targets check 18 and 18b left open.
// WHY: 18b showed a std type name answered with two notices and a member of a constant box refused.
//      Open: a type of this module, an exported constant, a std enum name, a member of a VARIABLE
//      box, an element of a constant array, a member of a variable map, and a member of the
//      parameter map.
// OBSERVE: per line: colour, text; "Nonconforming" per feature.
// DECISION CRITERIA: the target kinds of assign-to-constant / unknown-identifier / assign-to-type follow this.
// LINTER: the same, warnings as Onshape's yellow: `unknown-identifier` "Variable Wrap18c not found." and
//         `assign-to-type` "Expected constant or enum: Wrap18c" for an unknown name with a capital ([A]);
//         `assign-to-constant` "Cannot assign to constant X." ([B]) and "Cannot assign to enum EntityType." ([C]);
//         nothing for a box variable, a const, a map variable or a definition field ([D]-[G]).
// DECISION: `assign-to-constant` and `assign-to-type` keep Onshape's wording and colour for these targets.

predicate isWrap18c(value)
{
    value is map;
}
export type Wrap18c typecheck isWrap18c;
export const K18C = 5;

annotation { "Feature Type Name" : "ZZ chk18ca user type name" }
export const chk18ca = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        Wrap18c = 1;                                            // [A]
        println(definition.flag);
    });

annotation { "Feature Type Name" : "ZZ chk18cb exported constant" }
export const chk18cb = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        K18C = 6;                                               // [B]
        println(definition.flag ~ K18C);
    });

annotation { "Feature Type Name" : "ZZ chk18cc std enum name" }
export const chk18cc = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        EntityType = 1;                                         // [C]
        println(definition.flag);
    });

annotation { "Feature Type Name" : "ZZ chk18cd member of a variable box" }
export const chk18cd = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        var b18c = new box(1);                                  // [D]
        b18c.value = 2;
        println(b18c.value);
    });

annotation { "Feature Type Name" : "ZZ chk18ce element of a constant array" }
export const chk18ce = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        const a18c = [1];                                       // [E]
        a18c[0] = 2;
        println(a18c[0]);
    });

annotation { "Feature Type Name" : "ZZ chk18cf member of a variable map" }
export const chk18cf = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        var m18c = { "k" : 1 };                                 // [F]
        m18c.k = 2;
        println(m18c.k);
    });

annotation { "Feature Type Name" : "ZZ chk18cg member of the parameter map" }
export const chk18cg = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        definition.flag = false;                                // [G]
        println(definition.flag);
    });
