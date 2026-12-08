FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");

// CHECK 43: a call with too few arguments when an argument's type is not known statically.
// WHY: case 31 [B] (`opExtrude(c, makeId("x"))`, `c` an untyped lambda parameter) showed no static marker while [A]
//      and [C] of the same case did; the linter reports `call-arity` for all three, and check 21b showed Onshape's
//      static marker for `skPoint(sketch, 1, {...})`. Is the untyped argument what keeps Onshape from marking the
//      call, or the kind of std symbol? Every op of geomOperations.fs is an `export const opX = function(...)` (64),
//      none an `export function`; [K] is another such const (a `defineFeature` one), [M] a `function`-declared std
//      symbol with a wrong arity; [L]-[O] take the argument, the statement form and the callee's origin one at a
//      time.
// OBSERVE: per line: colour, text; the "Unused declaration" list (twoArgs43, whose only call [O] has a wrong arity,
//      against threeArgs43 [Q]).
// LINTER: `unused-declaration` for the four functions nothing calls (untypedCtx43, typedCtx43, typedQuery43,
//         untypedQuery43); `call-arity` (warning) for every call of opExtrude with 1, 2 and 4 arguments ([A] [B] [E]
//         [F] [G] [L] [N]), for opBoolean [J] and fCylinder [K], and for skPoint [M] and twoArgs43 [O] as Onshape;
//         `call-argument-type` (warning) for qEverything(q) with q a Query [C]; nothing for [D] (q untyped), [H]
//         (isLength(context)), [I] and [P], beside three `missing-definition-field` infos at [P].
// DECISION: the kind of std symbol decides, not the argument's type: Onshape has no static arity marker for a call of
//           a `const` function literal, whatever the arguments and the context; `export function` declarations
//           (skPoint) and functions of the module are marked. The findings on the const literals are beyond Onshape
//           static (the call throws at run time: case 31 [B]); the linter keeps them. Onshape also marks twoArgs43
//           unused, whose only reference is [O], a call with a wrong arity (reported there), and does not mark
//           threeArgs43 [Q], whose only call has the right arity: the linter counts both calls as uses and shows
//           nothing for twoArgs43, an Onshape-only warning left as it is.

function twoArgs43(a, b) { return a + b; }

function threeArgs43(a, b, c) { return a + b + c; }

function untypedCtx43(c)
{
    return opExtrude(c, makeId("x"));                // [A] case 31 [B]: untyped parameter, two arguments
}

function typedCtx43(context is Context)
{
    return opExtrude(context, makeId("x"));          // [B] typed, two arguments, in a function body
}

function typedQuery43(q is Query)
{
    return qEverything(q);                           // [C] a typed std function with a wrong argument type
}

function untypedQuery43(q)
{
    return qEverything(q);                           // [D] the same through an untyped parameter
}

annotation { "Feature Type Name" : "ZZ chk43" }
export const chk43 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        var a = opExtrude(context, makeId("x"));      // [E] typed, two arguments, in a feature body
        var b = opExtrude(context);                   // [F] one argument
        var c = opExtrude(context, makeId("x"), {}, 4);   // [G] four arguments
        var d = isLength(context);                    // [H] a std predicate with a wrong argument type
        var e = makeId("x");                          // [I] control
        var f = opBoolean(context, makeId("x"));       // [J] another `const` function literal, two arguments
        var g = fCylinder(context, makeId("x"));       // [K] a `defineFeature` const of primitives.fs: a const function literal too
        println(a ~ b ~ c ~ d ~ e ~ f ~ g);
        opExtrude(context, makeId("x"));             // [L] a bare statement
        skPoint(context, "p");                       // [M] a `function`-declared std symbol, `context` as the argument
        var n = opExtrude(makeId("c"), makeId("x")); // [N] two arguments, neither a context
        var o = twoArgs43(1);                        // [O] a function of this module, one argument
        var p = opExtrude(context, id, {});          // [P] control: the right arity
        println(n ~ o ~ p);
        var q = threeArgs43(1, 2, 3);                // [Q] control: the only call of a local function, right arity
        println(q);
    });
