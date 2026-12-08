FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 28b: where the info "Variable x set but not used" sits.
// WHY: onshape-cases 28 [D] recorded it at the start of the line of a one-line function (12:1;
//      columns were not exact then), and the linter reports it at the variable's name. Check 40b
//      [B] saw it at the opening brace of the block that declares the variable (30:5), not at
//      the name (33:13).
// OBSERVE: per line: the column of the info, for every kind of scope: a named function ([A] [B]
//      [E] [Z] [AB]), a function literal, local or at top level ([T] [V] [W] [AC] [AG] [AA] [AD]
//      [AE] [AF] [AH] [AI]), a feature body ([X] [Y]), a nested block ([C]), if / else / while
//      bodies ([D] [L] [R] [N]), a `for`, its init variable and its body ([F] [G] [U]), try and
//      catch with the exception variable ([P] [Q]), a feature precondition ([K]), a `const` ([H]).
// LINTER: the same: `unused-variable` at the scope's block -- the declaration of a named function; the `{` of a
//         block, of a precondition, of a function literal's body; the `for` of a loop, its init variable included;
//         the `try` of a catch, its exception variable included; nothing for a `const` ([H]).
// DECISION: moved from the variable's name to Onshape's position; an unused exception parameter and an unused
//           for-init variable are reported too, an unused `const` is not.

export function chk28ba()
{
    var a28 = 1;                                             // [A] function body, own line
    return 0;
}

export function chk28bb() { var b28 = 2; return 0; }         // [B] one-line function

export function chk28bc()
{
    {
        var c28 = 3;                                         // [C] nested block, own line
    }
    return 0;
}

export function chk28bd()
{
    if (true) { var d28 = 4; }                               // [D] block on the line of its statement
    var e28 = 5;                                             // [E] after it, in the function body
    return 0;
}

export function chk28be()
{
    for (var f28 = 0; f28 < 3; f28 += 1) { var g28 = 6; }    // [F] [G]
    return 0;
}

export function chk28bf()
{
    const h28 = 7;                                           // [H] constant
    return 0;
}

export function chk28bg()
{
    var i28 = 8;
    var j28 = 9;                                             // [I] [J] two in one block
    return 0;
}

annotation { "Feature Type Name" : "ZZ chk28bh" }
export const chk28bh = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        var k28 = 1;                                         // [K] feature precondition
        annotation { "Name" : "K" }
        isLength(definition.k, { (meter) : [0, 1, 2] } as LengthBoundSpec);
    }
    {
    });

export function chk28bi()
{
    if (true)
    {
        var l28 = 1;                                         // [L] block under its statement, own line
    }
    return 0;
}

export function chk28bj()
{
    var m28 = 1;
    println("x");
    return 0;                                                // [M] not last in the block
}

export function chk28bn(n is number)
{
    while (n > 0) { var n28 = 1; n -= 1; }                  // [N] while body
    return 0;
}

export function chk28bp()
{
    try { var p28 = 1; } catch (e28) { var q28 = 2; }       // [P] [Q] try and catch bodies
    return 0;
}

export function chk28br()
{
    if (false) { println("a"); } else { var r28 = 1; }      // [R] else body
    return 0;
}

export function chk28bt(arr is array)
{
    return mapArray(arr, function(e)
    {
        var t28 = 1;                                         // [T] function literal body
        return e;
    });
}

export function chk28bu(arr is array)
{
    for (var u28 = 0; size(arr) > 0; ) { break; }            // [U] for-init declaration
    return 0;
}

export function chk28bv()
{
    var f28 = function()
    {
        var v28 = 1;                                         // [V] literal in a local declaration
        return 1;
    };
    return f28;
}

export function chk28bw(arr is array)
{
    mapArray(arr, function(e)
    {
        var w28 = 1;                                         // [W] literal in an expression statement
        return e;
    });
    return 0;
}

annotation { "Feature Type Name" : "ZZ chk28bx" }
export const chk28bx = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "X" }
        isLength(definition.x, { (meter) : [0, 1, 2] } as LengthBoundSpec);
    }
    {
        var x28 = 1;                                         // [X] feature body, annotated constant
        println(definition.x);
    });

const chk28by = defineFeature(function(context is Context, id is Id, definition is map)
    {
        var y28 = 1;                                         // [Y] feature body, no annotation, not exported
        println("y");
    });

function chk28bz()
{
    var z28 = 1;                                             // [Z] not exported
    return 0;
}

export const chk28baa = function()
{
    var aa28 = 1;                                            // [AA] literal without precondition, top level
    return 1;
};

function chk28bab()
    precondition
    {
        true;
    }
    {
        var ab28 = 1;                                        // [AB] named function with a precondition, body
        return 0;
    }

export function chk28bac()
{
    var ac28f = function()
        precondition
        {
            true;
        }
        {
            var ac28 = 1;                                    // [AC] literal with a precondition, local
            return 1;
        };
    return ac28f;
}

function identity28(x) { return x; }

export const chk28bad = identity28(function()
{
    var ad28 = 1;                                            // [AD] top level, argument of a call
    return 1;
});

export const chk28bae = function()
{
    var ae28 = 1;                                            // [AE] top level, no return in the body
    println("ae");
};

export const chk28baf = identity28(function(context is Context, id is Id, definition is map)
{
    var af28 = 1;                                            // [AF] top level, argument, typed parameters
    return 1;
});

export function chk28bag()
{
    var ag28f = function()
    {
        var ag28 = 1;                                        // [AG] local, no return in the body
        println("ag");
    };
    return ag28f;
}

export const chk28bah = defineFeature(function()
{
    var ah28 = 1;                                            // [AH] top level, defineFeature, no annotation
    return 1;
});

function wrap28b(f is function) returns function { return f; }

annotation { "Feature Type Name" : "ZZ chk28bai" }
export const chk28bai = wrap28b(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "I" }
        isLength(definition.i, { (meter) : [0, 1, 2] } as LengthBoundSpec);
    }
    {
        var ai28 = 1;                                        // [AI] top level, local wrapper, annotated
        println(definition.i);
    });
