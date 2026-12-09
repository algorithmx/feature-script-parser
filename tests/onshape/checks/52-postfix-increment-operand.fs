FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");

// CHECK 52: the postfix `++` on an operand that cannot be assigned to.
// WHY: tokens.html says `++` and `--` are not supported, and Onshape 3132 accepts `y++;` silently
//      (check 21 [M]). The parser desugars `x++` to `x += 1` and skips the operator silently when the
//      operand cannot be assigned to. What Onshape does with `f()++` was never observed.
// OBSERVE: per line: colour, text; whether the statement is accepted.
// LINTER: nothing for the operator itself (it is an info, `increment-operator`); the desugaring of
//         the skipped operand is the linter's own.
// DECISION: Onshape refuses the operator: red "Autoincrement operators (++ and --) are not
//           allowed" at [A] and at [B]. The earlier observation of silence (case 21 [M]) was in a
//           file whose parse errors suppressed Onshape's semantic pass, so the linter's info was
//           wrong: the operator is an error now, with Onshape's wording, and the tree keeps the
//           desugared `x += 1` so that it stays whole.
function f52()
{
    var i = 0;
    i++;              // [A] the documented-by-contradiction form, which the parser accepts
    f52()++;          // [B] an operand that cannot be assigned to
    return i;
}
