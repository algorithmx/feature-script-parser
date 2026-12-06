FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 29  operator-predicate-type-rules  (group STRUCT, mode S) =====
// QUESTION: Operator overload rules, and predicate/type rules (name clash with a predicate; typecheck naming a non-predicate; type without typecheck). Operators: needs a custom type; `<` must return boolean; arity; non-overloadable operator `==`. (If Onshape accepts [A] it may alter `+` in this studio; re-paste the next case.)
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 29 for what to observe.

export type C37Money typecheck isC37Money;
export predicate isC37Money(v) { v is map; }

export operator+(a is number, b is number) returns number     // [A] no custom type
{
    return a;
}

export operator<(a is C37Money, b is C37Money) returns number // [B] must return boolean
{
    return 1;
}

export operator*(a is C37Money) returns C37Money               // [C] unary * 
{
    return a;
}

export operator==(a is C37Money, b is C37Money) returns boolean   // [D] == not overloadable
{
    return true;
}

export operator-(a is C37Money) returns C37Money               // [E] control: unary minus
{
    return a;
}

export operator%(a is C37Money, b is number) returns C37Money  // [F] control
{
    return a;
}

export predicate c38same(x) { x is number; }                  // [G] predicate and function share the name c38same
export function c38same(x, y) { return x; }                    // [G] (the function)
function c38NotPred(v) { return true; }
export type C38Thing typecheck c38NotPred;                     // [H] typecheck must be a predicate
export type C38Untyped;                                        // [I] no typecheck
