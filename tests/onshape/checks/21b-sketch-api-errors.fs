// CHECK 21b: companion of 21 — one wrong call per error kind (tests/fixtures/fail/sketch_api_errors.fs, as it is).
// WHY: the linter reports a wrong arity, a wrong argument type, an unknown definition-map field (a near miss and a
//      plain one) and a missing required field for skPoint; which of them Onshape's editor marks, and how, was not
//      observed in v5.
// OBSERVE: per line: colour, text (static); at regeneration: the runtime notice.
// DECISION CRITERIA: severity per kind follows what is marked statically; runtime-only failures are warnings.
// LINTER: `call-arity` "Function skPoint with 2 argument(s) not found", a warning as Onshape's; `call-argument-type`
//         and `unknown-definition-field` (warnings) where Onshape shows nothing static; `missing-definition-field`
//         (info) for the two calls that leave `position` out.
// DECISION: a wrong arity is a warning (Onshape's static marker; the call throws at regeneration); a wrong argument
//           type and the definition-map fields are warnings beyond Onshape static, which reports them only at
//           regeneration.

FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");

annotation { "Feature Type Name" : "ZZ chk21b" }
export const sketchErrors = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        var sketch = newSketch(context, id + "sketch", { "sketchPlane" : plane(vector(0, 0, 0) * meter, vector(0, 0, 1)) });
        skPoint(sketch, "p1");
        skPoint(sketch, 3, { "position" : vector(0, 0) * inch });
        skPoint(sketch, "p2", { "posizion" : vector(1, 0) * inch });
        skPoint(sketch, "p3", { "position" : vector(2, 0) * inch, "totallyUnrelated" : true });
        skPoint(sketch, "p4", { "construction" : true });
        skSolve(sketch);
    });
