FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 02d: `break;` and `continue;` where no loop encloses them.
// WHY: a first form of check 02b held `break;` in a feature precondition; Onshape answered it with a
//      red "Statement 'break' is not inside a loop." and showed nothing else in the file (a red
//      error suppresses every semantic marker), so it is a rule of its own. The linter has no check
//      for it. The colour by context (module level red, body yellow: checks 24, 24d) is observed too.
// OBSERVE: per line: colour, text.
// DECISION CRITERIA: a `break`/`continue` outside a loop rule, with the severity seen here.
// LINTER: the same (`break-outside-loop`, errors: Onshape's red "Statement 'break' is not inside a loop." and
//         "Statement 'continue' is not inside a loop."); `unreachable-code` (info) is the linter's own, Onshape shows
//         nothing there.
// DECISION: the rule was added for this check: a `break` or a `continue` outside a loop is an error.

function inFunction()
{
    println("a");
    break;                                                      // [A] in a function body
}
export function exposesFunction() { return inFunction(); }

function inFunctionContinue()
{
    println("b");
    continue;                                                   // [B] in a function body
}
export function exposesContinue() { return inFunctionContinue(); }

function inLoop()
{
    for (var i in [1, 2])
    {
        if (i == 1)
            break;                                              // [C] control: inside a loop
        println("c");
    }
    return "ok";
}
export function exposesLoop() { return inLoop(); }

function insideLambdaInLoop()
{
    for (var i in [1, 2])
    {
        try silent (function() { break; println("d"); }());     // [D] a lambda inside the loop: is the loop enclosing?
    }
    return "ok";
}
export function exposesLambda() { return insideLambdaInLoop(); }
