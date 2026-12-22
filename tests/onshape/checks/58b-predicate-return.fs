FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 58b: `return` in a predicate's body.
// WHY: the third round's review saw a draft with `return` in predicates silent until the parse
//      error went (REVIEW.md). The linter's parser accepts the declaration without a word, and a
//      precondition that calls such a predicate reports "Unexpected statement type (return)" in
//      the predicate's body (Refactor_PLAN.md, the fifth round's carried-over points). The
//      editor's own notice was not on record.
// OBSERVE: the notice at the `return` line: its colour, text and position; whether any other
//          notice of the module is shown while the parse error stands.
// LINTER: clean: the parser accepts the statement.
// DECISION: Onshape: red "Return statements are not allowed within predicates or preconditions."
//           at the start of the statement: the third of the family (check 04, variable
//           declarations; check 04b, assignments). The linter's parser accepts the statement and
//           says nothing; the rule for it is carried over with this record.

predicate isFour(n)
{
    return n == 4;
}

export function tell(context is Context, value is number)
{
    println(isFour(value));
}
