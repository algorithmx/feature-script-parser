FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");
import(path : "onshape/std/vector.fs", version : "3132.0");
Std24d::import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 24d: the colour at module level, and directly in a feature body, of rules whose evidence
//            came only from lambdas inside feature bodies.
// WHY: case 33 (invalid enum cast), case 14 (non-boolean operand) and check 15 [A] (a function name
//      as a type) were observed in lambdas; checks 24 and 24c showed module-level code red for
//      unknown names, unknown types and invalid enum access. Open: these three rules and a wrong
//      argument count of a known std function at module level; the same statements written directly
//      in a feature body.
// OBSERVE: per line: colour, text; "Nonconforming" per feature.
// DECISION CRITERIA: which rules take the module-level error colour follows this.
// LINTER: the same: errors (Onshape's red) at module level for `call-arity`, `unknown-namespace`,
//         `unknown-std-symbol` and `expected-type-declaration`; warnings (Onshape's yellow) for the non-boolean
//         operand and, in a feature body, for `call-arity` and `expected-type-declaration`; `invalid-enum-cast`
//         (warning) at module level and in a feature body is the linter's own.
// DECISION: the severity by context follows this: an error at module level, the rule's severity in a body.

export enum Mode24d { optionA, optionB }

export const CAST_TOP_24D = "NOPE" as Mode24d;                 // [A] invalid enum cast at module level
export const CAST_OK_24D = "optionA" as Mode24d;               // [B] control
export const COND_TOP_24D = 1 && true;                         // [C] non-boolean operand
export const ARITY_TOP_24D = cross(1);                          // [D] known std function, wrong argument count
export const NS_TOP_24D = Missing24d::thing();                 // [E] undeclared namespace
export const STDNS_TOP_24D = Std24d::noSuchStdFunction();      // [F] unknown symbol through a std namespace
const V_TOP_24D = 5 is vector;                                 // [G] a function name as a type
export const USES_V_TOP_24D = V_TOP_24D;

annotation { "Feature Type Name" : "ZZ chk24d" }
export const chk24d = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        var c = "NOPE" as Mode24d;                             // [H] invalid enum cast in a feature body
        if (1 && true)                                         // [I] non-boolean operand in a feature body
            println("i");
        var v is vector = vector(0, 1) * inch;                 // [J]
        var w = cross(1);                                       // [K] wrong argument count in a feature body
        println(c ~ v ~ w ~ definition.flag);
    });
