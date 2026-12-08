FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");

// CHECK 24b: the colour of an unknown name in the contexts check 24 left open.
// WHY: check 24 showed red where code runs at module load (top-level constant initializers, the default
//      map of a feature) and yellow inside function and feature bodies. Open: an annotation value, a
//      lambda body, a callee and an argument in a feature precondition, the pipe syntax, an invalid
//      enum member in a function body, a name inside a function that is called at module level, and
//      whether Onshape ever suggests a near miss (the linter appends "Did you mean `X`?").
// OBSERVE: per line: colour, text; "Nonconforming" per feature.
// DECISION CRITERIA: `unknown-identifier` / `unknown-enum-member` are errors exactly in the contexts that are red
//                    here; the near-miss hint stays (as `linter_text`) or goes.
// LINTER: the same: warnings as Onshape's yellow for the annotation value ([A]), the unknown callee and argument
//         inside a precondition ([B] [C]), the lambda body ([D]), the pipe syntax ([F]) and the function called at
//         module level ([H]); errors as Onshape's red for the precondition's own failures ([B] [C]) and for the near
//         miss at module level ([J]); `unknown-enum-member` "Invalid enum access: BoundingType.SYMMETRIC" (warning)
//         in a function body ([G]) is the linter's own, Onshape shows no marker there. Onshape suggests nothing for
//         `NEAR__TOP`, and the linter does not either.
// DECISION: `unknown-enum-member` is reported where Onshape marks it (a feature body, a precondition, a lambda) and
//           as a convention elsewhere.

annotation { "Feature Type Name" : "ZZ chk24b", "Description" : "d" ~ missingInAnn }
export const chk24b = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Count" }
        isInteger(definition.count, { (unitless) : [1, 2, 3] } as IntegerBoundSpec);
        annotation { "Name" : "Flag" }
        missingPredicate(definition.flag);             // [B] unknown callee in a precondition
        isReal(definition.ratio, missingBounds);       // [C] unknown argument in a precondition
    }
    {
        println(definition.count);
    }, { count : 2 });

export const LAMBDA_TOP = function(x) { return missingInLambda; };    // [D] a lambda body at module level
export const CALLS_LAMBDA = LAMBDA_TOP(1);                            // [E] module-level call of that lambda

function inPipe()
{
    var p = missingPipeSource->missingPipeFn(1);        // [F] pipe: unknown receiver, unknown callee
    println(p);
}
export function exposesPipe() { println(inPipe()); }

function inEnumMiss()
{
    return BoundingType.SYMMETRIC;                      // [G] invalid enum member in a function body
}
export function exposesEnumMiss() { println(inEnumMiss()); }

function hiddenMiss()
{
    return missingHidden;                              // [H] inside a function that is called at module level
}
export const CALLS_HIDDEN = hiddenMiss();              // [I]

export const NEAR_TOP = 1;
export const NEAR_TOP_USER = NEAR__TOP;                // [J] near miss at module level

function nearInBody()
{
    return NEAR__TOP;                                  // [K] near miss in a function body
}
export function exposesNear() { println(nearInBody()); }
