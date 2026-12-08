FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 23d: a Query parameter without a "Filter" whose UI hint is written as a string.
// WHY: checks 23 and 20e saw "Missing filter and no ALWAYS_HIDDEN UI hint" for a Query parameter
//      without a "Filter"; the hint was `UIHint.ALWAYS_HIDDEN` or absent. The std library writes
//      hints as strings too (`"UIHint" : "ALWAYS_HIDDEN"`; a copy of extrudeVertex in the corpus),
//      and onshape-case 07 saw string hints accepted and "Can not convert OPPOSITE_DIRECTON to
//      UIHint" for a misspelled one, so Onshape converts strings. Whether the string form of
//      ALWAYS_HIDDEN satisfies this rule was not observed. Neither was a Query parameter that has
//      a "Filter" with an unknown or a constant hint: is "Can not convert X to UIHint" shown then?
// OBSERVE: per line: colour, text; "Nonconforming" per feature.
// LINTER: the same, as errors (yellow in Onshape, but the feature is hidden): `query-parameter-missing-filter`
//         "definition.<p>: Missing filter and no ALWAYS_HIDDEN UI hint" for a Query parameter whose hint is a string
//         other than "ALWAYS_HIDDEN", a constant, or absent ([D] [E] [F] [H]); `uihint-form` "definition.<p>: Can not
//         convert X to UIHint" on the specification line for a hint that converts to nothing ([J] [K]).
// DECISION: a literal string "ALWAYS_HIDDEN" (alone, in an array, mixed with enum members) satisfies the filter rule;
//           a constant holding it does not; `uihint-form` stands on the specification line when the filter check
//           passes.

const HIDDEN_23D = "ALWAYS_HIDDEN";

annotation { "Feature Type Name" : "ZZ chk23da string" }
export const chk23da = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "A", "UIHint" : "ALWAYS_HIDDEN" }
        definition.a is Query;                                   // [A]
    }
    {
        println(definition.a);
    });

annotation { "Feature Type Name" : "ZZ chk23db array of one string" }
export const chk23db = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "B", "UIHint" : ["ALWAYS_HIDDEN"] }
        definition.b is Query;                                   // [B]
    }
    {
        println(definition.b);
    });

annotation { "Feature Type Name" : "ZZ chk23dc array with another hint" }
export const chk23dc = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "C", "UIHint" : ["ALWAYS_HIDDEN", "DISPLAY_SHORT"] }
        definition.c is Query;                                   // [C]
    }
    {
        println(definition.c);
    });

annotation { "Feature Type Name" : "ZZ chk23dd another hint, string" }
export const chk23dd = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "D", "UIHint" : "DISPLAY_SHORT" }
        definition.d is Query;                                   // [D]
    }
    {
        println(definition.d);
    });

annotation { "Feature Type Name" : "ZZ chk23de unknown string" }
export const chk23de = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "E", "UIHint" : "NOPE" }
        definition.e is Query;                                   // [E]
    }
    {
        println(definition.e);
    });

annotation { "Feature Type Name" : "ZZ chk23df lower case" }
export const chk23df = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "F", "UIHint" : "always_hidden" }
        definition.f is Query;                                   // [F]
    }
    {
        println(definition.f);
    });

annotation { "Feature Type Name" : "ZZ chk23dg enum member, control" }
export const chk23dg = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "G", "UIHint" : UIHint.ALWAYS_HIDDEN }
        definition.g is Query;                                   // [G] control (check 23)
    }
    {
        println(definition.g);
    });

annotation { "Feature Type Name" : "ZZ chk23dh constant string" }
export const chk23dh = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "H", "UIHint" : HIDDEN_23D }
        definition.h is Query;                                   // [H]
    }
    {
        println(definition.h);
    });

annotation { "Feature Type Name" : "ZZ chk23di enum with a string, control" }
export const chk23di = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "I", "UIHint" : [UIHint.ALWAYS_HIDDEN, "DISPLAY_SHORT"] }
        definition.i is Query;                                   // [I] control
    }
    {
        println(definition.i);
    });

annotation { "Feature Type Name" : "ZZ chk23dk unknown string, with a filter" }
export const chk23dk = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "K", "Filter" : EntityType.VERTEX, "UIHint" : "NOPE" }
        definition.k is Query;                                   // [K]
    }
    {
        println(definition.k);
    });

annotation { "Feature Type Name" : "ZZ chk23dl constant string, with a filter" }
export const chk23dl = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "L", "Filter" : EntityType.VERTEX, "UIHint" : HIDDEN_23D }
        definition.l is Query;                                   // [L]
    }
    {
        println(definition.l);
    });

annotation { "Feature Type Name" : "ZZ chk23dj misspelled string, boolean, control" }
export const chk23dj = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "J", "UIHint" : "OPPOSITE_DIRECTON" }
        definition.j is boolean;                                 // [J] control (onshape-case 07 [D])
    }
    {
        println(definition.j);
    });
