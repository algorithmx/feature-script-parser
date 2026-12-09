FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");

// CHECK 49: the statement form of `switch` (arms separated by `;`).
// WHY: the parser knows only the expression form `switch (x) { k : v, ... }` (a map shape). The
//      statement form, with the arms separated by `;`, was never observed; `switch` is a keyword
//      reserved for future use, and Onshape accepts the expression form silently (check 01).
// OBSERVE: per line: colour, text; the value the statement form yields.
// LINTER: a parse error at the line of the statement form (`syntax-error`).
// DECISION: Onshape knows only the expression form: red "mismatched input ';' expecting {',', '}'}"
//           and "no viable alternative at input '2 :'" at [B]. The linter's parse error stands; the
//           two agree. The statement form is not a documented form either.
function f49(x)
{
    var a = switch (x) { 1 : "one", 2 : "two" };    // [A] the expression form, which the parser accepts
    var b = switch (x) { 1 : "one"; 2 : "two"; };   // [B] the statement form
    return a ~ b;
}
