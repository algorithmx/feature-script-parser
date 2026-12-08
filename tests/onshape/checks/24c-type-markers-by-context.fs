FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");

// CHECK 24c: which analyses Onshape runs in an ordinary function body.
// WHY: every earlier observation of a type-level marker was made inside a lambda in a feature body
//      (cases 14, 15, 33; check 11), and check 24b then found `BoundingType.SYMMETRIC` in a named
//      function body unmarked, while an unknown VARIABLE there is yellow (checks 24, 24b). Also open
//      from 24b: annotation values of a non-feature constant, of an enum and of a function, and a
//      name in a function precondition.
// OBSERVE: per line: colour, text; "Nonconforming" per feature.
// DECISION CRITERIA: the severity of unknown-enum-member, invalid-enum-cast, non-boolean-condition and
//                    expected-type-declaration by context follows this.
// LINTER: the same: `unknown-enum-member` as Onshape's yellow inside a lambda ([B1]) and in a feature body ([D1]), as
//         Onshape's red at module level ([C1]-[C3]); `non-boolean-condition`, `expected-type-declaration`,
//         `unknown-identifier` and `call-arity` warnings as Onshape's yellow; in an ordinary function body
//         ([A1]-[A4]) `unknown-enum-member` and `invalid-enum-cast` (warnings) are the linter's own, and
//         `invalid-enum-cast` ([C4]) at module level too: Onshape marks an invalid enum access there not, and an
//         invalid enum cast only inside a lambda (case 33 [C]).
// DECISION: `invalid-enum-cast` is reported where Onshape does and as a convention elsewhere; `unknown-enum-member`
//           as in check 24b.

export enum Mode24c { optionA, optionB }

function inFunction()
{
    var a = Mode24c.NOPE;                     // [A1] user enum, unknown member
    var b = EntityType.NOPE;                  // [A2] std enum, unknown member
    var c = BoundingType.SYMMETRIC;           // [A3] std enum, removed member (check 24b [G])
    var d = "NOPE" as Mode24c;                // [A4] invalid enum cast
    if (1 && true)                            // [A5] non-boolean operand
        println("x");
    var v is vector = vector(0, 1) * inch;    // [A6] a function name as a type
    return a ~ b ~ c ~ d ~ v;
}
export function exposesFunction() { return inFunction(); }

export const LAMBDA_24C = function()
{
    var a = Mode24c.NOPE;                     // [B1] lambda at module level
    return a;
};

export const M_USER_24C = Mode24c.NOPE;       // [C1] at module level: user enum, unknown member
export const M_STD_24C = EntityType.NOPE;     // [C2] std enum, unknown member
export const M_REMOVED_24C = BoundingType.SYMMETRIC;    // [C3] std enum, removed member
export const M_CAST_24C = "NOPE" as Mode24c;  // [C4] invalid enum cast

annotation { "Feature Type Name" : "ZZ chk24c" }
export const chk24c = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        var a = Mode24c.NOPE;                 // [D1] directly in a feature body
        println(a ~ definition.flag);
    });

annotation { "Name" : "n" ~ missingInPlainAnn }
export const PLAIN_ANN_24C = 1;               // [E1] annotation value of a non-feature constant

annotation { "Name" : missingInEnumAnn }
export enum Tag24c { optionA, optionB }       // [E2] annotation value of an enum

annotation { "Description" : missingInFnAnn }
export function annotatedFn24c() { return 1; }          // [E3] annotation value of a function

function withPrecondition(x)
    precondition
    {
        isReal(missingInPrecondition);        // [E4] name in a function precondition
    }
    { return x; }
export function exposesPrecondition() { return withPrecondition(1); }
