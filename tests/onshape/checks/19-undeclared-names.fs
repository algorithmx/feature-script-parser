FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");

// CHECK 19: undeclared names, with every import resolvable — the baseline for 19b.
// WHY: v5 added `likely-undeclared-variable` (REVIEW.md 3) without an Onshape observation: in a file with unresolved
//      imports a lowercase name that is not a call is "most likely an undeclared local variable", an ALL_CAPS name may
//      come from the import, and an unknown callee is not the rule's business. Onshape's colour and wording for the
//      three kinds, in a file where nothing is unresolved, are the reference the heuristic has to agree with.
// OBSERVE: per line: colour, text; whether "ZZ chk19" is offered.
// DECISION CRITERIA: the heuristic keeps Onshape's wording ("Variable X not found.") and colour as its severity.
// LINTER: the same: errors where Onshape's yellow hides the feature (the summary, "definition.count: Unrecognized
//         type"); `unknown-identifier` warnings as Onshape's yellow for the four names, in its words, with the
//         linter's near-miss hint ("Did you mean `definition`?") for `defintion`.
// DECISION: `unknown-identifier` keeps Onshape's wording ("Variable X not found.") and colour where every import
//           resolves.

annotation { "Feature Type Name" : "ZZ chk19" }
export const chk19 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Count" }
        definition.count is number;
    }
    {
        var a = lowerRead + 1;              // [A] undeclared lowercase name, read
        println(a);
        var b = UPPER_READ + 1;             // [B] undeclared ALL_CAPS name, read
        println(b);
        var c = unknownCallee(1);           // [C] unknown callee
        println(c);
        var d = defintion;                   // [D] near miss of a name in scope (two adjacent letters swapped)
        println(d);
        var e = context;                    // [E] control: a name in scope
        println(e);
    });
