FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 04b: variable declarations and assignments in the precondition of an ordinary function.
// WHY: case 04 settled a predicate body (red "Variable declarations are not allowed within
//      predicates or preconditions." / "... Assignment statements ...", the latter also in check 03
//      for a feature precondition) and check 03 a C-style `for` header of a function precondition
//      (silent, works). Whether Onshape reports a `var` or an assignment in a function precondition
//      itself, and in what colour, is recorded as "unverified" for `predicate-declaration` and
//      `predicate-side-effect`.
// OBSERVE: per line: colour, text.
// DECISION CRITERIA: the two rules report in function preconditions what is red here, and only that.
// LINTER: the same, as errors (Onshape's red): `predicate-declaration` "Variable declarations are not allowed within
//         predicates or preconditions." and `predicate-side-effect` "Assignment statements are not allowed within
//         predicates or preconditions."
// DECISION: the two rules report in a function precondition what is red here, and nothing else (check 03).

function withVarPre(x)
    precondition
    {
        var v04b = 1;                                           // [A] variable declaration
        v04b is number;
    }
    { return x; }
export function exposesVarPre() { return withVarPre(1); }

function withAssignPre(x)
    precondition
    {
        x = 2;                                                  // [B] assignment to a parameter
    }
    { return x; }
export function exposesAssignPre() { return withAssignPre(1); }

function withConstPre(x)
    precondition
    {
        const c04b = 1;                                         // [C] control (check 03 [A]: silent)
        c04b is number;
    }
    { return x; }
export function exposesConstPre() { return withConstPre(1); }

function withForPre(x)
    precondition
    {
        for (var i = 0; i < 3; i += 1)                          // [D] control (check 03 [B]: silent)
            println("d");
    }
    { return x; }
export function exposesForPre() { return withForPre(1); }

function withForInPre(x)
    precondition
    {
        for (var e in [1, 2])                                   // [E] for-in loop variable
            println("e");
    }
    { return x; }
export function exposesForInPre() { return withForInPre(1); }
