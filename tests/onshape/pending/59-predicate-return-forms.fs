FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 59: where a `return` statement is refused: the forms of check 58b.
// WHY: check 58b recorded one form, a `return` with a value as a predicate's only statement, refused
//      red at the start of the statement: "Return statements are not allowed within predicates or
//      preconditions." The linter's rule `predicate-return` (2026-12-23) reads its other cases from
//      that wording and from the checks of its two siblings (04, 04b): the bare form, a `return`
//      under an `if`, the precondition of an ordinary function; a lambda or a function expression
//      written inside a predicate is read as any function's body, and a feature precondition keeps
//      the feature pass's notice. Each of those is a case here.
// OBSERVE: a red notice at the start of each refused statement with the wording of check 58b, and
//          whether the parser goes on to report the later cases or stops at the first; nothing at
//          [E], [F] and [G]; at [H] the notice for a `return` outside every function; at [I], a
//          feature precondition, either the red wording or yellow "Unexpected statement type
//          (return)" beside "Nonconforming feature function"; at [J], a precondition that calls a
//          predicate holding `return`, whether anything yellow stands beside the red error, and
//          whether the spec map without its tag in that predicate is accepted as it is in a
//          precondition itself (checks 16b [D], 16c [L]).
// LINTER: `predicate-return` at [A] [B] [C] [D]; nothing at [E] [F] [G]; `syntax-error` "expected a
//         declaration, found `return`" at [H]; at [I] `precondition-unexpected-statement`
//         "Unexpected statement type (return)" and `precondition-analysis-failed`; at [J]
//         `predicate-return` and `precondition-unexpected-statement` "Unexpected statement type
//         (return)" both at the predicate's `return`, a `call-argument-type` warning on the
//         `isLength` call there (its spec map has no tag: accepted in a precondition, warned at
//         inside a predicate the precondition calls), and no `precondition-analysis-failed`.
// DECISION: not yet observed: the session of 2026-12-23 found the browser signed out, and a
//           signed-out session stops the live work.

predicate zzValueOnly(x)                                     // [A] a `return` with a value, the recorded form
{
    return x > 0;
}

predicate zzBareReturn(x)                                    // [B] a bare `return`
{
    return;
}

predicate zzReturnInIf(x)                                    // [C] a `return` under an `if`
{
    if (x > 0)
    {
        return true;
    }
    false;
}

predicate zzDrawsThenReturns(x)                              // [D] a predicate that draws, then returns
{
    skLineSegment(x, "a", { "start" : vector(0, 0) * millimeter, "end" : vector(4, 4) * millimeter });
    return true;
}

const zzLambdaReturns = function(x)                          // [E] a function expression a constant holds
{
    return x > 0;
};

const zzArrowReturns = (x) =>                                 // [F] a lambda's block
{
    return x > 0;
};

function zzOuterReturns(x) returns boolean                   // [G] a function
{
    return x > 0;
}

return 1;                                                     // [H] outside every function

annotation { "Feature Type Name" : "ZZ chk59 return in a precondition" }   // [I] a feature precondition
export const chk59 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        isLength(definition.a, { (meter) : [0, 1, 2] });
        return;
    }
    {
    });

predicate zzCalledByPrecondition(definition is map)    // [J] a precondition calls a predicate holding `return`
{
    return isLength(definition.a, { (meter) : [0, 1, 2] });
}

annotation { "Feature Type Name" : "ZZ chk59 a precondition calls a predicate with return" }
export const chk59b = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        zzCalledByPrecondition(definition);
    }
    {
    });
