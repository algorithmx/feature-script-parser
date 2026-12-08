FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");
import(path : "0a0a0a0a0a0a0a0a0a0a0a0a/1b1b1b1b1b1b1b1b1b1b1b1b/2c2c2c2c2c2c2c2c2c2c2c2c", version : "3d3d3d3d3d3d3d3d3d3d3d3d");

// CHECK 19b: companion of 19 — the same body under an import that resolves to nothing.
// WHY: the file the linter cannot resolve (its `unresolved-import` case). Its relaxation there — only near misses and
//      `likely-undeclared-variable` are reported, because the import might export the name — has to be compared with
//      what Onshape does when the module really is not found: does it still report every undeclared name?
// OBSERVE: the import's marker; per line: colour, text; whether "ZZ chk19b" is offered.
// DECISION CRITERIA: if Onshape reports [B] and [C] as it does in 19, the relaxation is the linter's own choice
//                    (recorded as such); if Onshape names the missing module in every message, the wording follows.
// LINTER: the import: `unresolved-import` (info; Onshape's two yellow "Module not found for import" notices are not
//         repeated); the feature: the same errors as in 19; the names: `likely-undeclared-variable` "Variable
//         lowerRead not found." as Onshape's yellow and `unknown-identifier` "Variable defintion not found." with the
//         near-miss hint; nothing for the ALL_CAPS read and the unknown callee, which the unresolved import might
//         export.
// DECISION: under an import that resolves to nothing the relaxation is the linter's own choice: Onshape reports every
//           name there as in 19; only a lowercase read and a near miss are reported.

annotation { "Feature Type Name" : "ZZ chk19b" }
export const chk19b = defineFeature(function(context is Context, id is Id, definition is map)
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
