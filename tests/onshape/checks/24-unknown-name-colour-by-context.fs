FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");

// CHECK 24: the colour of "Variable X not found." and "Function X with N argument(s) not found" by context.
// WHY: checks 11 and 19 show both as yellow inside feature bodies; the version searches of check 20 showed the same
//      messages red at module level (the initializer of a top-level constant). The linter reports every unknown name
//      as a warning.
// OBSERVE: colour and text per line; whether "ZZ chk24" is offered.
// DECISION CRITERIA: the severity of `unknown-identifier` follows the context where Onshape changes colour.
// LINTER: the same: `unknown-identifier` errors (Onshape's red) at module level and in a feature's default map ([A]
//         [B] [C] [G]), warnings (Onshape's yellow) in a function body and in a feature body ([D] [E] [F]);
//         `unused-declaration` (warning, "Unused declaration: PRIVATE_TOP") in Onshape's words.
// DECISION: the severity of `unknown-identifier` follows the context.

export const AT_TOP = missingTop;                      // [A] exported top-level constant initializer
const PRIVATE_TOP = missingPrivate;                    // [B] non-exported top-level constant initializer
export const CALL_TOP = missingCallTop(1);             // [C] unknown callee, top level

function inFunction()
{
    return missingInFunction;                          // [D] inside a function body
}
export function usesIt()
{
    return inFunction();
}

annotation { "Feature Type Name" : "ZZ chk24" }
export const chk24 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        println(missingInFeature);                     // [E] inside a feature body
        println(missingCalleeInFeature(1));            // [F] unknown callee, inside a feature body
    }, { flag : missingInDefault });                   // [G] in the feature's default map
